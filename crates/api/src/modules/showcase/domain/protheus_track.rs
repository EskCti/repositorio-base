use serde::Deserialize;
use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};

use super::value_objects::IdeaNumber;

/// Dataset curado da trilha "Modernização Protheus" (`seed/protheus_track.json`).
pub const DEFAULT_PROTHEUS_TRACK_JSON: &str =
    include_str!("../../../../../../seed/protheus_track.json");

/// Quantidade fixa de passos da trilha Protheus.
pub const PROTHEUS_TRACK_STEPS: usize = 4;

/// Título de um passo da trilha: `trim` + 2..=120 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackTitle(String);

impl TrackTitle {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("track title must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "track title must have at least 2 characters",
            ));
        }
        if length > 120 {
            errors.add(DomainError::validation(
                "track title must have at most 120 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TrackTitle {}

/// Problema de negócio endereçado pelo passo: `trim` + não vazio + máx. 1000.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackProblem(String);

impl TrackProblem {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("track problem must not be blank"));
        }
        if value.chars().count() > 1000 {
            errors.add(DomainError::validation(
                "track problem must have at most 1000 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TrackProblem {}

/// Skill do método Protheus: `trim` + não vazio + máx. 120.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackMethodSkill(String);

impl TrackMethodSkill {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation(
                "track method skill must not be blank",
            ));
        }
        if value.chars().count() > 120 {
            errors.add(DomainError::validation(
                "track method skill must have at most 120 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TrackMethodSkill {}

/// Prova (como demonstrar) do passo: `trim` + não vazio + máx. 1000.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackProof(String);

impl TrackProof {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("track proof must not be blank"));
        }
        if value.chars().count() > 1000 {
            errors.add(DomainError::validation(
                "track proof must have at most 1000 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TrackProof {}

/// Passo curado da trilha Modernização Protheus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusTrackStep {
    idea_number: IdeaNumber,
    title: TrackTitle,
    problem: TrackProblem,
    method: Vec<TrackMethodSkill>,
    proof: TrackProof,
}

impl ProtheusTrackStep {
    pub fn try_new(
        idea_number: IdeaNumber,
        title: TrackTitle,
        problem: TrackProblem,
        method: Vec<TrackMethodSkill>,
        proof: TrackProof,
    ) -> DomainResult<Self> {
        if method.is_empty() {
            return Err(DomainErrors::single(
                "track method must have at least one skill",
            ));
        }
        Ok(Self {
            idea_number,
            title,
            problem,
            method,
            proof,
        })
    }

    pub fn idea_number(&self) -> IdeaNumber {
        self.idea_number
    }

    pub fn title(&self) -> &TrackTitle {
        &self.title
    }

    pub fn problem(&self) -> &TrackProblem {
        &self.problem
    }

    pub fn method(&self) -> &[TrackMethodSkill] {
        &self.method
    }

    pub fn proof(&self) -> &TrackProof {
        &self.proof
    }
}

/// Catálogo curado e ordenado dos 4 passos (`21..=24`, `Protheus`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusTrackCatalog {
    steps: Vec<ProtheusTrackStep>,
}

impl ProtheusTrackCatalog {
    pub fn try_new(steps: Vec<ProtheusTrackStep>) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        if steps.len() != PROTHEUS_TRACK_STEPS {
            errors.add(DomainError::validation(
                "protheus track must contain exactly 4 steps",
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut previous = None;
        for step in &steps {
            let idea = step.idea_number().as_u8();
            if !(IdeaNumber::PROTHEUS_MIN..=IdeaNumber::MAX).contains(&idea) {
                errors.add(DomainError::validation(format!(
                    "protheus track idea number must be between 21 and 24: {idea}"
                )));
            }
            if !seen.insert(idea) {
                errors.add(DomainError::validation(format!(
                    "duplicate protheus track idea number {idea}"
                )));
            }
            if let Some(prev) = previous {
                if idea <= prev {
                    errors.add(DomainError::validation(
                        "protheus track steps must be ordered 21..24",
                    ));
                }
            }
            previous = Some(idea);
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self { steps })
    }

    pub fn steps(&self) -> &[ProtheusTrackStep] {
        &self.steps
    }
}

#[derive(Debug, Deserialize)]
struct RawProtheusTrackStep {
    idea_number: i64,
    title: String,
    problem: String,
    method: Vec<String>,
    proof: String,
}

/// Parseia e valida o dataset curado da trilha, acumulando a lista completa de erros.
pub fn parse_protheus_track_dataset(raw: &str) -> DomainResult<ProtheusTrackCatalog> {
    let inputs: Vec<RawProtheusTrackStep> = serde_json::from_str(raw).map_err(|error| {
        DomainErrors::single(format!("invalid protheus track dataset: {error}"))
    })?;

    let mut errors = DomainErrors::new();
    let mut steps = Vec::with_capacity(inputs.len());

    for input in inputs {
        let idea_number = if (1..=24).contains(&input.idea_number) {
            accumulate(IdeaNumber::try_new(input.idea_number as u8), &mut errors)
        } else {
            errors.add(DomainError::validation(
                "idea number must be between 1 and 24",
            ));
            None
        };
        let title = accumulate(TrackTitle::try_new(&input.title), &mut errors);
        let problem = accumulate(TrackProblem::try_new(&input.problem), &mut errors);
        let proof = accumulate(TrackProof::try_new(&input.proof), &mut errors);

        let mut method = Vec::with_capacity(input.method.len());
        for skill in &input.method {
            if let Some(parsed) = accumulate(TrackMethodSkill::try_new(skill), &mut errors) {
                method.push(parsed);
            }
        }
        if input.method.is_empty() {
            errors.add(DomainError::validation(
                "track method must have at least one skill",
            ));
        }

        if let (Some(idea_number), Some(title), Some(problem), Some(proof)) =
            (idea_number, title, problem, proof)
        {
            if let Some(step) = accumulate(
                ProtheusTrackStep::try_new(idea_number, title, problem, method, proof),
                &mut errors,
            ) {
                steps.push(step);
            }
        }
    }

    match ProtheusTrackCatalog::try_new(steps) {
        Ok(catalog) if errors.is_empty() => Ok(catalog),
        Ok(_) => Err(errors),
        Err(found) => {
            errors.extend(found);
            Err(errors)
        }
    }
}

/// Catálogo embutido validado (usado pela query pública da trilha).
pub fn embedded_protheus_track() -> DomainResult<ProtheusTrackCatalog> {
    parse_protheus_track_dataset(DEFAULT_PROTHEUS_TRACK_JSON)
}

fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

/// Status da prova viva contra o mock Protheus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtheusProofStatus {
    Available,
    Unavailable,
}

impl ProtheusProofStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::Unavailable => "Unavailable",
        }
    }
}

/// Resultado resumido da prova de contrato (pedidos/clientes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusProofContract {
    pub orders_status: u16,
    pub orders_count: u32,
    pub customers_status: u16,
    pub customers_count: u32,
    pub sample_order: String,
}

/// Resultado resumido da prova de idempotência (201 → 200 com o mesmo recurso).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusProofIdempotency {
    pub first_status: u16,
    pub replay_status: u16,
    pub same_resource: bool,
}

/// Resultado resumido da prova de erro fiscal (422 com erros acumulados).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusProofFiscalError {
    pub status: u16,
    pub errors: Vec<String>,
}

/// Snapshot da prova viva. `Unavailable` nunca é erro HTTP: a trilha segue com 200.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtheusProofSnapshot {
    pub status: ProtheusProofStatus,
    pub contract: Option<ProtheusProofContract>,
    pub idempotency: Option<ProtheusProofIdempotency>,
    pub fiscal_error: Option<ProtheusProofFiscalError>,
    pub errors: Vec<String>,
}

impl ProtheusProofSnapshot {
    pub fn available(
        contract: ProtheusProofContract,
        idempotency: ProtheusProofIdempotency,
        fiscal_error: ProtheusProofFiscalError,
    ) -> Self {
        Self {
            status: ProtheusProofStatus::Available,
            contract: Some(contract),
            idempotency: Some(idempotency),
            fiscal_error: Some(fiscal_error),
            errors: Vec::new(),
        }
    }

    pub fn unavailable(errors: Vec<String>) -> Self {
        Self {
            status: ProtheusProofStatus::Unavailable,
            contract: None,
            idempotency: None,
            fiscal_error: None,
            errors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::showcase::domain::ShowcaseTrack;

    fn valid_dataset() -> Vec<serde_json::Value> {
        (21..=24)
            .map(|idea| {
                serde_json::json!({
                    "idea_number": idea,
                    "title": format!("Step {idea}"),
                    "problem": format!("problem {idea}"),
                    "method": ["req-protheus-discovery"],
                    "proof": format!("proof {idea}"),
                })
            })
            .collect()
    }

    #[test]
    fn embedded_dataset_has_four_ordered_steps_and_all_skills() {
        let catalog = embedded_protheus_track().unwrap();
        let steps = catalog.steps();
        assert_eq!(steps.len(), 4);
        let ideas: Vec<u8> = steps
            .iter()
            .map(|step| step.idea_number().as_u8())
            .collect();
        assert_eq!(ideas, vec![21, 22, 23, 24]);
        assert!(steps
            .iter()
            .all(|step| { ShowcaseTrack::Protheus.matches_idea_number(step.idea_number()) }));

        let skills: std::collections::BTreeSet<&str> = steps
            .iter()
            .flat_map(|step| step.method().iter().map(TrackMethodSkill::as_str))
            .collect();
        for expected in [
            "req-protheus-discovery",
            "req-protheus-migration-strategy",
            "backend-protheus-api-tlpp",
            "core-protheus-anticorruption",
            "test-protheus-contract",
        ] {
            assert!(skills.contains(expected), "missing skill {expected}");
        }
        assert_eq!(steps[0].title().as_str(), "API REST TLPP");
    }

    #[test]
    fn track_accepts_boundaries_for_each_vo() {
        let title = TrackTitle::try_new(&"a".repeat(120)).unwrap();
        assert_eq!(title.as_str().len(), 120);
        let problem = TrackProblem::try_new(&"b".repeat(1000)).unwrap();
        assert_eq!(problem.as_str().len(), 1000);
        let proof = TrackProof::try_new(&"c".repeat(1000)).unwrap();
        assert_eq!(proof.as_str().len(), 1000);
        let skill = TrackMethodSkill::try_new(&"d".repeat(120)).unwrap();
        assert_eq!(skill.as_str().len(), 120);
        assert!(TrackTitle::try_new("x").is_err());
        assert!(TrackTitle::try_new(&"a".repeat(121)).is_err());
        assert!(TrackProblem::try_new(&"b".repeat(1001)).is_err());
        assert!(TrackProof::try_new(&"c".repeat(1001)).is_err());
        assert!(TrackMethodSkill::try_new(&"d".repeat(121)).is_err());
    }

    #[test]
    fn parser_accepts_valid_dataset_and_trims_fields() {
        let dataset = serde_json::to_string(&valid_dataset()).unwrap();
        let catalog = parse_protheus_track_dataset(&dataset).unwrap();
        assert_eq!(catalog.steps().len(), 4);
        assert_eq!(catalog.steps()[0].problem().as_str(), "problem 21");

        let mut padded = valid_dataset();
        padded[0]["title"] = "  API  ".into();
        let catalog =
            parse_protheus_track_dataset(&serde_json::to_string(&padded).unwrap()).unwrap();
        assert_eq!(catalog.steps()[0].title().as_str(), "API");
    }

    #[test]
    fn parser_rejects_invalid_json() {
        let errors = parse_protheus_track_dataset("not-json").unwrap_err();
        assert!(errors.as_slice()[0]
            .message()
            .contains("invalid protheus track dataset"));
    }

    #[test]
    fn parser_rejects_wrong_count_and_out_of_range_ideas() {
        let mut dataset = valid_dataset();
        dataset.pop();
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("exactly 4 steps")));

        let mut dataset = valid_dataset();
        dataset[0]["idea_number"] = 20.into();
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("between 21 and 24")));

        let mut dataset = valid_dataset();
        dataset[3]["idea_number"] = 25.into();
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("between 1 and 24")));
    }

    #[test]
    fn parser_rejects_duplicates_and_unordered_steps() {
        let mut dataset = valid_dataset();
        dataset[3]["idea_number"] = 22.into();
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        assert!(errors.as_slice().iter().any(|error| error
            .message()
            .contains("duplicate protheus track idea number 22")));

        let mut dataset = valid_dataset();
        dataset[1]["idea_number"] = 23.into();
        dataset[2]["idea_number"] = 22.into();
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("ordered 21..24")));
    }

    #[test]
    fn parser_rejects_blank_fields_and_empty_method_accumulating_errors() {
        let mut dataset = valid_dataset();
        dataset[0]["title"] = " ".into();
        dataset[0]["problem"] = "  ".into();
        dataset[0]["method"] = serde_json::json!([]);
        dataset[0]["proof"] = "".into();
        dataset[1]["method"] = serde_json::json!(["  "]);
        let errors =
            parse_protheus_track_dataset(&serde_json::to_string(&dataset).unwrap()).unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert!(messages.iter().any(|msg| msg.contains("track title")));
        assert!(messages.iter().any(|msg| msg.contains("track problem")));
        assert!(messages.iter().any(|msg| msg.contains("track proof")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("track method skill")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("at least one skill")));
    }

    #[test]
    fn step_requires_non_empty_method() {
        let idea = IdeaNumber::try_new(21).unwrap();
        let title = TrackTitle::try_new("API").unwrap();
        let problem = TrackProblem::try_new("problem").unwrap();
        let proof = TrackProof::try_new("proof").unwrap();
        let errors =
            ProtheusTrackStep::try_new(idea, title, problem, Vec::new(), proof).unwrap_err();
        assert!(errors.as_slice()[0]
            .message()
            .contains("at least one skill"));
    }

    #[test]
    fn proof_snapshots_and_status_render() {
        let contract = ProtheusProofContract {
            orders_status: 200,
            orders_count: 2,
            customers_status: 200,
            customers_count: 2,
            sample_order: "C000001".into(),
        };
        let idempotency = ProtheusProofIdempotency {
            first_status: 201,
            replay_status: 200,
            same_resource: true,
        };
        let fiscal = ProtheusProofFiscalError {
            status: 422,
            errors: vec!["ncm is required".into()],
        };
        let snapshot =
            ProtheusProofSnapshot::available(contract.clone(), idempotency.clone(), fiscal.clone());
        assert_eq!(snapshot.status, ProtheusProofStatus::Available);
        assert_eq!(snapshot.contract, Some(contract));
        assert_eq!(snapshot.idempotency, Some(idempotency));
        assert_eq!(snapshot.fiscal_error, Some(fiscal));
        assert!(snapshot.errors.is_empty());
        assert_eq!(snapshot.status.as_str(), "Available");

        let unavailable = ProtheusProofSnapshot::unavailable(vec!["mock unavailable".into()]);
        assert_eq!(unavailable.status, ProtheusProofStatus::Unavailable);
        assert_eq!(unavailable.status.as_str(), "Unavailable");
        assert!(unavailable.contract.is_none());
        assert_eq!(unavailable.errors, vec!["mock unavailable"]);
    }
}
