use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::bulk::domain::ports::BulkJobRepository;
use crate::modules::bulk::domain::BulkJobStatus;

use super::accumulate;
use super::dto::{BulkJobPageOutDTO, ListBulkJobsParams};

/// Lista jobs em lote com filtro opcional por status e paginação.
pub struct ListBulkJobsUseCase {
    jobs: Arc<dyn BulkJobRepository>,
}

impl ListBulkJobsUseCase {
    pub fn new(jobs: Arc<dyn BulkJobRepository>) -> Self {
        Self { jobs }
    }

    pub async fn execute(&self, params: ListBulkJobsParams) -> DomainResult<BulkJobPageOutDTO> {
        let mut errors = DomainErrors::new();
        let status = match params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(BulkJobStatus::parse(raw), &mut errors),
            None => None,
        };
        if !errors.is_empty() {
            return Err(errors);
        }

        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let result = self.jobs.list(status, page, per_page).await?;
        Ok(BulkJobPageOutDTO::from_page(result))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::modules::bulk::application::test_support::{
        job_repository, sample_job, FakeBulkJobRepository,
    };

    #[tokio::test]
    async fn lists_with_defaults_pagination_and_filter() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let first = sample_job(1, "csv");
        let mut second = sample_job(2, "xml");
        second.fail("parse failed", chrono::Utc::now()).unwrap();
        repo.insert(first.clone());
        repo.insert(second.clone());

        let use_case = ListBulkJobsUseCase::new(job_repository(repo));
        let page = use_case
            .execute(ListBulkJobsParams::default())
            .await
            .unwrap();
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.total, 2);

        let filtered = use_case
            .execute(ListBulkJobsParams {
                status: Some(" failed ".into()),
                page: Some(0),
                per_page: Some(1000),
            })
            .await
            .unwrap();
        assert_eq!(filtered.items.len(), 1);
        assert_eq!(filtered.items[0].id, second.id().to_string());
        assert_eq!(filtered.page, 1);
        assert_eq!(filtered.per_page, 100);
    }

    #[tokio::test]
    async fn rejects_invalid_status_and_ignores_blank() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        repo.insert(sample_job(1, "csv"));
        let use_case = ListBulkJobsUseCase::new(job_repository(repo));

        let errors = use_case
            .execute(ListBulkJobsParams {
                status: Some("unknown".into()),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid bulk job status");

        let page = use_case
            .execute(ListBulkJobsParams {
                status: Some("   ".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(page.items.len(), 1);
    }

    #[tokio::test]
    async fn supports_pagination_and_database_errors() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        for index in 0..3 {
            repo.insert(sample_job(index, "csv"));
        }
        let use_case = ListBulkJobsUseCase::new(job_repository(repo.clone()));
        let page = use_case
            .execute(ListBulkJobsParams {
                status: None,
                page: Some(2),
                per_page: Some(2),
            })
            .await
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.total, 3);

        repo.fail_list();
        let errors = use_case
            .execute(ListBulkJobsParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
