//! Porta que isola a aplicação do transporte HTTP de Feature Flags.
//!
//! Implementação real em `infrastructure::http_api` (server fns + reqwest);
//! testes injetam fakes. Todos os métodos preservam a lista completa de erros
//! (RN-008) via `DomainResult`.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::flags::domain::{
    CreateFlagForm, FeatureFlag, FeatureFlagPage, FlagAuditPage, FlagEvaluation, FlagFilter,
    UpdateFlagForm,
};

#[async_trait]
pub trait IFlagsApi: Send + Sync {
    async fn list(&self, token: &str, filter: FlagFilter) -> DomainResult<FeatureFlagPage>;
    async fn get(&self, token: &str, id: &str) -> DomainResult<FeatureFlag>;
    async fn create(&self, token: &str, form: CreateFlagForm) -> DomainResult<FeatureFlag>;
    async fn update(
        &self,
        token: &str,
        id: &str,
        form: UpdateFlagForm,
    ) -> DomainResult<FeatureFlag>;
    async fn archive(&self, token: &str, id: &str) -> DomainResult<FeatureFlag>;
    async fn history(
        &self,
        token: &str,
        id: &str,
        page: u32,
        per_page: u32,
    ) -> DomainResult<FlagAuditPage>;
    async fn evaluate(
        &self,
        token: &str,
        environment: &str,
        key: &str,
        subject: Option<String>,
    ) -> DomainResult<FlagEvaluation>;
}
