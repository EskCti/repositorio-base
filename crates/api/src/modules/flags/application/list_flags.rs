use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::flags::domain::ports::{FeatureFlagRepository, FlagFilter};
use crate::modules::flags::domain::{FlagEnvironment, FlagStatus};

use super::accumulate;
use super::dto::{FeatureFlagPageOutDTO, ListFlagsParams};

/// Lista feature flags com filtros opcionais (environment/status/q) e paginação.
pub struct ListFlagsUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
}

impl ListFlagsUseCase {
    pub fn new(flags: Arc<dyn FeatureFlagRepository>) -> Self {
        Self { flags }
    }

    pub async fn execute(&self, params: ListFlagsParams) -> DomainResult<FeatureFlagPageOutDTO> {
        let mut errors = DomainErrors::new();
        let environment = match params
            .environment
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(FlagEnvironment::parse(raw), &mut errors),
            None => None,
        };
        let status = match params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(FlagStatus::parse(raw), &mut errors),
            None => None,
        };
        if !errors.is_empty() {
            return Err(errors);
        }

        let query = params
            .q
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
            .map(str::to_string);
        let filter = FlagFilter {
            environment,
            status,
            q: query,
        };
        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let result = self.flags.list(&filter, page, per_page).await?;
        Ok(FeatureFlagPageOutDTO::from_page(result))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::modules::flags::application::test_support::{
        flags_repository, sample_flag, FakeFeatureFlagRepository,
    };

    #[tokio::test]
    async fn lists_with_defaults_pagination_and_filters() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        let production = sample_flag("production", "checkout-v2");
        let staging = sample_flag("staging", "dark-mode");
        repo.insert(production);
        repo.insert(staging);

        let use_case = ListFlagsUseCase::new(flags_repository(repo.clone()));
        let page = use_case.execute(ListFlagsParams::default()).await.unwrap();
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.total, 2);

        let filtered = use_case
            .execute(ListFlagsParams {
                environment: Some(" PRODUCTION ".into()),
                status: Some("ACTIVE".into()),
                q: Some(" CHECKOUT ".into()),
                page: Some(0),
                per_page: Some(1000),
            })
            .await
            .unwrap();
        assert_eq!(filtered.items.len(), 1);
        assert_eq!(filtered.items[0].key, "checkout-v2");
        assert_eq!(filtered.page, 1);
        assert_eq!(filtered.per_page, 100);
    }

    #[tokio::test]
    async fn rejects_invalid_filters_and_ignores_blank_values() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.insert(sample_flag("production", "checkout-v2"));
        let use_case = ListFlagsUseCase::new(flags_repository(repo));

        let errors = use_case
            .execute(ListFlagsParams {
                environment: Some("qa".into()),
                status: Some("unknown".into()),
                ..Default::default()
            })
            .await
            .unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert_eq!(
            messages,
            vec!["invalid flag environment", "invalid flag status"]
        );

        let page = use_case
            .execute(ListFlagsParams {
                environment: Some("  ".into()),
                status: Some("  ".into()),
                q: Some("  ".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(page.items.len(), 1);
    }

    #[tokio::test]
    async fn supports_pagination_and_database_errors() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        for index in 0..3 {
            repo.insert(sample_flag("production", &format!("flag-{index}")));
        }
        let use_case = ListFlagsUseCase::new(flags_repository(repo.clone()));
        let page = use_case
            .execute(ListFlagsParams {
                page: Some(2),
                per_page: Some(2),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.total, 3);

        repo.fail_list();
        let errors = use_case
            .execute(ListFlagsParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
