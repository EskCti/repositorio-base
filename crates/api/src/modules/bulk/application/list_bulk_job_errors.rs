use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::bulk::domain::ports::{BulkJobRepository, BulkRowErrorRepository};
use crate::modules::bulk::domain::JobId;

use super::dto::{BulkRowErrorPageOutDTO, ListBulkJobErrorsParams};
use super::job_not_found;

/// Lista o relatório paginado de erros de linhas de um job existente.
pub struct ListBulkJobErrorsUseCase {
    jobs: Arc<dyn BulkJobRepository>,
    errors: Arc<dyn BulkRowErrorRepository>,
}

impl ListBulkJobErrorsUseCase {
    pub fn new(jobs: Arc<dyn BulkJobRepository>, errors: Arc<dyn BulkRowErrorRepository>) -> Self {
        Self { jobs, errors }
    }

    pub async fn execute(
        &self,
        job_id: JobId,
        params: ListBulkJobErrorsParams,
    ) -> DomainResult<BulkRowErrorPageOutDTO> {
        if self.jobs.find_by_id(&job_id).await?.is_none() {
            return Err(job_not_found());
        }
        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let result = self.errors.list_by_job(&job_id, page, per_page).await?;
        Ok(BulkRowErrorPageOutDTO::from_page(result))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::modules::bulk::application::test_support::{
        job_repository, row_error_repository, sample_job, sample_row_error, FakeBulkJobRepository,
        FakeBulkRowErrorRepository,
    };

    #[tokio::test]
    async fn lists_paginated_errors_for_existing_job() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(1, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let errors = Arc::new(FakeBulkRowErrorRepository::new());
        errors
            .insert_batch(&[
                sample_row_error(job_id, 3, Some("numero"), "blank"),
                sample_row_error(job_id, 2, None, "invalid"),
                sample_row_error(JobId::new_v4(), 1, None, "other job"),
            ])
            .await
            .unwrap();

        let use_case =
            ListBulkJobErrorsUseCase::new(job_repository(jobs), row_error_repository(errors));
        let page = use_case
            .execute(
                job_id,
                ListBulkJobErrorsParams {
                    page: Some(2),
                    per_page: Some(1),
                },
            )
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 1);
        assert_eq!(page.total, 2);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].row_number, 3);

        let defaults = use_case
            .execute(job_id, ListBulkJobErrorsParams::default())
            .await
            .unwrap();
        assert_eq!(defaults.page, 1);
        assert_eq!(defaults.per_page, 20);
        assert_eq!(defaults.items.len(), 2);
    }

    #[tokio::test]
    async fn rejects_missing_job_and_propagates_repository_errors() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let errors = Arc::new(FakeBulkRowErrorRepository::new());
        let use_case = ListBulkJobErrorsUseCase::new(
            job_repository(jobs.clone()),
            row_error_repository(errors),
        );

        let missing = use_case
            .execute(JobId::new_v4(), ListBulkJobErrorsParams::default())
            .await
            .unwrap_err();
        assert_eq!(missing.as_slice()[0].message(), "bulk job not found");

        let job = sample_job(2, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        jobs.fail_find();
        let errors = use_case
            .execute(job_id, ListBulkJobErrorsParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }

    #[tokio::test]
    async fn propagates_error_repository_failures() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(3, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let errors = Arc::new(FakeBulkRowErrorRepository::new());
        errors.fail_list();
        let use_case =
            ListBulkJobErrorsUseCase::new(job_repository(jobs), row_error_repository(errors));
        let found = use_case
            .execute(job_id, ListBulkJobErrorsParams::default())
            .await
            .unwrap_err();
        assert_eq!(found.as_slice()[0].message(), "database error");
    }
}
