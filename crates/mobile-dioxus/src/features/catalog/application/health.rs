use std::sync::Arc;

use shared_kernel::DomainResult;

use super::super::domain::{HealthDashboard, HealthGateway};

/// Consulta o resumo de saúde do portfólio.
pub struct GetHealthDashboardUseCase {
    gateway: Arc<dyn HealthGateway>,
}

impl GetHealthDashboardUseCase {
    pub fn new(gateway: Arc<dyn HealthGateway>) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self) -> DomainResult<HealthDashboard> {
        self.gateway.health_dashboard().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::catalog::application::test_support::{
        arc_health, errors, sample_dashboard, FakeHealthGateway,
    };

    #[tokio::test]
    async fn returns_dashboard_from_gateway() {
        let gateway = Arc::new(FakeHealthGateway::new());
        let use_case = GetHealthDashboardUseCase::new(arc_health(gateway.clone()));
        let dashboard = use_case.execute().await.unwrap();
        assert_eq!(dashboard, sample_dashboard());
        assert_eq!(gateway.calls(), 1);
    }

    #[tokio::test]
    async fn propagates_gateway_errors() {
        let gateway = Arc::new(FakeHealthGateway::with_result(Err(errors(&[
            "unauthorized",
        ]))));
        let use_case = GetHealthDashboardUseCase::new(arc_health(gateway));
        let errors_found = use_case.execute().await.unwrap_err();
        assert_eq!(errors_found.as_slice()[0].message(), "unauthorized");
    }
}
