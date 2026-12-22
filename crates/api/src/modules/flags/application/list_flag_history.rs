use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::flags::domain::ports::{FeatureFlagRepository, FlagAuditRepository};
use crate::modules::flags::domain::FlagId;

use super::dto::{FlagAuditPageOutDTO, ListFlagHistoryParams};
use super::flag_not_found;

/// Consulta o histórico paginado de auditoria de uma flag.
pub struct ListFlagHistoryUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
    audit: Arc<dyn FlagAuditRepository>,
}

impl ListFlagHistoryUseCase {
    pub fn new(flags: Arc<dyn FeatureFlagRepository>, audit: Arc<dyn FlagAuditRepository>) -> Self {
        Self { flags, audit }
    }

    pub async fn execute(
        &self,
        flag_id: FlagId,
        params: ListFlagHistoryParams,
    ) -> DomainResult<FlagAuditPageOutDTO> {
        let exists = self.flags.find_by_id(&flag_id).await?;
        if exists.is_none() {
            return Err(flag_not_found());
        }
        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let result = self.audit.list_by_flag(&flag_id, page, per_page).await?;
        Ok(FlagAuditPageOutDTO::from_page(result))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::{Duration, Utc};

    use super::*;
    use crate::modules::flags::application::test_support::{
        audit_repository, flags_repository, sample_actor, sample_audit_entry, sample_flag,
        FakeFeatureFlagRepository, FakeFlagAuditRepository,
    };
    use crate::modules::flags::domain::{FlagAction, FlagAuditEntry};

    #[tokio::test]
    async fn returns_paginated_history_desc_or_not_found() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag.clone());

        let audit = Arc::new(FakeFlagAuditRepository::new());
        let first = sample_audit_entry(&flag);
        let second = FlagAuditEntry::new(
            id,
            FlagAction::Updated,
            sample_actor(),
            Utc::now() + Duration::minutes(1),
            flag.snapshot(),
        );
        let third = FlagAuditEntry::new(
            id,
            FlagAction::Archived,
            sample_actor(),
            Utc::now() + Duration::minutes(2),
            flag.snapshot(),
        );
        audit.seed(first);
        audit.seed(second);
        audit.seed(third);

        let use_case =
            ListFlagHistoryUseCase::new(flags_repository(flags), audit_repository(audit));
        let page = use_case
            .execute(
                id,
                ListFlagHistoryParams {
                    page: Some(1),
                    per_page: Some(2),
                },
            )
            .await
            .unwrap();
        assert_eq!(page.total, 3);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].action, "archived");
        assert_eq!(page.items[1].action, "updated");
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 2);

        let defaults = use_case
            .execute(id, ListFlagHistoryParams::default())
            .await
            .unwrap();
        assert_eq!(defaults.page, 1);
        assert_eq!(defaults.per_page, 20);

        let errors = use_case
            .execute(FlagId::new_v4(), ListFlagHistoryParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "flag not found");
    }

    #[tokio::test]
    async fn propagates_database_errors() {
        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);
        flags.fail_find();
        let use_case = ListFlagHistoryUseCase::new(
            flags_repository(flags),
            audit_repository(Arc::new(FakeFlagAuditRepository::new())),
        );
        let errors = use_case
            .execute(id, ListFlagHistoryParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");

        let flags = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        flags.insert(flag);
        let audit = Arc::new(FakeFlagAuditRepository::new());
        audit.fail_list();
        let use_case =
            ListFlagHistoryUseCase::new(flags_repository(flags), audit_repository(audit));
        let errors = use_case
            .execute(id, ListFlagHistoryParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
