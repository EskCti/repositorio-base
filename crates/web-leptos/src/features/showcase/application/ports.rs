//! Porta que isola a aplicação do transporte HTTP do Showcase.
//!
//! Implementação real em `infrastructure::http_api` (server fns + reqwest);
//! testes injetam fakes. Todos os métodos preservam a lista completa de erros
//! (RN-008) via `DomainResult`.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::showcase::domain::{
    ShowcaseDetail, ShowcaseFilter, ShowcaseForm, ShowcasePage,
};

#[async_trait]
pub trait IShowcaseApi: Send + Sync {
    async fn list(&self, filter: ShowcaseFilter) -> DomainResult<ShowcasePage>;
    async fn get_entry(&self, idea: u32) -> DomainResult<ShowcaseDetail>;
    async fn update_entry(
        &self,
        token: &str,
        idea: u32,
        form: ShowcaseForm,
    ) -> DomainResult<ShowcaseDetail>;
}
