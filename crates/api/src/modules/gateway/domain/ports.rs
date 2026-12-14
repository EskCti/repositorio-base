use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::models::{CustomersPage, OrdersPage};

/// Porta (driven) de consulta ao Protheus externo (implementada via ACL HTTP).
#[async_trait]
pub trait ProtheusGatewayPort: Send + Sync {
    async fn fetch_orders(&self) -> DomainResult<OrdersPage>;
    async fn fetch_customers(&self) -> DomainResult<CustomersPage>;
}

/// Porta de cache de respostas (implementação Redis ou in-memory).
#[async_trait]
pub trait GatewayCachePort: Send + Sync {
    async fn get(&self, key: &str) -> DomainResult<Option<String>>;
    async fn set(&self, key: &str, value: &str, ttl_seconds: u64) -> DomainResult<()>;
}

/// Porta de contagem de rate limit em janela fixa.
#[async_trait]
pub trait GatewayRateLimitPort: Send + Sync {
    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32>;
}

/// Porta agregada usada pelos use cases do Gateway.
pub trait GatewayStore: GatewayCachePort + GatewayRateLimitPort {}

impl<T> GatewayStore for T where T: GatewayCachePort + GatewayRateLimitPort {}
