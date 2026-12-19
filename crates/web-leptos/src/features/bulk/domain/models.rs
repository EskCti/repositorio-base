//! Modelos espelho do contrato HTTP do Bulk Process no cliente.
//!
//! O backend permanece a fonte de verdade; aqui há apenas normalização de
//! status/labels e progresso para a UI.

use serde::{Deserialize, Serialize};

/// Status do ciclo de vida do job em lote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BulkJobStatus {
    #[default]
    Pending,
    Processing,
    Completed,
    CompletedWithErrors,
    Failed,
}

impl BulkJobStatus {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "processing" => Self::Processing,
            "completed" => Self::Completed,
            "completedwitherrors" => Self::CompletedWithErrors,
            "failed" => Self::Failed,
            _ => Self::Pending,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Processing => "Processing",
            Self::Completed => "Completed",
            Self::CompletedWithErrors => "CompletedWithErrors",
            Self::Failed => "Failed",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Pending => "Pendente",
            Self::Processing => "Processando",
            Self::Completed => "Concluído",
            Self::CompletedWithErrors => "Concluído com erros",
            Self::Failed => "Falhou",
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CompletedWithErrors | Self::Failed
        )
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Pending | Self::Processing)
    }

    pub fn all() -> [BulkJobStatus; 5] {
        [
            Self::Pending,
            Self::Processing,
            Self::Completed,
            Self::CompletedWithErrors,
            Self::Failed,
        ]
    }
}

/// Job de processamento em lote (`BulkJobOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkJob {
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
    #[serde(default)]
    pub failure_reason: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub finished_at: Option<String>,
}

impl BulkJob {
    pub fn status_enum(&self) -> BulkJobStatus {
        BulkJobStatus::parse(&self.status)
    }

    pub fn progress_percent(&self) -> u32 {
        if self.total_rows <= 0 {
            return 0;
        }
        let processed = self.processed_rows.clamp(0, self.total_rows);
        (processed * 100 / self.total_rows).clamp(0, 100) as u32
    }

    pub fn progress_label(&self) -> String {
        format!(
            "{} / {} linha(s) ({}%)",
            self.processed_rows,
            self.total_rows,
            self.progress_percent()
        )
    }
}

/// Resposta do upload (`BulkJobCreatedOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkJobCreated {
    pub job: BulkJob,
    pub deduplicated: bool,
}

/// Página de jobs (`BulkJobPageOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkJobPage {
    pub items: Vec<BulkJob>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl BulkJobPage {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

/// Erro de validação de linha (`BulkRowErrorOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkRowError {
    pub row_number: i64,
    #[serde(default)]
    pub field: Option<String>,
    pub message: String,
}

/// Página do relatório de erros (`BulkRowErrorPageOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkRowErrorPage {
    pub items: Vec<BulkRowError>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl BulkRowErrorPage {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_parse_labels_and_flags() {
        assert_eq!(BulkJobStatus::parse("pending"), BulkJobStatus::Pending);
        assert_eq!(
            BulkJobStatus::parse(" completed_with_errors "),
            BulkJobStatus::CompletedWithErrors
        );
        assert_eq!(BulkJobStatus::parse("FAILED"), BulkJobStatus::Failed);
        assert_eq!(BulkJobStatus::parse("other"), BulkJobStatus::Pending);

        assert_eq!(BulkJobStatus::Pending.as_str(), "Pending");
        assert_eq!(BulkJobStatus::Processing.label(), "Processando");
        assert_eq!(BulkJobStatus::Completed.label(), "Concluído");
        assert_eq!(
            BulkJobStatus::CompletedWithErrors.label(),
            "Concluído com erros"
        );
        assert_eq!(BulkJobStatus::Failed.label(), "Falhou");

        assert!(BulkJobStatus::Pending.is_active());
        assert!(BulkJobStatus::Processing.is_active());
        assert!(!BulkJobStatus::Pending.is_terminal());
        assert!(BulkJobStatus::Completed.is_terminal());
        assert!(BulkJobStatus::CompletedWithErrors.is_terminal());
        assert!(BulkJobStatus::Failed.is_terminal());
        assert_eq!(BulkJobStatus::all().len(), 5);
    }

    #[test]
    fn job_progress_and_total_pages() {
        let mut job = BulkJob {
            total_rows: 200,
            processed_rows: 50,
            ..Default::default()
        };
        assert_eq!(job.progress_percent(), 25);
        assert_eq!(job.progress_label(), "50 / 200 linha(s) (25%)");
        job.processed_rows = 300;
        assert_eq!(job.progress_percent(), 100);
        job.total_rows = 0;
        assert_eq!(job.progress_percent(), 0);

        let page = BulkJobPage {
            items: vec![],
            page: 1,
            per_page: 20,
            total: 41,
        };
        assert_eq!(page.total_pages(), 3);
        assert_eq!(
            BulkJobPage {
                per_page: 0,
                total: 10,
                ..Default::default()
            }
            .total_pages(),
            1
        );
        assert_eq!(
            BulkRowErrorPage {
                per_page: 2,
                total: 5,
                ..Default::default()
            }
            .total_pages(),
            3
        );
        assert_eq!(BulkRowErrorPage::default().total_pages(), 1);
    }

    #[test]
    fn deserializes_backend_dtos() {
        let created: BulkJobCreated = serde_json::from_str(
            r#"{"job":{"id":"j1","file_name":"pedidos.csv","format":"csv","file_size_bytes":12,"uploaded_by":"u1","status":"CompletedWithErrors","total_rows":3,"processed_rows":3,"success_rows":1,"error_rows":2,"failure_reason":null,"created_at":"2026-12-01T12:00:00Z","started_at":"2026-12-01T12:00:01Z","finished_at":"2026-12-01T12:00:02Z"},"deduplicated":false}"#,
        )
        .unwrap();
        assert_eq!(
            created.job.status_enum(),
            BulkJobStatus::CompletedWithErrors
        );
        assert_eq!(created.job.progress_percent(), 100);
        assert!(!created.deduplicated);

        let errors: BulkRowErrorPage = serde_json::from_str(
            r#"{"items":[{"row_number":3,"field":"cliente","message":"blank"}],"page":2,"per_page":2,"total":5}"#,
        )
        .unwrap();
        assert_eq!(errors.items[0].row_number, 3);
        assert_eq!(errors.items[0].field.as_deref(), Some("cliente"));
        assert_eq!(errors.total_pages(), 3);
    }
}
