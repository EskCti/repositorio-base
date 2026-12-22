use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::flags::domain::ports::Page;
use crate::modules::flags::domain::{FeatureFlag, FlagAuditEntry};

use super::evaluate_flag::EvaluationOutcome;

/// Parâmetros de query da listagem de feature flags.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListFlagsParams {
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Parâmetros de query do histórico paginado de auditoria.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListFlagHistoryParams {
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Parâmetros de query da avaliação de uma flag.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct EvaluateFlagParams {
    #[serde(default)]
    pub subject: Option<String>,
}

/// Corpo da criação de uma feature flag.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateFlagInDTO {
    pub key: String,
    pub environment: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub rollout_percentage: Option<i64>,
    #[serde(default)]
    pub target_subjects: Option<Vec<String>>,
}

/// Corpo da atualização parcial de uma feature flag.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateFlagInDTO {
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub rollout_percentage: Option<i64>,
    #[serde(default)]
    pub target_subjects: Option<Vec<String>>,
}

/// Representação pública de uma feature flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FeatureFlagOutDTO {
    pub id: String,
    pub key: String,
    pub environment: String,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub rollout_percentage: u8,
    pub target_subjects: Vec<String>,
    pub status: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: String,
    pub updated_at: String,
}

impl FeatureFlagOutDTO {
    pub fn from_flag(flag: &FeatureFlag) -> Self {
        Self {
            id: flag.id().to_string(),
            key: flag.key().as_str().to_string(),
            environment: flag.environment().as_str().to_string(),
            name: flag.name().as_str().to_string(),
            description: flag
                .description()
                .map(|description| description.as_str().to_string()),
            enabled: flag.enabled(),
            rollout_percentage: flag.rollout_percentage().as_u8(),
            target_subjects: flag.target_subjects().to_vec(),
            status: flag.status().as_str().to_string(),
            created_by: flag.created_by().to_string(),
            updated_by: flag.updated_by().to_string(),
            created_at: flag.created_at().to_rfc3339(),
            updated_at: flag.updated_at().to_rfc3339(),
        }
    }
}

/// Página de feature flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FeatureFlagPageOutDTO {
    pub items: Vec<FeatureFlagOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl FeatureFlagPageOutDTO {
    pub fn from_page(page: Page<FeatureFlag>) -> Self {
        Self {
            items: page
                .items
                .iter()
                .map(FeatureFlagOutDTO::from_flag)
                .collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Entrada da trilha de auditoria de uma flag.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct FlagAuditOutDTO {
    pub id: i64,
    pub action: String,
    pub actor_id: String,
    pub changed_at: String,
    pub snapshot: serde_json::Value,
}

impl FlagAuditOutDTO {
    pub fn from_entry(entry: &FlagAuditEntry) -> Self {
        Self {
            id: entry.id(),
            action: entry.action().as_str().to_string(),
            actor_id: entry.actor_id().to_string(),
            changed_at: entry.changed_at().to_rfc3339(),
            snapshot: entry.snapshot().clone(),
        }
    }
}

/// Página do histórico de auditoria.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct FlagAuditPageOutDTO {
    pub items: Vec<FlagAuditOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl FlagAuditPageOutDTO {
    pub fn from_page(page: Page<FlagAuditEntry>) -> Self {
        Self {
            items: page.items.iter().map(FlagAuditOutDTO::from_entry).collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Resultado público da avaliação de uma flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct EvaluateFlagOutDTO {
    pub key: String,
    pub environment: String,
    pub enabled: bool,
    pub reason: String,
}

impl EvaluateFlagOutDTO {
    pub fn from_outcome(outcome: &EvaluationOutcome) -> Self {
        Self {
            key: outcome.key.as_str().to_string(),
            environment: outcome.environment.as_str().to_string(),
            enabled: outcome.evaluation.enabled,
            reason: outcome.evaluation.reason.as_str().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::flags::application::test_support::{sample_audit_entry, sample_flag};
    use crate::modules::flags::domain::{Evaluation, EvaluationReason, FlagEnvironment, FlagKey};

    #[test]
    fn flag_dto_maps_all_fields() {
        let flag = sample_flag("production", "checkout-v2");
        let dto = FeatureFlagOutDTO::from_flag(&flag);
        assert_eq!(dto.id, flag.id().to_string());
        assert_eq!(dto.key, "checkout-v2");
        assert_eq!(dto.environment, "production");
        assert_eq!(dto.name, "Flag checkout-v2");
        assert_eq!(dto.description.as_deref(), Some("Nova experiência"));
        assert!(dto.enabled);
        assert_eq!(dto.rollout_percentage, 50);
        assert_eq!(dto.target_subjects, vec!["Alice", "Bob"]);
        assert_eq!(dto.status, "active");
        assert_eq!(dto.created_by, flag.created_by().to_string());
        assert_eq!(dto.updated_by, flag.updated_by().to_string());
        assert_eq!(dto.created_at, flag.created_at().to_rfc3339());
        assert_eq!(dto.updated_at, flag.updated_at().to_rfc3339());
    }

    #[test]
    fn pages_map_items_and_metadata() {
        let flag = sample_flag("staging", "dark-mode");
        let page = FeatureFlagPageOutDTO::from_page(Page {
            items: vec![flag.clone()],
            page: 2,
            per_page: 10,
            total: 11,
        });
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].key, "dark-mode");
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.total, 11);

        let entry = sample_audit_entry(&flag);
        let audit_dto = FlagAuditOutDTO::from_entry(&entry);
        assert_eq!(audit_dto.action, "created");
        assert_eq!(audit_dto.actor_id, entry.actor_id().to_string());
        assert_eq!(audit_dto.snapshot["key"], "dark-mode");

        let audit_page = FlagAuditPageOutDTO::from_page(Page {
            items: vec![entry],
            page: 1,
            per_page: 20,
            total: 1,
        });
        assert_eq!(audit_page.items.len(), 1);
        assert_eq!(audit_page.total, 1);
    }

    #[test]
    fn evaluate_dto_maps_outcome() {
        let outcome = EvaluationOutcome {
            key: FlagKey::try_new("checkout-v2").unwrap(),
            environment: FlagEnvironment::Production,
            evaluation: Evaluation {
                enabled: false,
                reason: EvaluationReason::FlagDisabled,
            },
            cache_hit: true,
        };
        let dto = EvaluateFlagOutDTO::from_outcome(&outcome);
        assert_eq!(dto.key, "checkout-v2");
        assert_eq!(dto.environment, "production");
        assert!(!dto.enabled);
        assert_eq!(dto.reason, "FlagDisabled");
    }

    #[test]
    fn params_deserialize_with_defaults() {
        let empty: ListFlagsParams = serde_json::from_str("{}").unwrap();
        assert!(empty.environment.is_none());
        assert!(empty.status.is_none());
        assert!(empty.q.is_none());
        assert!(empty.page.is_none());
        assert!(empty.per_page.is_none());

        let full: ListFlagsParams = serde_json::from_str(
            r#"{"environment":"production","status":"active","q":"batch","page":2,"per_page":5}"#,
        )
        .unwrap();
        assert_eq!(full.environment.as_deref(), Some("production"));
        assert_eq!(full.status.as_deref(), Some("active"));
        assert_eq!(full.q.as_deref(), Some("batch"));
        assert_eq!(full.page, Some(2));
        assert_eq!(full.per_page, Some(5));

        let history: ListFlagHistoryParams =
            serde_json::from_str(r#"{"page":3,"per_page":50}"#).unwrap();
        assert_eq!(history.page, Some(3));
        assert_eq!(history.per_page, Some(50));
        assert!(ListFlagHistoryParams::default().page.is_none());

        let evaluate: EvaluateFlagParams = serde_json::from_str(r#"{"subject":"alice"}"#).unwrap();
        assert_eq!(evaluate.subject.as_deref(), Some("alice"));
        assert!(EvaluateFlagParams::default().subject.is_none());

        let created: CreateFlagInDTO = serde_json::from_str(
            r#"{"key":"checkout-v2","environment":"production","name":"Checkout V2"}"#,
        )
        .unwrap();
        assert!(created.enabled.is_none());
        assert!(created.rollout_percentage.is_none());
        assert!(created.target_subjects.is_none());

        let updated: UpdateFlagInDTO = serde_json::from_str(r#"{"enabled":false}"#).unwrap();
        assert_eq!(updated.enabled, Some(false));
        assert!(updated.key.is_none());
    }
}
