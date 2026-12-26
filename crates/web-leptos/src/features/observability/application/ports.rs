//! Porta que isola a aplicação do transporte HTTP da observabilidade.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::observability::domain::ObservabilityRaw;

#[async_trait]
pub trait IObservabilityApi: Send + Sync {
    async fn fetch_raw(&self) -> DomainResult<ObservabilityRaw>;
}
