use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;
use tracing::Instrument;
use uuid::Uuid;

use crate::modules::flags::domain::ports::{
    FeatureFlagRepository, FlagAuditRepository, FlagCachePort,
};
use crate::modules::flags::domain::{
    FlagAction, FlagAuditEntry, FlagId, FlagsPolicy, UpdateFlagParams,
};
use crate::modules::identity::domain::Role;
use crate::telemetry::metrics;
use crate::telemetry::spans;

use super::dto::{FeatureFlagOutDTO, UpdateFlagInDTO};
use super::{flag_not_found, forbidden, invalidate_flag_cache, message_list};

/// Atualiza parcialmente uma feature flag (apenas admin).
pub struct UpdateFlagUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
    audit: Arc<dyn FlagAuditRepository>,
    cache: Arc<dyn FlagCachePort>,
}

impl UpdateFlagUseCase {
    pub fn new(
        flags: Arc<dyn FeatureFlagRepository>,
        audit: Arc<dyn FlagAuditRepository>,
        cache: Arc<dyn FlagCachePort>,
    ) -> Self {
        Self {
            flags,
            audit,
            cache,
        }
    }

    pub async fn execute(
        &self,
        actor_role: Role,
        actor_id: Uuid,
        flag_id: FlagId,
        input: UpdateFlagInDTO,
    ) -> DomainResult<FeatureFlagOutDTO> {
        let span = tracing::info_span!(
            "flag_change",
            action = "updated",
            flag_id = %flag_id,
            error = tracing::field::Empty
        );
        let result = async move {
            if !FlagsPolicy::can_manage(actor_role) {
                return Err(forbidden());
            }
            let mut flag = self
                .flags
                .find_by_id(&flag_id)
                .await?
                .ok_or_else(flag_not_found)?;

            let now = Utc::now();
            let params = UpdateFlagParams {
                key: input.key,
                environment: input.environment,
                name: input.name,
                description: input.description,
                enabled: input.enabled,
                rollout_percentage: input.rollout_percentage,
                target_subjects: input.target_subjects,
            };
            flag.update(params, actor_id, now)?;

            self.flags.update(&flag).await?;
            let entry = FlagAuditEntry::new(
                *flag.id(),
                FlagAction::Updated,
                actor_id,
                now,
                flag.snapshot(),
            );
            self.audit.append(&entry).await?;
            invalidate_flag_cache(&self.cache, &flag).await;

            metrics::record_flag_change(FlagAction::Updated.as_str());
            tracing::info!(
                key = %flag.key().as_str(),
                environment = %flag.environment().as_str(),
                action = "updated",
                "feature flag updated"
            );
            Ok(FeatureFlagOutDTO::from_flag(&flag))
        }
        .instrument(span.clone())
        .await;
        if let Err(errors) = &result {
            spans::record_error(&span, message_list(errors).join("; "));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::flags::application::test_support::{
        audit_repository, cache_port, flags_repository, sample_actor, sample_flag,
        FakeFeatureFlagRepository, FakeFlagAuditRepository, FakeFlagCache,
    };
    use crate::modules::flags::domain::{FlagAction, FlagEnvironment, FlagKey, FLAG_ARCHIVED};

    fn use_case(
        flags: Arc<FakeFeatureFlagRepository>,
        audit: Arc<FakeFlagAuditRepository>,
        cache: Arc<FakeFlagCache>,
    ) -> UpdateFlagUseCase {
        UpdateFlagUseCase::new(
            flags_repository(flags),
            audit_repository(audit),
            cache_port(cache),
        )
    }

    fn partial_input() -> UpdateFlagInDTO {
        UpdateFlagInDTO {
            name: Some("Checkout V3".into()),
            rollout_percentage: Some(80),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn admin_updates_partially_with_audit_and_cache_invalidation() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag.clone());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        cache.seed(flag.clone());
        let actor = sample_actor();

        let updated = use_case(flags.clone(), audit.clone(), cache.clone())
            .execute(Role::Admin, actor, id, partial_input())
            .await
            .unwrap();
        assert_eq!(updated.name, "Checkout V3");
        assert_eq!(updated.rollout_percentage, 80);
        assert!(updated.enabled);
        assert_eq!(updated.target_subjects, vec!["Alice", "Bob"]);
        assert_eq!(updated.updated_by, actor.to_string());

        assert_eq!(audit.count(), 1);
        let entry = &audit.entries()[0];
        assert_eq!(entry.action(), FlagAction::Updated);
        assert_eq!(entry.snapshot()["name"], "Checkout V3");
        assert_eq!(cache.invalidate_calls(), 1);
        assert!(!cache.contains(
            FlagEnvironment::Production,
            &FlagKey::try_new("checkout-v2").unwrap()
        ));
        assert_eq!(flags.get(&id).unwrap().name().as_str(), "Checkout V3");
    }

    #[tokio::test]
    async fn member_is_forbidden() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);

        let errors = use_case(
            flags.clone(),
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(Role::Member, sample_actor(), id, partial_input())
        .await
        .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");
        assert_eq!(flags.get(&id).unwrap().name().as_str(), "Flag checkout-v2");
    }

    #[tokio::test]
    async fn not_found_is_reported() {
        let errors = use_case(
            Arc::new(FakeFeatureFlagRepository::new()),
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(
            Role::Admin,
            sample_actor(),
            FlagId::new_v4(),
            partial_input(),
        )
        .await
        .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "flag not found");
    }

    #[tokio::test]
    async fn archived_flag_returns_conflict() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let mut flag = sample_flag("production", "checkout-v2");
        flag.archive(sample_actor(), Utc::now()).unwrap();
        let id = *flag.id();
        flags.insert(flag);

        let errors = use_case(
            flags,
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(Role::Admin, sample_actor(), id, partial_input())
        .await
        .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), FLAG_ARCHIVED);
    }

    #[tokio::test]
    async fn immutable_fields_and_validation_errors_are_accumulated() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);

        let errors = use_case(
            flags.clone(),
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(
            Role::Admin,
            sample_actor(),
            id,
            UpdateFlagInDTO {
                key: Some("other-key".into()),
                environment: Some("staging".into()),
                name: Some("x".into()),
                rollout_percentage: Some(150),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
        let messages: Vec<String> = errors
            .as_slice()
            .iter()
            .map(|error| error.message().to_string())
            .collect();
        assert!(messages.iter().any(|msg| msg.contains("key is immutable")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("environment is immutable")));
        assert!(messages.iter().any(|msg| msg.contains("flag name")));
        assert!(messages.iter().any(|msg| msg.contains("rollout")));
        assert_eq!(messages.len(), 4);
        assert_eq!(flags.get(&id).unwrap().name().as_str(), "Flag checkout-v2");
    }

    #[tokio::test]
    async fn persistence_errors_propagate() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);
        flags.fail_update();

        let errors = use_case(
            flags,
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(Role::Admin, sample_actor(), id, partial_input())
        .await
        .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");

        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);
        let audit = Arc::new(FakeFlagAuditRepository::new());
        audit.fail_append();
        let errors = use_case(flags, audit, Arc::new(FakeFlagCache::new()))
            .execute(Role::Admin, sample_actor(), id, partial_input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
