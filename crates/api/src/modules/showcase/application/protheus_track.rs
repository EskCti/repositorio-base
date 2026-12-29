use std::sync::Arc;

use serde::Serialize;
use shared_kernel::DomainResult;
use utoipa::ToSchema;

use crate::modules::showcase::domain::ports::{ProtheusTrackProofPort, ShowcaseReadRepository};
use crate::modules::showcase::domain::{
    parse_protheus_track_dataset, ProtheusProofSnapshot, ProtheusTrackCatalog,
    DEFAULT_PROTHEUS_TRACK_JSON,
};

/// Passo público da trilha Modernização Protheus (complementado pelo Showcase).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusTrackStepOutDTO {
    pub idea_number: u8,
    pub title: String,
    pub problem: String,
    pub method: Vec<String>,
    pub proof: String,
    pub showcase_path: String,
    pub showcase_status: Option<String>,
}

/// Resultado de contrato da prova viva (contagens e amostra).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusProofContractOutDTO {
    pub orders_status: u16,
    pub orders_count: u32,
    pub customers_status: u16,
    pub customers_count: u32,
    pub sample_order: String,
}

/// Resultado de idempotência da prova viva (`201` → `200` mesmo recurso).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusProofIdempotencyOutDTO {
    pub first_status: u16,
    pub replay_status: u16,
    pub same_resource: bool,
}

/// Resultado de erro fiscal simulado da prova viva (`422` + erros).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusProofFiscalErrorOutDTO {
    pub status: u16,
    pub errors: Vec<String>,
}

/// Bloco de prova viva da trilha (`Available` ou `Unavailable`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusProofOutDTO {
    pub status: String,
    pub contract: Option<ProtheusProofContractOutDTO>,
    pub idempotency: Option<ProtheusProofIdempotencyOutDTO>,
    pub fiscal_error: Option<ProtheusProofFiscalErrorOutDTO>,
    pub errors: Vec<String>,
}

impl ProtheusProofOutDTO {
    pub fn from_snapshot(snapshot: &ProtheusProofSnapshot) -> Self {
        Self {
            status: snapshot.status.as_str().to_string(),
            contract: snapshot
                .contract
                .as_ref()
                .map(|contract| ProtheusProofContractOutDTO {
                    orders_status: contract.orders_status,
                    orders_count: contract.orders_count,
                    customers_status: contract.customers_status,
                    customers_count: contract.customers_count,
                    sample_order: contract.sample_order.clone(),
                }),
            idempotency: snapshot.idempotency.as_ref().map(|idempotency| {
                ProtheusProofIdempotencyOutDTO {
                    first_status: idempotency.first_status,
                    replay_status: idempotency.replay_status,
                    same_resource: idempotency.same_resource,
                }
            }),
            fiscal_error: snapshot.fiscal_error.as_ref().map(|fiscal| {
                ProtheusProofFiscalErrorOutDTO {
                    status: fiscal.status,
                    errors: fiscal.errors.clone(),
                }
            }),
            errors: snapshot.errors.clone(),
        }
    }
}

/// Contrato público da trilha Modernização Protheus (`GET /api/protheus-track`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProtheusTrackOutDTO {
    pub steps: Vec<ProtheusTrackStepOutDTO>,
    pub proof: ProtheusProofOutDTO,
}

/// Query pública da trilha: catálogo curado + entradas 21..24 + prova viva.
pub struct GetProtheusTrackQuery {
    read: Arc<dyn ShowcaseReadRepository>,
    proof: Arc<dyn ProtheusTrackProofPort>,
}

impl GetProtheusTrackQuery {
    pub fn new(
        read: Arc<dyn ShowcaseReadRepository>,
        proof: Arc<dyn ProtheusTrackProofPort>,
    ) -> Self {
        Self { read, proof }
    }

    /// Executa com o dataset curado embutido.
    pub async fn execute(&self) -> DomainResult<ProtheusTrackOutDTO> {
        self.execute_with_dataset(DEFAULT_PROTHEUS_TRACK_JSON).await
    }

    /// Executa com um dataset informado (usado nos testes de catálogo inválido).
    pub async fn execute_with_dataset(&self, raw: &str) -> DomainResult<ProtheusTrackOutDTO> {
        let catalog = parse_protheus_track_dataset(raw)?;
        let snapshot = self.proof.fetch_proof().await?;
        self.compose(catalog, snapshot).await
    }

    async fn compose(
        &self,
        catalog: ProtheusTrackCatalog,
        snapshot: ProtheusProofSnapshot,
    ) -> DomainResult<ProtheusTrackOutDTO> {
        let mut steps = Vec::with_capacity(catalog.steps().len());
        for step in catalog.steps() {
            let entry = self.read.find_by_idea_number(step.idea_number()).await?;
            let (title, showcase_status) = match entry {
                Some(entry) => (entry.title, Some(entry.status.as_str().to_string())),
                None => (step.title().as_str().to_string(), None),
            };
            steps.push(ProtheusTrackStepOutDTO {
                idea_number: step.idea_number().as_u8(),
                title,
                problem: step.problem().as_str().to_string(),
                method: step
                    .method()
                    .iter()
                    .map(|skill| skill.as_str().to_string())
                    .collect(),
                proof: step.proof().as_str().to_string(),
                showcase_path: format!("/showcase/{}", step.idea_number().as_u8()),
                showcase_status,
            });
        }
        Ok(ProtheusTrackOutDTO {
            steps,
            proof: ProtheusProofOutDTO::from_snapshot(&snapshot),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::DomainErrors;

    use crate::modules::showcase::application::test_support::{
        read_repository, sample_detail, FakeShowcaseReadRepository,
    };
    use crate::modules::showcase::domain::{
        ProtheusProofContract, ProtheusProofFiscalError, ProtheusProofIdempotency,
    };

    struct FakeProofPort {
        result: Result<ProtheusProofSnapshot, DomainErrors>,
    }

    impl FakeProofPort {
        fn available() -> Self {
            Self {
                result: Ok(ProtheusProofSnapshot::available(
                    ProtheusProofContract {
                        orders_status: 200,
                        orders_count: 2,
                        customers_status: 200,
                        customers_count: 2,
                        sample_order: "C000001".into(),
                    },
                    ProtheusProofIdempotency {
                        first_status: 201,
                        replay_status: 200,
                        same_resource: true,
                    },
                    ProtheusProofFiscalError {
                        status: 422,
                        errors: vec!["ncm is required".into()],
                    },
                )),
            }
        }

        fn unavailable() -> Self {
            Self {
                result: Ok(ProtheusProofSnapshot::unavailable(vec![
                    "mock-protheus unavailable".into(),
                ])),
            }
        }

        fn failing() -> Self {
            Self {
                result: Err(DomainErrors::single("unexpected proof error")),
            }
        }
    }

    #[async_trait]
    impl ProtheusTrackProofPort for FakeProofPort {
        async fn fetch_proof(&self) -> DomainResult<ProtheusProofSnapshot> {
            self.result.clone()
        }
    }

    fn query(
        read: Arc<FakeShowcaseReadRepository>,
        proof: Arc<FakeProofPort>,
    ) -> GetProtheusTrackQuery {
        GetProtheusTrackQuery::new(read_repository(read), proof)
    }

    fn read_with_entries() -> Arc<FakeShowcaseReadRepository> {
        let read = Arc::new(FakeShowcaseReadRepository::new());
        for idea in 21..=24 {
            read.insert_detail(sample_detail(idea));
        }
        read
    }

    #[tokio::test]
    async fn composes_four_ordered_steps_with_showcase_entries_and_available_proof() {
        let read = read_with_entries();
        let proof = Arc::new(FakeProofPort::available());
        let output = query(read, proof).execute().await.unwrap();

        assert_eq!(output.steps.len(), 4);
        let ideas: Vec<u8> = output.steps.iter().map(|step| step.idea_number).collect();
        assert_eq!(ideas, vec![21, 22, 23, 24]);
        assert_eq!(output.steps[0].title, "Idea 21");
        assert_eq!(
            output.steps[0].showcase_status.as_deref(),
            Some("InProgress")
        );
        assert_eq!(output.steps[0].showcase_path, "/showcase/21");
        assert!(output.steps[0]
            .method
            .contains(&"req-protheus-discovery".to_string()));
        assert!(!output.steps[0].problem.is_empty());
        assert!(!output.steps[0].proof.is_empty());

        assert_eq!(output.proof.status, "Available");
        let contract = output.proof.contract.expect("contract");
        assert_eq!(contract.orders_status, 200);
        assert_eq!(contract.orders_count, 2);
        assert_eq!(contract.customers_status, 200);
        assert_eq!(contract.customers_count, 2);
        assert_eq!(contract.sample_order, "C000001");
        let idempotency = output.proof.idempotency.expect("idempotency");
        assert_eq!(idempotency.first_status, 201);
        assert_eq!(idempotency.replay_status, 200);
        assert!(idempotency.same_resource);
        let fiscal = output.proof.fiscal_error.expect("fiscal");
        assert_eq!(fiscal.status, 422);
        assert_eq!(fiscal.errors, vec!["ncm is required"]);
        assert!(output.proof.errors.is_empty());
    }

    #[tokio::test]
    async fn falls_back_to_catalog_when_showcase_entries_are_missing() {
        let read = Arc::new(FakeShowcaseReadRepository::new());
        let proof = Arc::new(FakeProofPort::available());
        let output = query(read, proof).execute().await.unwrap();

        assert_eq!(output.steps.len(), 4);
        assert_eq!(output.steps[0].title, "API REST TLPP");
        assert!(output
            .steps
            .iter()
            .all(|step| step.showcase_status.is_none()));
        assert_eq!(output.steps[0].showcase_path, "/showcase/21");
    }

    #[tokio::test]
    async fn keeps_steps_when_proof_is_unavailable() {
        let read = read_with_entries();
        let proof = Arc::new(FakeProofPort::unavailable());
        let output = query(read, proof).execute().await.unwrap();

        assert_eq!(output.steps.len(), 4);
        assert_eq!(output.proof.status, "Unavailable");
        assert!(output.proof.contract.is_none());
        assert!(output.proof.idempotency.is_none());
        assert!(output.proof.fiscal_error.is_none());
        assert_eq!(output.proof.errors, vec!["mock-protheus unavailable"]);
    }

    #[tokio::test]
    async fn propagates_invalid_catalog_and_proof_errors() {
        let read = Arc::new(FakeShowcaseReadRepository::new());
        let proof = Arc::new(FakeProofPort::available());
        let errors = query(read.clone(), proof)
            .execute_with_dataset("not-json")
            .await
            .unwrap_err();
        assert!(errors.as_slice()[0]
            .message()
            .contains("invalid protheus track dataset"));

        let errors = query(read, Arc::new(FakeProofPort::failing()))
            .execute()
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "unexpected proof error");
    }

    #[test]
    fn proof_dto_maps_snapshot_fields() {
        let snapshot = ProtheusProofSnapshot::available(
            ProtheusProofContract {
                orders_status: 200,
                orders_count: 1,
                customers_status: 200,
                customers_count: 1,
                sample_order: "C000001".into(),
            },
            ProtheusProofIdempotency {
                first_status: 201,
                replay_status: 200,
                same_resource: true,
            },
            ProtheusProofFiscalError {
                status: 422,
                errors: vec!["ean is required".into()],
            },
        );
        let dto = ProtheusProofOutDTO::from_snapshot(&snapshot);
        assert_eq!(dto.status, "Available");
        assert_eq!(dto.contract.unwrap().orders_count, 1);
        assert!(dto.idempotency.unwrap().same_resource);
        assert_eq!(dto.fiscal_error.unwrap().errors, vec!["ean is required"]);

        let unavailable =
            ProtheusProofOutDTO::from_snapshot(&ProtheusProofSnapshot::unavailable(vec![
                "down".into()
            ]));
        assert_eq!(unavailable.status, "Unavailable");
        assert!(unavailable.contract.is_none());
        assert_eq!(unavailable.errors, vec!["down"]);
    }

    #[test]
    fn step_dto_serde_uses_contract_names() {
        let step = ProtheusTrackStepOutDTO {
            idea_number: 21,
            title: "API REST TLPP".into(),
            problem: "problem".into(),
            method: vec!["req-protheus-discovery".into()],
            proof: "proof".into(),
            showcase_path: "/showcase/21".into(),
            showcase_status: Some("Planned".into()),
        };
        let value = serde_json::to_value(&step).unwrap();
        assert_eq!(value["idea_number"], 21);
        assert_eq!(value["showcase_path"], "/showcase/21");
        assert_eq!(value["showcase_status"], "Planned");
    }
}
