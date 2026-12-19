use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::entities::{BulkJob, BulkOrder, BulkRowError};
use super::value_objects::{BulkJobStatus, FileFormat, FileHash, JobId};

/// Página de resultados com metadados de paginação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Resultado do parse de um arquivo de pedidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOrderFile {
    pub total_rows: i64,
    pub success_rows: i64,
    pub orders: Vec<BulkOrder>,
    pub errors: Vec<BulkRowError>,
}

impl ParsedOrderFile {
    pub fn error_rows(&self) -> i64 {
        self.total_rows.saturating_sub(self.success_rows).max(0)
    }
}

#[async_trait]
pub trait BulkJobRepository: Send + Sync {
    /// Insere se `(uploaded_by, file_sha256)` ainda não existir; retorna `true`
    /// quando o job foi criado e `false` quando já havia um job equivalente.
    async fn insert_if_absent(&self, job: &BulkJob) -> DomainResult<bool>;
    async fn find_by_id(&self, id: &JobId) -> DomainResult<Option<BulkJob>>;
    async fn find_by_uploader_and_hash(
        &self,
        uploaded_by: Uuid,
        file_hash: &FileHash,
    ) -> DomainResult<Option<BulkJob>>;
    async fn update(&self, job: &BulkJob) -> DomainResult<()>;
    async fn list(
        &self,
        status: Option<BulkJobStatus>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkJob>>;
    /// Retorna jobs em `Pending`/`Processing` para retomada no boot.
    async fn list_unfinished(&self) -> DomainResult<Vec<BulkJob>>;
    /// Marca jobs `Processing` como `Pending` (limpando `started_at`) e retorna os afetados.
    async fn reset_interrupted(&self) -> DomainResult<Vec<JobId>>;
}

#[async_trait]
pub trait BulkOrderRepository: Send + Sync {
    async fn insert_batch(&self, orders: &[BulkOrder]) -> DomainResult<()>;
    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()>;
}

#[async_trait]
pub trait BulkRowErrorRepository: Send + Sync {
    async fn insert_batch(&self, errors: &[BulkRowError]) -> DomainResult<()>;
    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()>;
    async fn list_by_job(
        &self,
        job_id: &JobId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkRowError>>;
}

/// Parser de arquivo de pedidos (CSV ou XML), em modo streaming.
pub trait OrderFileParser: Send + Sync {
    fn format(&self) -> FileFormat;
    /// Faz o parse do conteúdo e devolve pedidos válidos e erros por linha.
    /// Erros estruturais (arquivo malformado, cabeçalho inválido, limite
    /// excedido, DTD) retornam `Err`.
    fn parse(
        &self,
        job_id: &JobId,
        content: &[u8],
        max_rows: usize,
    ) -> DomainResult<ParsedOrderFile>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsed_error_rows_is_total_minus_success() {
        let empty = ParsedOrderFile {
            total_rows: 0,
            success_rows: 0,
            orders: vec![],
            errors: vec![],
        };
        assert_eq!(empty.error_rows(), 0);

        let parsed = ParsedOrderFile {
            total_rows: 5,
            success_rows: 3,
            orders: vec![],
            errors: vec![],
        };
        assert_eq!(parsed.error_rows(), 2);

        let clamped = ParsedOrderFile {
            total_rows: 1,
            success_rows: 3,
            orders: vec![],
            errors: vec![],
        };
        assert_eq!(clamped.error_rows(), 0);
    }
}
