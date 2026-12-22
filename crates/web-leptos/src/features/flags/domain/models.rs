//! Modelos espelho do contrato HTTP de Feature Flags no cliente.
//!
//! O backend permanece a fonte de verdade; aqui há apenas normalização de
//! ambiente/status/razão para a UI.

use serde::{Deserialize, Serialize};

/// Ambiente de uma flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlagEnvironment {
    #[default]
    Development,
    Staging,
    Production,
}

impl FlagEnvironment {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "staging" => Self::Staging,
            "production" => Self::Production,
            _ => Self::Development,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Development => "Desenvolvimento",
            Self::Staging => "Staging",
            Self::Production => "Produção",
        }
    }

    pub fn all() -> [FlagEnvironment; 3] {
        [Self::Development, Self::Staging, Self::Production]
    }
}

/// Status do ciclo de vida de uma flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlagStatus {
    #[default]
    Active,
    Archived,
}

impl FlagStatus {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "archived" => Self::Archived,
            _ => Self::Active,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Active => "Ativa",
            Self::Archived => "Arquivada",
        }
    }

    pub fn all() -> [FlagStatus; 2] {
        [Self::Active, Self::Archived]
    }
}

/// Feature flag (`FeatureFlagOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub id: String,
    pub key: String,
    pub environment: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub enabled: bool,
    pub rollout_percentage: u8,
    #[serde(default)]
    pub target_subjects: Vec<String>,
    pub status: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: String,
    pub updated_at: String,
}

impl FeatureFlag {
    pub fn environment_enum(&self) -> FlagEnvironment {
        FlagEnvironment::parse(&self.environment)
    }

    pub fn status_enum(&self) -> FlagStatus {
        FlagStatus::parse(&self.status)
    }

    pub fn is_archived(&self) -> bool {
        self.status_enum() == FlagStatus::Archived
    }

    pub fn targets_text(&self) -> String {
        self.target_subjects.join(", ")
    }
}

/// Página de flags (`FeatureFlagPageOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureFlagPage {
    pub items: Vec<FeatureFlag>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl FeatureFlagPage {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

/// Entrada de auditoria (`FlagAuditOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlagAuditEntry {
    pub id: i64,
    pub action: String,
    pub actor_id: String,
    pub changed_at: String,
    #[serde(default)]
    pub snapshot: serde_json::Value,
}

impl FlagAuditEntry {
    pub fn action_label(&self) -> &'static str {
        match self.action.trim().to_ascii_lowercase().as_str() {
            "created" => "Criada",
            "updated" => "Atualizada",
            "archived" => "Arquivada",
            _ => "Desconhecida",
        }
    }
}

/// Página do histórico de auditoria (`FlagAuditPageOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlagAuditPage {
    pub items: Vec<FlagAuditEntry>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl FlagAuditPage {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

/// Resultado da avaliação (`EvaluateFlagOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagEvaluation {
    pub key: String,
    pub environment: String,
    pub enabled: bool,
    pub reason: String,
}

impl FlagEvaluation {
    pub fn reason_label(&self) -> &'static str {
        match self.reason.trim() {
            "FlagNotFound" => "Flag não encontrada",
            "FlagArchived" => "Flag arquivada",
            "FlagDisabled" => "Flag desabilitada",
            "TargetMatch" => "Alvo na allowlist",
            "RolloutIncluded" => "Incluído no rollout",
            "RolloutExcluded" => "Excluído do rollout",
            "SubjectRequired" => "Subject obrigatório",
            _ => "Motivo desconhecido",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_and_status_parse_and_label() {
        assert_eq!(
            FlagEnvironment::parse(" PRODUCTION "),
            FlagEnvironment::Production
        );
        assert_eq!(FlagEnvironment::parse("staging"), FlagEnvironment::Staging);
        assert_eq!(FlagEnvironment::parse("dev"), FlagEnvironment::Development);
        assert_eq!(FlagEnvironment::Development.as_str(), "development");
        assert_eq!(FlagEnvironment::Staging.as_str(), "staging");
        assert_eq!(FlagEnvironment::Production.as_str(), "production");
        assert_eq!(FlagEnvironment::Production.label(), "Produção");
        assert_eq!(FlagEnvironment::all().len(), 3);

        assert_eq!(FlagStatus::parse("ARCHIVED"), FlagStatus::Archived);
        assert_eq!(FlagStatus::parse("active"), FlagStatus::Active);
        assert_eq!(FlagStatus::parse("other"), FlagStatus::Active);
        assert_eq!(FlagStatus::Active.as_str(), "active");
        assert_eq!(FlagStatus::Archived.as_str(), "archived");
        assert_eq!(FlagStatus::Active.label(), "Ativa");
        assert_eq!(FlagStatus::Archived.label(), "Arquivada");
        assert_eq!(FlagStatus::all().len(), 2);
    }

    #[test]
    fn flag_helpers_and_deserialization() {
        let flag: FeatureFlag = serde_json::from_str(
            r#"{"id":"f1","key":"checkout-v2","environment":"production","name":"Checkout V2","description":"Nova","enabled":true,"rollout_percentage":50,"target_subjects":["Alice","Bob"],"status":"active","created_by":"u1","updated_by":"u1","created_at":"2026-12-20T10:00:00Z","updated_at":"2026-12-20T10:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(flag.environment_enum(), FlagEnvironment::Production);
        assert_eq!(flag.status_enum(), FlagStatus::Active);
        assert!(!flag.is_archived());
        assert_eq!(flag.targets_text(), "Alice, Bob");

        let archived = FeatureFlag {
            status: "archived".into(),
            target_subjects: vec![],
            ..flag
        };
        assert!(archived.is_archived());
        assert_eq!(archived.targets_text(), "");
    }

    #[test]
    fn pages_total_pages_and_audit_labels() {
        let page = FeatureFlagPage {
            items: vec![],
            page: 1,
            per_page: 20,
            total: 41,
        };
        assert_eq!(page.total_pages(), 3);
        assert_eq!(
            FeatureFlagPage {
                per_page: 0,
                total: 10,
                ..Default::default()
            }
            .total_pages(),
            1
        );
        assert_eq!(FeatureFlagPage::default().total_pages(), 1);
        assert_eq!(
            FlagAuditPage {
                per_page: 2,
                total: 5,
                ..Default::default()
            }
            .total_pages(),
            3
        );
        assert_eq!(FlagAuditPage::default().total_pages(), 1);

        for (action, label) in [
            ("created", "Criada"),
            ("updated", "Atualizada"),
            ("archived", "Arquivada"),
            ("other", "Desconhecida"),
        ] {
            let entry = FlagAuditEntry {
                action: action.into(),
                ..Default::default()
            };
            assert_eq!(entry.action_label(), label);
        }
    }

    #[test]
    fn evaluation_reason_labels_and_deserialization() {
        let evaluation: FlagEvaluation = serde_json::from_str(
            r#"{"key":"checkout-v2","environment":"production","enabled":false,"reason":"SubjectRequired"}"#,
        )
        .unwrap();
        assert!(!evaluation.enabled);
        for (reason, label) in [
            ("FlagNotFound", "Flag não encontrada"),
            ("FlagArchived", "Flag arquivada"),
            ("FlagDisabled", "Flag desabilitada"),
            ("TargetMatch", "Alvo na allowlist"),
            ("RolloutIncluded", "Incluído no rollout"),
            ("RolloutExcluded", "Excluído do rollout"),
            ("SubjectRequired", "Subject obrigatório"),
            ("Other", "Motivo desconhecido"),
        ] {
            let evaluation = FlagEvaluation {
                reason: reason.into(),
                ..Default::default()
            };
            assert_eq!(evaluation.reason_label(), label);
        }
    }
}
