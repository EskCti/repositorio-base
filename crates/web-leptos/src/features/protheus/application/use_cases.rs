//! Caso de uso de apresentação da trilha Modernização Protheus.

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::protheus::application::ports::IProtheusTrackApi;
use crate::features::protheus::domain::ProtheusTrack;

pub struct GetProtheusTrackUseCase {
    api: Arc<dyn IProtheusTrackApi>,
}

impl GetProtheusTrackUseCase {
    pub fn new(api: Arc<dyn IProtheusTrackApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self) -> DomainResult<ProtheusTrack> {
        self.api.fetch_track().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::protheus::domain::{ProtheusProof, ProtheusTrack, ProtheusTrackStep};

    struct FakeProtheusTrackApi {
        ok: bool,
    }

    #[async_trait]
    impl IProtheusTrackApi for FakeProtheusTrackApi {
        async fn fetch_track(&self) -> DomainResult<ProtheusTrack> {
            if self.ok {
                Ok(ProtheusTrack {
                    steps: vec![ProtheusTrackStep {
                        idea_number: 21,
                        title: "API REST TLPP".into(),
                        problem: "p".into(),
                        method: vec!["req-protheus-discovery".into()],
                        proof: "proof".into(),
                        showcase_path: "/showcase/21".into(),
                        showcase_status: Some("Planned".into()),
                    }],
                    proof: ProtheusProof {
                        status: "Available".into(),
                        ..Default::default()
                    },
                })
            } else {
                Err(DomainErrors::from(vec![
                    DomainError::external("primeiro erro"),
                    DomainError::external("segundo erro"),
                ]))
            }
        }
    }

    #[tokio::test]
    async fn returns_track_on_success() {
        let use_case = GetProtheusTrackUseCase::new(Arc::new(FakeProtheusTrackApi { ok: true }));
        let track = use_case.execute().await.unwrap();
        assert_eq!(track.steps.len(), 1);
        assert!(track.proof.is_available());
    }

    #[tokio::test]
    async fn preserves_full_error_list() {
        let use_case = GetProtheusTrackUseCase::new(Arc::new(FakeProtheusTrackApi { ok: false }));
        let messages: Vec<String> = use_case
            .execute()
            .await
            .unwrap_err()
            .into_iter()
            .map(|error| error.message().to_string())
            .collect();
        assert_eq!(messages, vec!["primeiro erro", "segundo erro"]);
    }
}
