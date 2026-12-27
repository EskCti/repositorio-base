use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::application::dto::HealthDashboardOutDTO;
use super::super::domain::{HealthDashboard, HealthGateway};
use crate::services::api_client::ApiClient;

/// Adapter HTTP do dashboard de saúde (`/api/health-dashboard` autenticado).
pub struct HttpHealthGateway {
    client: ApiClient,
}

impl HttpHealthGateway {
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl HealthGateway for HttpHealthGateway {
    async fn health_dashboard(&self) -> DomainResult<HealthDashboard> {
        let response: HealthDashboardOutDTO = self
            .client
            .get_authenticated("/api/health-dashboard")
            .await
            .map_err(DomainErrors::from)?;
        Ok(HealthDashboard::from(&response))
    }
}
