//! Casos de uso de apresentação do Bulk Process (orquestram a porta HTTP).

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::bulk::application::ports::IBulkApi;
use crate::features::bulk::domain::{
    BulkJob, BulkJobCreated, BulkJobFilter, BulkJobForm, BulkJobPage, BulkRowErrorPage,
};

pub struct CreateBulkJobUseCase {
    api: Arc<dyn IBulkApi>,
}

impl CreateBulkJobUseCase {
    pub fn new(api: Arc<dyn IBulkApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: BulkJobForm) -> DomainResult<BulkJobCreated> {
        self.api.create(token, form).await
    }
}

pub struct ListBulkJobsUseCase {
    api: Arc<dyn IBulkApi>,
}

impl ListBulkJobsUseCase {
    pub fn new(api: Arc<dyn IBulkApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, filter: BulkJobFilter) -> DomainResult<BulkJobPage> {
        self.api.list(token, filter).await
    }
}

pub struct GetBulkJobUseCase {
    api: Arc<dyn IBulkApi>,
}

impl GetBulkJobUseCase {
    pub fn new(api: Arc<dyn IBulkApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<BulkJob> {
        self.api.get(token, id).await
    }
}

pub struct ListBulkJobErrorsUseCase {
    api: Arc<dyn IBulkApi>,
}

impl ListBulkJobErrorsUseCase {
    pub fn new(api: Arc<dyn IBulkApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        id: &str,
        page: u32,
        per_page: u32,
    ) -> DomainResult<BulkRowErrorPage> {
        self.api.list_errors(token, id, page, per_page).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::bulk::domain::{BulkJobStatus, BulkRowError};

    fn sample_job() -> BulkJob {
        BulkJob {
            id: "j-1".into(),
            file_name: "pedidos.csv".into(),
            format: "csv".into(),
            file_size_bytes: 10,
            uploaded_by: "u-1".into(),
            status: "Pending".into(),
            total_rows: 0,
            processed_rows: 0,
            success_rows: 0,
            error_rows: 0,
            failure_reason: None,
            created_at: "2026-12-01T12:00:00Z".into(),
            started_at: None,
            finished_at: None,
        }
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("arquivo inválido"),
            DomainError::validation("formato não suportado"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    struct FakeBulkApi {
        ok: bool,
    }

    #[async_trait]
    impl IBulkApi for FakeBulkApi {
        async fn create(&self, _token: &str, form: BulkJobForm) -> DomainResult<BulkJobCreated> {
            if self.ok {
                let mut job = sample_job();
                job.file_name = form.file_name;
                Ok(BulkJobCreated {
                    job,
                    deduplicated: false,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn list(&self, _token: &str, filter: BulkJobFilter) -> DomainResult<BulkJobPage> {
            if self.ok {
                Ok(BulkJobPage {
                    items: vec![sample_job()],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn get(&self, _token: &str, _id: &str) -> DomainResult<BulkJob> {
            if self.ok {
                Ok(sample_job())
            } else {
                Err(two_errors())
            }
        }

        async fn list_errors(
            &self,
            _token: &str,
            _id: &str,
            page: u32,
            per_page: u32,
        ) -> DomainResult<BulkRowErrorPage> {
            if self.ok {
                Ok(BulkRowErrorPage {
                    items: vec![BulkRowError {
                        row_number: 3,
                        field: Some("cliente".into()),
                        message: "blank".into(),
                    }],
                    page,
                    per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn IBulkApi> {
        Arc::new(FakeBulkApi { ok })
    }

    #[tokio::test]
    async fn create_success_and_error() {
        let created = CreateBulkJobUseCase::new(api(true))
            .execute(
                "jwt",
                BulkJobForm {
                    file_name: "novo.csv".into(),
                    content: "a,b".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(created.job.file_name, "novo.csv");
        assert_eq!(created.job.status_enum(), BulkJobStatus::Pending);
        assert!(!created.deduplicated);

        let errors = CreateBulkJobUseCase::new(api(false))
            .execute("jwt", BulkJobForm::default())
            .await
            .unwrap_err();
        assert_eq!(
            messages(errors),
            vec!["arquivo inválido", "formato não suportado"]
        );
    }

    #[tokio::test]
    async fn list_success_and_error() {
        let page = ListBulkJobsUseCase::new(api(true))
            .execute("jwt", BulkJobFilter::new(Some("Failed".into()), 2, 10))
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.items[0].id, "j-1");

        let errors = ListBulkJobsUseCase::new(api(false))
            .execute("jwt", BulkJobFilter::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[tokio::test]
    async fn get_and_errors_success_and_error() {
        let job = GetBulkJobUseCase::new(api(true))
            .execute("jwt", "j-1")
            .await
            .unwrap();
        assert_eq!(job.id, "j-1");

        let page = ListBulkJobErrorsUseCase::new(api(true))
            .execute("jwt", "j-1", 2, 5)
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.items[0].row_number, 3);
        assert_eq!(page.items[0].field.as_deref(), Some("cliente"));

        assert!(GetBulkJobUseCase::new(api(false))
            .execute("jwt", "j-1")
            .await
            .is_err());
        assert!(ListBulkJobErrorsUseCase::new(api(false))
            .execute("jwt", "j-1", 1, 20)
            .await
            .is_err());
    }
}
