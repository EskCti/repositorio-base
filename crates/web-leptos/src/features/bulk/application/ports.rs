//! Porta que isola a aplicação do transporte HTTP do Bulk Process.
//!
//! Implementação real em `infrastructure::http_api` (server fns + reqwest);
//! testes injetam fakes. Todos os métodos preservam a lista completa de erros
//! (RN-008) via `DomainResult`.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::bulk::domain::{
    BulkJob, BulkJobCreated, BulkJobFilter, BulkJobForm, BulkJobPage, BulkRowErrorPage,
};

#[async_trait]
pub trait IBulkApi: Send + Sync {
    async fn create(&self, token: &str, form: BulkJobForm) -> DomainResult<BulkJobCreated>;
    async fn list(&self, token: &str, filter: BulkJobFilter) -> DomainResult<BulkJobPage>;
    async fn get(&self, token: &str, id: &str) -> DomainResult<BulkJob>;
    async fn list_errors(
        &self,
        token: &str,
        id: &str,
        page: u32,
        per_page: u32,
    ) -> DomainResult<BulkRowErrorPage>;
}
