use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;
use tracing::Instrument;
use uuid::Uuid;

use crate::modules::flags::domain::ports::{
    FeatureFlagRepository, FlagAuditRepository, FlagCachePort,
};
use crate::modules::flags::domain::{FlagAction, FlagAuditEntry, FlagId, FlagsPolicy};
use crate::modules::identity::domain::Role;
use crate::telemetry::metrics;
use crate::telemetry::spans;

use super::dto::FeatureFlagOutDTO;
use super::{flag_not_found, forbidden, invalidate_flag_cache, message_list};

/// Arquiva uma feature flag (apenas admin); arquivamento repetido é conflito.
pub struct ArchiveFlagUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
    audit: Arc<dyn FlagAuditRepository>,
    cache: Arc<dyn FlagCachePort>,
}

impl ArchiveFlagUseCase {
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
    ) -> DomainResult<FeatureFlagOutDTO> {
        let span = tracing::info_span!(
            "flag_change",
            action = "archived",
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
            flag.archive(actor_id, now)?;

            self.flags.update(&flag).await?;
            let entry = FlagAuditEntry::new(
                *flag.id(),
                FlagAction::Archived,
                actor_id,
                now,
                flag.snapshot(),
            );
            self.audit.append(&entry).await?;
            invalidate_flag_cache(&self.cache, &flag).await;

            metrics::record_flag_change(FlagAction::Archived.as_str());
            tracing::info!(
                key = %flag.key().as_str(),
                environment = %flag.environment().as_str(),
                action = "archived",
                "feature flag archived"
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
    use crate::modules::flags::domain::FLAG_ARCHIVED;

    fn use_case(
        flags: Arc<FakeFeatureFlagRepository>,
        audit: Arc<FakeFlagAuditRepository>,
        cache: Arc<FakeFlagCache>,
    ) -> ArchiveFlagUseCase {
        ArchiveFlagUseCase::new(
            flags_repository(flags),
            audit_repository(audit),
            cache_port(cache),
        )
    }

    #[tokio::test]
    async fn admin_archives_flag_with_audit_and_cache_invalidation() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag.clone());
        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        cache.seed(flag);
        let actor = sample_actor();

        let archived = use_case(flags.clone(), audit.clone(), cache.clone())
            .execute(Role::Admin, actor, id)
            .await
            .unwrap();
        assert_eq!(archived.status, "archived");
        assert_eq!(archived.updated_by, actor.to_string());
        assert_eq!(audit.count(), 1);
        assert_eq!(audit.entries()[0].action(), FlagAction::Archived);
        assert_eq!(audit.entries()[0].snapshot()["status"], "archived");
        assert_eq!(cache.invalidate_calls(), 1);
        assert_eq!(flags.get(&id).unwrap().status().as_str(), "archived");
    }

    #[tokio::test]
    async fn member_is_forbidden_not_found_and_repeated_archive_conflict() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);

        let errors = use_case(
            flags.clone(),
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(Role::Member, sample_actor(), id)
        .await
        .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");

        let missing = use_case(
            flags.clone(),
            Arc::new(FakeFlagAuditRepository::new()),
            Arc::new(FakeFlagCache::new()),
        )
        .execute(Role::Admin, sample_actor(), FlagId::new_v4())
        .await
        .unwrap_err();
        assert_eq!(missing.as_slice()[0].message(), "flag not found");

        let audit = Arc::new(FakeFlagAuditRepository::new());
        let cache = Arc::new(FakeFlagCache::new());
        let use_case = use_case(flags, audit.clone(), cache.clone());
        use_case
            .execute(Role::Admin, sample_actor(), id)
            .await
            .unwrap();
        let repeated = use_case
            .execute(Role::Admin, sample_actor(), id)
            .await
            .unwrap_err();
        assert_eq!(repeated.as_slice()[0].message(), FLAG_ARCHIVED);
        assert_eq!(audit.count(), 1);
        assert_eq!(cache.invalidate_calls(), 1);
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
        .execute(Role::Admin, sample_actor(), id)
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
            .execute(Role::Admin, sample_actor(), id)
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
