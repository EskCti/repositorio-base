//! Porta que isola a aplicação do transporte HTTP da trilha Protheus.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::protheus::domain::ProtheusTrack;

#[async_trait]
pub trait IProtheusTrackApi: Send + Sync {
    async fn fetch_track(&self) -> DomainResult<ProtheusTrack>;
}
