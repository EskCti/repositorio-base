use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::bulk::domain::ports::Page;
use crate::modules::bulk::domain::{BulkJob, BulkRowError};

/// Parâmetros de query da listagem de jobs em lote.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListBulkJobsParams {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Parâmetros de query do relatório paginado de erros de um job.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListBulkJobErrorsParams {
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Schema do formulário multipart de upload (documentação OpenAPI).
#[derive(Debug, Clone, ToSchema)]
pub struct BulkUploadForm {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}

/// Representação pública de um job de processamento em lote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BulkJobOutDTO {
    pub id: String,
    pub file_name: String,
    pub format: String,
    pub file_size_bytes: i64,
    pub uploaded_by: String,
    pub status: String,
    pub total_rows: i64,
    pub processed_rows: i64,
    pub success_rows: i64,
    pub error_rows: i64,
    pub failure_reason: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}

impl BulkJobOutDTO {
    pub fn from_job(job: &BulkJob) -> Self {
        Self {
            id: job.id().to_string(),
            file_name: job.file_name().as_str().to_string(),
            format: job.format().as_str().to_string(),
            file_size_bytes: job.file_size_bytes(),
            uploaded_by: job.uploaded_by().to_string(),
            status: job.status().as_str().to_string(),
            total_rows: job.total_rows(),
            processed_rows: job.processed_rows(),
            success_rows: job.success_rows(),
            error_rows: job.error_rows(),
            failure_reason: job.failure_reason().map(str::to_string),
            created_at: job.created_at().to_rfc3339(),
            started_at: job.started_at().map(|at| at.to_rfc3339()),
            finished_at: job.finished_at().map(|at| at.to_rfc3339()),
        }
    }
}

/// Resposta do upload: job persistido e indicação de deduplicação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BulkJobCreatedOutDTO {
    pub job: BulkJobOutDTO,
    pub deduplicated: bool,
}

impl BulkJobCreatedOutDTO {
    pub fn from_job(job: &BulkJob, deduplicated: bool) -> Self {
        Self {
            job: BulkJobOutDTO::from_job(job),
            deduplicated,
        }
    }
}

/// Página de jobs em lote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BulkJobPageOutDTO {
    pub items: Vec<BulkJobOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl BulkJobPageOutDTO {
    pub fn from_page(page: Page<BulkJob>) -> Self {
        Self {
            items: page.items.iter().map(BulkJobOutDTO::from_job).collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Erro de validação de uma linha do arquivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BulkRowErrorOutDTO {
    pub row_number: i64,
    pub field: Option<String>,
    pub message: String,
}

impl BulkRowErrorOutDTO {
    pub fn from_error(error: &BulkRowError) -> Self {
        Self {
            row_number: error.row_number().as_i64(),
            field: error.field().map(str::to_string),
            message: error.message().to_string(),
        }
    }
}

/// Página do relatório de erros de um job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BulkRowErrorPageOutDTO {
    pub items: Vec<BulkRowErrorOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl BulkRowErrorPageOutDTO {
    pub fn from_page(page: Page<BulkRowError>) -> Self {
        Self {
            items: page
                .items
                .iter()
                .map(BulkRowErrorOutDTO::from_error)
                .collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::modules::bulk::application::test_support::{sample_job, sample_row_error};

    #[test]
    fn job_dto_maps_all_fields_and_timestamps() {
        let mut job = sample_job(1, "csv");
        job.start(Utc.with_ymd_and_hms(2026, 12, 1, 12, 1, 0).unwrap())
            .unwrap();
        job.record_progress(1, 1, 1, 0).unwrap();
        job.finish(
            crate::modules::bulk::domain::BulkJobStatus::Completed,
            Utc.with_ymd_and_hms(2026, 12, 1, 12, 2, 0).unwrap(),
        )
        .unwrap();

        let dto = BulkJobOutDTO::from_job(&job);
        assert_eq!(dto.id, job.id().to_string());
        assert_eq!(dto.file_name, job.file_name().as_str());
        assert_eq!(dto.format, "csv");
        assert_eq!(dto.file_size_bytes, job.file_size_bytes());
        assert_eq!(dto.uploaded_by, job.uploaded_by().to_string());
        assert_eq!(dto.status, "Completed");
        assert_eq!(dto.total_rows, 1);
        assert_eq!(dto.processed_rows, 1);
        assert_eq!(dto.success_rows, 1);
        assert_eq!(dto.error_rows, 0);
        assert!(dto.failure_reason.is_none());
        assert_eq!(dto.created_at, job.created_at().to_rfc3339());
        assert!(dto.started_at.is_some());
        assert!(dto.finished_at.is_some());
    }

    #[test]
    fn created_page_and_error_dtos_map_projections() {
        let job = sample_job(2, "xml");
        let created = BulkJobCreatedOutDTO::from_job(&job, true);
        assert!(created.deduplicated);
        assert_eq!(created.job.format, "xml");

        let page = BulkJobPageOutDTO::from_page(Page {
            items: vec![job.clone()],
            page: 2,
            per_page: 10,
            total: 11,
        });
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.total, 11);

        let error = sample_row_error(
            crate::modules::bulk::domain::JobId::new_v4(),
            3,
            Some("numero"),
            "blank",
        );
        let error_dto = BulkRowErrorOutDTO::from_error(&error);
        assert_eq!(error_dto.row_number, 3);
        assert_eq!(error_dto.field.as_deref(), Some("numero"));
        assert_eq!(error_dto.message, "blank");

        let errors_page = BulkRowErrorPageOutDTO::from_page(Page {
            items: vec![error],
            page: 1,
            per_page: 20,
            total: 1,
        });
        assert_eq!(errors_page.items.len(), 1);
        assert_eq!(errors_page.total, 1);
    }

    #[test]
    fn params_deserialize_from_empty_and_populated_json() {
        let empty: ListBulkJobsParams = serde_json::from_str("{}").unwrap();
        assert!(empty.status.is_none());
        assert!(empty.page.is_none());
        assert!(empty.per_page.is_none());

        let full: ListBulkJobsParams =
            serde_json::from_str(r#"{"status":"Failed","page":2,"per_page":5}"#).unwrap();
        assert_eq!(full.status.as_deref(), Some("Failed"));
        assert_eq!(full.page, Some(2));
        assert_eq!(full.per_page, Some(5));

        let errors: ListBulkJobErrorsParams =
            serde_json::from_str(r#"{"page":3,"per_page":50}"#).unwrap();
        assert_eq!(errors.page, Some(3));
        assert_eq!(errors.per_page, Some(50));
        assert!(ListBulkJobErrorsParams::default().page.is_none());
    }
}
