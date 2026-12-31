//! Porta que isola a aplicação do transporte HTTP do precificador.
//!
//! Implementação real em `infrastructure::http_api` (server fns + reqwest);
//! testes injetam fakes. Todos os métodos preservam a lista completa de erros
//! (RN-008) via `DomainResult`.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::ml_pricing::domain::{
    DivergenceFilter, DivergenceReport, ImportForm, ImportReport, OfferDetail, OfferFilter,
    OfferPage, OfferPayload, PricingSimulationOut, PricingSimulationPayload,
};

#[async_trait]
pub trait IPricingApi: Send + Sync {
    async fn list_offers(&self, token: &str, filter: OfferFilter) -> DomainResult<OfferPage>;
    async fn get_offer(&self, token: &str, id: &str) -> DomainResult<OfferDetail>;
    async fn create_offer(&self, token: &str, payload: OfferPayload) -> DomainResult<OfferDetail>;
    async fn update_offer(
        &self,
        token: &str,
        id: &str,
        payload: OfferPayload,
    ) -> DomainResult<OfferDetail>;
    async fn delete_offer(&self, token: &str, id: &str) -> DomainResult<()>;
    async fn simulate(
        &self,
        token: &str,
        payload: PricingSimulationPayload,
    ) -> DomainResult<PricingSimulationOut>;
    async fn import(&self, token: &str, form: ImportForm) -> DomainResult<ImportReport>;
    async fn list_divergences(
        &self,
        token: &str,
        filter: DivergenceFilter,
    ) -> DomainResult<DivergenceReport>;
}
