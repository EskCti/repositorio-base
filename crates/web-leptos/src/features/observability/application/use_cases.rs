//! Casos de uso de apresentação do painel de observabilidade.

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::observability::application::ports::IObservabilityApi;
use crate::features::observability::domain::{
    parse_prometheus, ObservabilityOverview, ObservabilitySummary,
};

pub struct GetObservabilityOverviewUseCase {
    api: Arc<dyn IObservabilityApi>,
}

impl GetObservabilityOverviewUseCase {
    pub fn new(api: Arc<dyn IObservabilityApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self) -> DomainResult<ObservabilityOverview> {
        let raw = self.api.fetch_raw().await?;
        let samples = parse_prometheus(&raw.metrics_text);
        let summary = ObservabilitySummary::from_samples(&samples);
        Ok(ObservabilityOverview {
            health_status: raw.health_status,
            summary,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::observability::domain::ObservabilityRaw;

    struct FakeObservabilityApi {
        raw: Option<ObservabilityRaw>,
    }

    #[async_trait]
    impl IObservabilityApi for FakeObservabilityApi {
        async fn fetch_raw(&self) -> DomainResult<ObservabilityRaw> {
            match &self.raw {
                Some(raw) => Ok(raw.clone()),
                None => Err(DomainErrors::from(vec![
                    DomainError::external("primeiro erro"),
                    DomainError::external("segundo erro"),
                ])),
            }
        }
    }

    #[tokio::test]
    async fn composes_health_and_metrics_summary() {
        let raw = ObservabilityRaw {
            health_status: "ok".into(),
            metrics_text: concat!(
                "http_requests_total{method=\"GET\",route=\"/health\",status=\"200\"} 2\n",
                "http_requests_total{method=\"GET\",route=\"/fail\",status=\"503\"} 1\n",
                "http_requests_in_flight{method=\"GET\",route=\"/slow\"} 1\n"
            )
            .into(),
        };
        let overview =
            GetObservabilityOverviewUseCase::new(Arc::new(FakeObservabilityApi { raw: Some(raw) }))
                .execute()
                .await
                .expect("overview");
        assert_eq!(overview.health_status, "ok");
        assert_eq!(overview.summary.total_requests, 3);
        assert_eq!(overview.summary.error_requests, 1);
        assert_eq!(overview.summary.in_flight, 1);
        assert_eq!(overview.summary.routes.len(), 2);
    }

    #[tokio::test]
    async fn propagates_api_errors_with_all_messages() {
        let errors =
            GetObservabilityOverviewUseCase::new(Arc::new(FakeObservabilityApi { raw: None }))
                .execute()
                .await
                .unwrap_err();
        let messages: Vec<String> = errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect();
        assert_eq!(messages, vec!["primeiro erro", "segundo erro"]);
    }
}
