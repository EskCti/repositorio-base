use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;
use tracing::Instrument;
use uuid::Uuid;

use crate::modules::flags::domain::ports::{
    FeatureFlagRepository, FlagAuditRepository, FlagCachePort,
};
use crate::modules::flags::domain::{
    CreateFlagParams, FeatureFlag, FlagAction, FlagAuditEntry, FlagId, FlagsPolicy,
};
use crate::modules::identity::domain::Role;
use crate::telemetry::metrics;
use crate::telemetry::spans;

use super::dto::{CreateFlagInDTO, FeatureFlagOutDTO};
use super::{forbidden, invalidate_flag_cache, message_list};

/// Cria uma feature flag (apenas admin), registra auditoria e invalida cache.
pub struct CreateFlagUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
    audit: Arc<dyn FlagAuditRepository>,
    cache: Arc<dyn FlagCachePort>,
}

impl CreateFlagUseCase {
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
        input: CreateFlagInDTO,
    ) -> DomainResult<FeatureFlagOutDTO> {
        let span = tracing::info_span!(
            "flag_change",
            action = "created",
            key = %input.key,
            environment = %input.environment,
            error = tracing::field::Empty
        );
        let result = async move {
            if !FlagsPolicy::can_manage(actor_role) {
                return Err(forbidden());
            }

            let now = Utc::now();
            let params = CreateFlagParams {
                key: input.key,
                environment: input.environment,
                name: input.name,
                description: input.description,
                enabled: input.enabled.unwrap_or(true),
                rollout_percentage: input.rollout_percentage.unwrap_or(0),
                target_subjects: input.target_subjects.unwrap_or_default(),
            };
            let flag = FeatureFlag::create(FlagId::new_v4(), params, actor_id, now)?;

            self.flags.insert(&flag).await?;
            let entry = FlagAuditEntry::new(
                *flag.id(),
                FlagAction::Created,
                actor_id,
                now,
                flag.snapshot(),
            );
            self.audit.append(&entry).await?;
            invalidate_flag_cache(&self.cache, &flag).await;

            metrics::record_flag_change(FlagAction::Created.as_str());
            tracing::info!(
                key = %flag.key().as_str(),
                environment = %flag.environment().as_str(),
                action = "created",
                "feature flag created"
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
    use crate::modules::flags::domain::{FlagAction, FLAG_KEY_CONFLICT};

    fn input() -> CreateFlagInDTO {
        CreateFlagInDTO {
            key: "checkout-v2".into(),
            environment: "production".into(),
            name: "Checkout V2".into(),
            description: Some("Nova experiência".into()),
            enabled: Some(true),
            rollout_percentage: Some(50),
            target_subjects: Some(vec!["Alice".into(), "Bob".into()]),
        }
    }

    fn use_case(
        flags: Arc<FakeFeatureFlagRepository>,
        audit: Arc<FakeFlagAuditRepository>,
        cache: Arc<FakeFlagCache>,
    ) -> CreateFlagUseCase {
        CreateFlagUseCase::new(
            flags_repository(flags),
            audit_repository(audit),
            cache_port(cache),
        )
    }

    #[tokio::test]
    async fn admin_creates_flag_with_audit_and_cache_invalidation() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        let actor = sample_actor();

        let created = use_case(flags.clone(), audit.clone(), cache.clone())
            .execute(Role::Admin, actor, input())
            .await
            .unwrap();

        assert_eq!(created.key, "checkout-v2");
        assert_eq!(created.environment, "production");
        assert_eq!(created.status, "active");
        assert_eq!(created.rollout_percentage, 50);
        assert_eq!(created.target_subjects, vec!["Alice", "Bob"]);
        assert_eq!(created.created_by, actor.to_string());
        assert_eq!(flags.count(), 1);
        assert_eq!(audit.count(), 1);
        let entry = &audit.entries()[0];
        assert_eq!(entry.action(), FlagAction::Created);
        assert_eq!(entry.actor_id(), actor);
        assert_eq!(entry.snapshot()["key"], "checkout-v2");
        assert_eq!(cache.invalidate_calls(), 1);
    }

    #[tokio::test]
    async fn defaults_are_applied_when_optional_fields_are_missing() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());

        let input = CreateFlagInDTO {
            key: "dark-mode".into(),
            environment: "staging".into(),
            name: "Dark Mode".into(),
            description: None,
            enabled: None,
            rollout_percentage: None,
            target_subjects: None,
        };
        let created = use_case(flags, audit, cache)
            .execute(Role::Admin, sample_actor(), input)
            .await
            .unwrap();
        assert!(created.enabled);
        assert_eq!(created.rollout_percentage, 0);
        assert!(created.target_subjects.is_empty());
        assert!(created.description.is_none());
    }

    #[tokio::test]
    async fn member_is_forbidden_and_nothing_is_persisted() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());

        let errors = use_case(flags.clone(), audit.clone(), cache.clone())
            .execute(Role::Member, sample_actor(), input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");
        assert_eq!(flags.count(), 0);
        assert_eq!(audit.count(), 0);
        assert_eq!(cache.invalidate_calls(), 0);
    }

    #[tokio::test]
    async fn validation_errors_are_accumulated() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());

        let errors = use_case(flags.clone(), audit.clone(), cache)
            .execute(
                Role::Admin,
                sample_actor(),
                CreateFlagInDTO {
                    key: "Invalid Key!".into(),
                    environment: "production".into(),
                    name: "".into(),
                    description: None,
                    enabled: Some(true),
                    rollout_percentage: Some(150),
                    target_subjects: Some(vec!["alice".into(), "ALICE".into()]),
                },
            )
            .await
            .unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert_eq!(messages.len(), 4);
        assert!(messages.iter().any(|msg| msg.contains("flag key")));
        assert!(messages.iter().any(|msg| msg.contains("flag name")));
        assert!(messages.iter().any(|msg| msg.contains("rollout")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("duplicate target subject")));
        assert_eq!(flags.count(), 0);
        assert_eq!(audit.count(), 0);
    }

    #[tokio::test]
    async fn duplicate_key_returns_conflict() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        flags.insert(sample_flag("production", "checkout-v2"));
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());

        let errors = use_case(flags.clone(), audit, cache)
            .execute(Role::Admin, sample_actor(), input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), FLAG_KEY_CONFLICT);
        assert_eq!(flags.count(), 1);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn failed_creation_marks_flag_change_span_as_error() {
        use crate::telemetry::spans::test_support::capture_logs;

        let flags = Arc::new(FakeFeatureFlagRepository::new());
        flags.fail_insert();
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        let (buffer, guard) = capture_logs();
        let errors = use_case(flags, audit, cache)
            .execute(Role::Admin, sample_actor(), input())
            .await
            .unwrap_err();
        drop(guard);
        assert_eq!(errors.as_slice()[0].message(), "database error");

        let captured = buffer.contents();
        let lines: Vec<serde_json::Value> = captured
            .lines()
            .map(|line| serde_json::from_str(line).expect("json log"))
            .collect();
        let error_event = lines
            .iter()
            .find(|line| line["fields"]["message"] == "operation failed")
            .unwrap_or_else(|| panic!("missing flag error event: {captured}"));
        assert_eq!(error_event["fields"]["error"], true);
        assert_eq!(error_event["fields"]["reason"], "database error");
        let span = &error_event["span"];
        assert_eq!(span["action"], "created");
        assert_eq!(span["key"], "checkout-v2");
        assert_eq!(span["error"], true);
    }

    #[tokio::test]
    async fn infrastructure_errors_propagate() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        flags.fail_insert();
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        let errors = use_case(flags, audit.clone(), cache)
            .execute(Role::Admin, sample_actor(), input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
        assert_eq!(audit.count(), 0);

        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        audit.fail_append();
        let errors = use_case(flags.clone(), audit, Arc::new(FakeFlagCache::new()))
            .execute(Role::Admin, sample_actor(), input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
        assert_eq!(flags.count(), 1);
    }
}
