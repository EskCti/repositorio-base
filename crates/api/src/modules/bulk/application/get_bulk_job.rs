use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::bulk::domain::ports::BulkJobRepository;
use crate::modules::bulk::domain::JobId;

use super::dto::BulkJobOutDTO;
use super::job_not_found;

/// Consulta o detalhe de um job de processamento em lote.
pub struct GetBulkJobUseCase {
    jobs: Arc<dyn BulkJobRepository>,
}

impl GetBulkJobUseCase {
    pub fn new(jobs: Arc<dyn BulkJobRepository>) -> Self {
        Self { jobs }
    }

    pub async fn execute(&self, job_id: JobId) -> DomainResult<BulkJobOutDTO> {
        let job = self
            .jobs
            .find_by_id(&job_id)
            .await?
            .ok_or_else(job_not_found)?;
        Ok(BulkJobOutDTO::from_job(&job))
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
    async fn returns_job_or_not_found() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(1, "csv");
        let id = *job.id();
        repo.insert(job);
        let use_case = GetBulkJobUseCase::new(job_repository(repo.clone()));

        let output = use_case.execute(id).await.unwrap();
        assert_eq!(output.id, id.to_string());
        assert_eq!(output.status, "Pending");

        let errors = use_case.execute(JobId::new_v4()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "bulk job not found");
    }

    #[tokio::test]
    async fn propagates_database_errors() {
        let repo = Arc::new(FakeBulkJobRepository::new());
        repo.fail_find();
        let use_case = GetBulkJobUseCase::new(job_repository(repo));
        let errors = use_case.execute(JobId::new_v4()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
