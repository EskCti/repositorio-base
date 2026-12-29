//! DTOs espelho de `GET /api/protheus-track`.
//!
//! Nenhuma regra de negócio: apenas normalização de exibição e decisões de
//! apresentação (disponível/indisponível).

use serde::{Deserialize, Serialize};

/// Passo da trilha Modernização Protheus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusTrackStep {
    pub idea_number: u32,
    pub title: String,
    #[serde(default)]
    pub problem: String,
    #[serde(default)]
    pub method: Vec<String>,
    #[serde(default)]
    pub proof: String,
    #[serde(default)]
    pub showcase_path: String,
    #[serde(default)]
    pub showcase_status: Option<String>,
}

impl ProtheusTrackStep {
    pub fn idea_label(&self) -> String {
        format!("#{:02}", self.idea_number)
    }

    pub fn showcase_link(&self) -> String {
        if self.showcase_path.trim().is_empty() {
            format!("/showcase/{}", self.idea_number)
        } else {
            self.showcase_path.clone()
        }
    }
}

/// Resultado da prova de contrato (pedidos/clientes).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusProofContract {
    #[serde(default)]
    pub orders_status: u16,
    #[serde(default)]
    pub orders_count: u32,
    #[serde(default)]
    pub customers_status: u16,
    #[serde(default)]
    pub customers_count: u32,
    #[serde(default)]
    pub sample_order: String,
}

/// Resultado da prova de idempotência (`201` → `200` mesmo recurso).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusProofIdempotency {
    #[serde(default)]
    pub first_status: u16,
    #[serde(default)]
    pub replay_status: u16,
    #[serde(default)]
    pub same_resource: bool,
}

/// Resultado da prova de erro fiscal simulado (`422` + erros).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusProofFiscalError {
    #[serde(default)]
    pub status: u16,
    #[serde(default)]
    pub errors: Vec<String>,
}

/// Bloco de prova viva da trilha.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusProof {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub contract: Option<ProtheusProofContract>,
    #[serde(default)]
    pub idempotency: Option<ProtheusProofIdempotency>,
    #[serde(default)]
    pub fiscal_error: Option<ProtheusProofFiscalError>,
    #[serde(default)]
    pub errors: Vec<String>,
}

impl ProtheusProof {
    pub fn is_available(&self) -> bool {
        self.status.eq_ignore_ascii_case("Available")
    }

    pub fn is_unavailable(&self) -> bool {
        self.status.eq_ignore_ascii_case("Unavailable")
    }

    pub fn status_label(&self) -> &'static str {
        if self.is_available() {
            "Prova viva disponível"
        } else if self.is_unavailable() {
            "Prova viva indisponível"
        } else {
            "Prova viva sem status"
        }
    }

    pub fn availability_note(&self) -> &'static str {
        if self.is_unavailable() {
            "O mock Protheus não respondeu; os passos da trilha continuam disponíveis."
        } else if self.is_available() {
            "Contrato, idempotência e erro fiscal demonstráveis contra o mock Protheus."
        } else {
            "Status da prova não informado pela API."
        }
    }
}

/// Contrato público da trilha (`GET /api/protheus-track`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtheusTrack {
    #[serde(default)]
    pub steps: Vec<ProtheusTrackStep>,
    #[serde(default)]
    pub proof: ProtheusProof,
}

impl ProtheusTrack {
    pub fn ordered_steps(&self) -> Vec<ProtheusTrackStep> {
        let mut steps = self.steps.clone();
        steps.sort_by_key(|step| step.idea_number);
        steps
    }

    pub fn method_skills(&self) -> Vec<String> {
        let mut skills: Vec<String> = self
            .steps
            .iter()
            .flat_map(|step| step.method.iter().cloned())
            .collect();
        skills.sort();
        skills.dedup();
        skills
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_payload() -> serde_json::Value {
        serde_json::json!({
            "steps": [
                {
                    "idea_number": 21,
                    "title": "API REST TLPP",
                    "problem": "problema",
                    "method": ["req-protheus-discovery", "test-protheus-contract"],
                    "proof": "prova",
                    "showcase_path": "/showcase/21",
                    "showcase_status": "Planned"
                },
                {
                    "idea_number": 22,
                    "title": "Portal do cliente",
                    "problem": "problema 2",
                    "method": ["core-protheus-anticorruption"],
                    "proof": "prova 2",
                    "showcase_path": "/showcase/22",
                    "showcase_status": null
                }
            ],
            "proof": {
                "status": "Available",
                "contract": {
                    "orders_status": 200,
                    "orders_count": 2,
                    "customers_status": 200,
                    "customers_count": 2,
                    "sample_order": "C000001"
                },
                "idempotency": {
                    "first_status": 201,
                    "replay_status": 200,
                    "same_resource": true
                },
                "fiscal_error": {
                    "status": 422,
                    "errors": ["ncm is required"]
                },
                "errors": []
            }
        })
    }

    #[test]
    fn deserializes_track_steps_and_available_proof() {
        let track: ProtheusTrack = serde_json::from_value(sample_payload()).unwrap();
        assert_eq!(track.steps.len(), 2);
        assert_eq!(track.steps[0].idea_label(), "#21");
        assert_eq!(track.steps[0].showcase_link(), "/showcase/21");
        assert_eq!(track.steps[1].showcase_status, None);
        assert!(track.proof.is_available());
        assert!(!track.proof.is_unavailable());
        assert_eq!(track.proof.status_label(), "Prova viva disponível");
        assert!(track.proof.availability_note().contains("Contrato"));
        let contract = track.proof.contract.unwrap();
        assert_eq!(contract.orders_count, 2);
        let idempotency = track.proof.idempotency.unwrap();
        assert!(idempotency.same_resource);
        assert_eq!(track.proof.fiscal_error.unwrap().errors.len(), 1);
    }

    #[test]
    fn handles_unavailable_and_unknown_proof_states() {
        let unavailable: ProtheusProof = serde_json::from_value(
            serde_json::json!({"status": "Unavailable", "errors": ["down"]}),
        )
        .unwrap();
        assert!(unavailable.is_unavailable());
        assert_eq!(unavailable.status_label(), "Prova viva indisponível");
        assert!(unavailable.availability_note().contains("mock Protheus"));
        assert!(unavailable.contract.is_none());

        let unknown: ProtheusProof = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(!unknown.is_available());
        assert!(!unknown.is_unavailable());
        assert_eq!(unknown.status_label(), "Prova viva sem status");
        assert!(unknown.availability_note().contains("não informado"));
    }

    #[test]
    fn step_fallbacks_and_track_helpers() {
        let step = ProtheusTrackStep {
            idea_number: 24,
            title: "Marketplaces".into(),
            problem: "p".into(),
            method: vec!["test-protheus-contract".into()],
            proof: "proof".into(),
            showcase_path: String::new(),
            showcase_status: None,
        };
        assert_eq!(step.showcase_link(), "/showcase/24");

        let track: ProtheusTrack = serde_json::from_value(sample_payload()).unwrap();
        let ordered = track.ordered_steps();
        assert_eq!(ordered[0].idea_number, 21);
        let skills = track.method_skills();
        assert!(skills.contains(&"req-protheus-discovery".to_string()));
        assert!(skills.contains(&"core-protheus-anticorruption".to_string()));
        assert_eq!(skills.len(), 3);

        let reverse: ProtheusTrack = serde_json::from_value(serde_json::json!({
            "steps": [
                {"idea_number": 22, "title": "Portal", "method": []},
                {"idea_number": 21, "title": "API", "method": []}
            ]
        }))
        .unwrap();
        assert_eq!(reverse.ordered_steps()[0].idea_number, 21);
        assert!(reverse.proof.status.is_empty());
    }
}
