use chrono::{DateTime, Utc};
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use super::evaluation::{evaluate_flag, Evaluation};
use super::value_objects::{
    FlagDescription, FlagEnvironment, FlagId, FlagKey, FlagName, FlagStatus, RolloutPercentage,
    TargetSubjects,
};
use super::{FLAG_ARCHIVED, FLAG_ENVIRONMENT_IMMUTABLE, FLAG_KEY_IMMUTABLE};

/// Dados brutos de criação de uma feature flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFlagParams {
    pub key: String,
    pub environment: String,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub rollout_percentage: i64,
    pub target_subjects: Vec<String>,
}

/// Alterações parciais de uma feature flag (`None` mantém o valor atual).
///
/// `description = Some("")` limpa a descrição; `key`/`environment`, quando
/// informados, são aceitos apenas se iguais aos atuais (imutáveis).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateFlagParams {
    pub key: Option<String>,
    pub environment: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub rollout_percentage: Option<i64>,
    pub target_subjects: Option<Vec<String>>,
}

/// Aggregate root de uma feature flag.
#[derive(Debug, Clone)]
pub struct FeatureFlag {
    id: FlagId,
    key: FlagKey,
    environment: FlagEnvironment,
    name: FlagName,
    description: Option<FlagDescription>,
    enabled: bool,
    rollout_percentage: RolloutPercentage,
    target_subjects: TargetSubjects,
    status: FlagStatus,
    created_by: Uuid,
    updated_by: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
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

impl FeatureFlag {
    pub fn create(
        id: FlagId,
        params: CreateFlagParams,
        actor_id: Uuid,
        now: DateTime<Utc>,
    ) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        let key = accumulate(FlagKey::try_new(&params.key), &mut errors);
        let environment = accumulate(FlagEnvironment::parse(&params.environment), &mut errors);
        let name = accumulate(FlagName::try_new(&params.name), &mut errors);
        let description = match params
            .description
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => match FlagDescription::try_new(raw) {
                Ok(value) => Some(value),
                Err(found) => {
                    errors.extend(found);
                    None
                }
            },
            None => None,
        };
        let rollout = accumulate(
            RolloutPercentage::try_new(params.rollout_percentage),
            &mut errors,
        );
        let targets = accumulate(
            TargetSubjects::try_new(&params.target_subjects),
            &mut errors,
        );

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(Self {
            id,
            key: key.expect("validated flag key"),
            environment: environment.expect("validated flag environment"),
            name: name.expect("validated flag name"),
            description,
            enabled: params.enabled,
            rollout_percentage: rollout.expect("validated rollout percentage"),
            target_subjects: targets.expect("validated target subjects"),
            status: FlagStatus::Active,
            created_by: actor_id,
            updated_by: actor_id,
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: FlagId,
        key: FlagKey,
        environment: FlagEnvironment,
        name: FlagName,
        description: Option<FlagDescription>,
        enabled: bool,
        rollout_percentage: RolloutPercentage,
        target_subjects: TargetSubjects,
        status: FlagStatus,
        created_by: Uuid,
        updated_by: Uuid,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            key,
            environment,
            name,
            description,
            enabled,
            rollout_percentage,
            target_subjects,
            status,
            created_by,
            updated_by,
            created_at,
            updated_at,
        }
    }

    pub fn id(&self) -> &FlagId {
        &self.id
    }

    pub fn key(&self) -> &FlagKey {
        &self.key
    }

    pub fn environment(&self) -> FlagEnvironment {
        self.environment
    }

    pub fn name(&self) -> &FlagName {
        &self.name
    }

    pub fn description(&self) -> Option<&FlagDescription> {
        self.description.as_ref()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn rollout_percentage(&self) -> RolloutPercentage {
        self.rollout_percentage
    }

    pub fn target_subjects(&self) -> &TargetSubjects {
        &self.target_subjects
    }

    pub fn status(&self) -> FlagStatus {
        self.status
    }

    pub fn created_by(&self) -> Uuid {
        self.created_by
    }

    pub fn updated_by(&self) -> Uuid {
        self.updated_by
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Atualiza campos mutáveis; rejeita flags arquivadas e campos imutáveis.
    pub fn update(
        &mut self,
        params: UpdateFlagParams,
        actor_id: Uuid,
        now: DateTime<Utc>,
    ) -> DomainResult<()> {
        if self.status.is_archived() {
            return Err(DomainErrors::single(FLAG_ARCHIVED));
        }

        let mut errors = DomainErrors::new();
        if let Some(key) = params.key.as_deref() {
            if key.trim() != self.key.as_str() {
                errors.extend(DomainErrors::single(FLAG_KEY_IMMUTABLE));
            }
        }
        if let Some(environment) = params.environment.as_deref() {
            if !environment
                .trim()
                .eq_ignore_ascii_case(self.environment.as_str())
            {
                errors.extend(DomainErrors::single(FLAG_ENVIRONMENT_IMMUTABLE));
            }
        }

        let name = match params.name {
            Some(raw) => accumulate(FlagName::try_new(&raw), &mut errors),
            None => Some(self.name.clone()),
        };
        let description: Option<Option<FlagDescription>> = match params.description {
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    Some(None)
                } else {
                    match FlagDescription::try_new(trimmed) {
                        Ok(value) => Some(Some(value)),
                        Err(found) => {
                            errors.extend(found);
                            None
                        }
                    }
                }
            }
            None => Some(self.description.clone()),
        };
        let rollout = match params.rollout_percentage {
            Some(value) => accumulate(RolloutPercentage::try_new(value), &mut errors),
            None => Some(self.rollout_percentage),
        };
        let targets = match params.target_subjects {
            Some(raw) => accumulate(TargetSubjects::try_new(&raw), &mut errors),
            None => Some(self.target_subjects.clone()),
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        self.name = name.expect("validated flag name");
        self.description = description.expect("validated flag description");
        self.enabled = params.enabled.unwrap_or(self.enabled);
        self.rollout_percentage = rollout.expect("validated rollout percentage");
        self.target_subjects = targets.expect("validated target subjects");
        self.updated_by = actor_id;
        self.updated_at = now;
        Ok(())
    }

    /// Arquiva a flag; arquivamento repetido é tratado como conflito.
    pub fn archive(&mut self, actor_id: Uuid, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status.is_archived() {
            return Err(DomainErrors::single(FLAG_ARCHIVED));
        }
        self.status = FlagStatus::Archived;
        self.updated_by = actor_id;
        self.updated_at = now;
        Ok(())
    }

    /// Avalia a flag para um subject opcional (delegação para a política pura).
    pub fn evaluate(&self, subject: Option<&str>) -> Evaluation {
        evaluate_flag(
            self.status,
            self.enabled,
            self.rollout_percentage.as_u8(),
            self.environment.as_str(),
            self.key.as_str(),
            &self.target_subjects,
            subject,
        )
    }

    /// Snapshot completo da flag para a trilha de auditoria.
    pub fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id.to_string(),
            "key": self.key.as_str(),
            "environment": self.environment.as_str(),
            "name": self.name.as_str(),
            "description": self.description.as_ref().map(FlagDescription::as_str),
            "enabled": self.enabled,
            "rollout_percentage": self.rollout_percentage.as_u8(),
            "target_subjects": self.target_subjects.to_vec(),
            "status": self.status.as_str(),
            "created_by": self.created_by.to_string(),
            "updated_by": self.updated_by.to_string(),
            "created_at": self.created_at.to_rfc3339(),
            "updated_at": self.updated_at.to_rfc3339(),
        })
    }
}

/// Ação registrada na auditoria de feature flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagAction {
    Created,
    Updated,
    Archived,
}

impl FlagAction {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "created" => Ok(Self::Created),
            "updated" => Ok(Self::Updated),
            "archived" => Ok(Self::Archived),
            _ => Err(DomainErrors::single("invalid flag audit action")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Archived => "archived",
        }
    }
}

/// Entrada imutável da trilha de auditoria de uma flag.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagAuditEntry {
    id: i64,
    flag_id: FlagId,
    action: FlagAction,
    actor_id: Uuid,
    changed_at: DateTime<Utc>,
    snapshot: serde_json::Value,
}

impl FlagAuditEntry {
    pub fn new(
        flag_id: FlagId,
        action: FlagAction,
        actor_id: Uuid,
        changed_at: DateTime<Utc>,
        snapshot: serde_json::Value,
    ) -> Self {
        Self {
            id: 0,
            flag_id,
            action,
            actor_id,
            changed_at,
            snapshot,
        }
    }

    pub fn restore(
        id: i64,
        flag_id: FlagId,
        action: FlagAction,
        actor_id: Uuid,
        changed_at: DateTime<Utc>,
        snapshot: serde_json::Value,
    ) -> Self {
        Self {
            id,
            flag_id,
            action,
            actor_id,
            changed_at,
            snapshot,
        }
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn flag_id(&self) -> &FlagId {
        &self.flag_id
    }

    pub fn action(&self) -> FlagAction {
        self.action
    }

    pub fn actor_id(&self) -> Uuid {
        self.actor_id
    }

    pub fn changed_at(&self) -> DateTime<Utc> {
        self.changed_at
    }

    pub fn snapshot(&self) -> &serde_json::Value {
        &self.snapshot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::flags::domain::evaluation::EvaluationReason;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 20, 10, 0, 0).unwrap()
    }

    fn params() -> CreateFlagParams {
        CreateFlagParams {
            key: "checkout-v2".into(),
            environment: "production".into(),
            name: "Checkout V2".into(),
            description: Some("Nova experiência de checkout".into()),
            enabled: true,
            rollout_percentage: 50,
            target_subjects: vec!["Alice".into(), "Bob".into()],
        }
    }

    fn sample_flag() -> FeatureFlag {
        FeatureFlag::create(FlagId::new_v4(), params(), Uuid::new_v4(), now()).unwrap()
    }

    #[test]
    fn create_sets_active_status_and_audit_fields() {
        let actor = Uuid::new_v4();
        let flag = FeatureFlag::create(FlagId::new_v4(), params(), actor, now()).unwrap();
        assert_eq!(flag.key().as_str(), "checkout-v2");
        assert_eq!(flag.environment(), FlagEnvironment::Production);
        assert_eq!(flag.name().as_str(), "Checkout V2");
        assert_eq!(
            flag.description().map(FlagDescription::as_str),
            Some("Nova experiência de checkout")
        );
        assert!(flag.enabled());
        assert_eq!(flag.rollout_percentage().as_u8(), 50);
        assert_eq!(flag.target_subjects().to_vec(), vec!["Alice", "Bob"]);
        assert_eq!(flag.status(), FlagStatus::Active);
        assert_eq!(flag.created_by(), actor);
        assert_eq!(flag.updated_by(), actor);
        assert_eq!(flag.created_at(), now());
        assert_eq!(flag.updated_at(), now());
    }

    #[test]
    fn create_accumulates_all_validation_errors() {
        let invalid = CreateFlagParams {
            key: "Invalid Key!".into(),
            environment: "production".into(),
            name: "".into(),
            description: None,
            enabled: true,
            rollout_percentage: 150,
            target_subjects: vec!["ok".into(), "OK".into(), " ".into()],
        };
        let errors =
            FeatureFlag::create(FlagId::new_v4(), invalid, Uuid::new_v4(), now()).unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert!(messages.iter().any(|msg| msg.contains("flag key")));
        assert!(messages.iter().any(|msg| msg.contains("flag name")));
        assert!(messages.iter().any(|msg| msg.contains("rollout")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("duplicate target subject")));
        assert!(messages.iter().any(|msg| msg.contains("must not be blank")));
        assert_eq!(messages.len(), 5);
    }

    #[test]
    fn create_normalizes_blank_description_to_none() {
        let mut input = params();
        input.description = Some("   ".into());
        let flag = FeatureFlag::create(FlagId::new_v4(), input, Uuid::new_v4(), now()).unwrap();
        assert!(flag.description().is_none());
    }

    #[test]
    fn update_applies_partial_fields_preserving_omitted() {
        let mut flag = sample_flag();
        let actor = Uuid::new_v4();
        let later = Utc.with_ymd_and_hms(2026, 12, 20, 11, 0, 0).unwrap();
        flag.update(
            UpdateFlagParams {
                name: Some("Checkout V3".into()),
                rollout_percentage: Some(80),
                ..Default::default()
            },
            actor,
            later,
        )
        .unwrap();
        assert_eq!(flag.name().as_str(), "Checkout V3");
        assert_eq!(flag.rollout_percentage().as_u8(), 80);
        assert!(flag.enabled());
        assert_eq!(flag.target_subjects().to_vec(), vec!["Alice", "Bob"]);
        assert_eq!(
            flag.description().map(FlagDescription::as_str),
            Some("Nova experiência de checkout")
        );
        assert_eq!(flag.updated_by(), actor);
        assert_eq!(flag.updated_at(), later);
        assert_eq!(flag.created_at(), now());
    }

    #[test]
    fn update_can_clear_description_and_accept_equal_immutable_fields() {
        let mut flag = sample_flag();
        let actor = Uuid::new_v4();
        flag.update(
            UpdateFlagParams {
                key: Some("checkout-v2".into()),
                environment: Some(" PRODUCTION ".into()),
                description: Some("  ".into()),
                enabled: Some(false),
                target_subjects: Some(vec![]),
                ..Default::default()
            },
            actor,
            now(),
        )
        .unwrap();
        assert!(flag.description().is_none());
        assert!(!flag.enabled());
        assert!(flag.target_subjects().is_empty());
    }

    #[test]
    fn update_rejects_immutable_key_and_environment_accumulating_errors() {
        let mut flag = sample_flag();
        let errors = flag
            .update(
                UpdateFlagParams {
                    key: Some("other-key".into()),
                    environment: Some("staging".into()),
                    name: Some("x".into()),
                    rollout_percentage: Some(101),
                    ..Default::default()
                },
                Uuid::new_v4(),
                now(),
            )
            .unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert!(messages.contains(&FLAG_KEY_IMMUTABLE));
        assert!(messages.contains(&FLAG_ENVIRONMENT_IMMUTABLE));
        assert!(messages.iter().any(|msg| msg.contains("flag name")));
        assert!(messages.iter().any(|msg| msg.contains("rollout")));
        assert_eq!(flag.key().as_str(), "checkout-v2");
        assert_eq!(flag.name().as_str(), "Checkout V2");
    }

    #[test]
    fn archive_transitions_once_and_blocks_updates() {
        let mut flag = sample_flag();
        let actor = Uuid::new_v4();
        let later = Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).unwrap();
        flag.archive(actor, later).unwrap();
        assert_eq!(flag.status(), FlagStatus::Archived);
        assert_eq!(flag.updated_by(), actor);
        assert_eq!(flag.updated_at(), later);

        let again = flag.archive(actor, later).unwrap_err();
        assert_eq!(again.as_slice()[0].message(), FLAG_ARCHIVED);
        let update = flag
            .update(
                UpdateFlagParams {
                    name: Some("Novo".into()),
                    ..Default::default()
                },
                actor,
                later,
            )
            .unwrap_err();
        assert_eq!(update.as_slice()[0].message(), FLAG_ARCHIVED);
    }

    #[test]
    fn evaluate_delegates_to_policy() {
        let flag = sample_flag();
        assert_eq!(
            flag.evaluate(Some("alice")),
            Evaluation {
                enabled: true,
                reason: EvaluationReason::TargetMatch
            }
        );
        assert_eq!(
            flag.evaluate(None),
            Evaluation {
                enabled: false,
                reason: EvaluationReason::SubjectRequired
            }
        );
    }

    #[test]
    fn snapshot_contains_full_state() {
        let flag = sample_flag();
        let snapshot = flag.snapshot();
        assert_eq!(snapshot["key"], "checkout-v2");
        assert_eq!(snapshot["environment"], "production");
        assert_eq!(snapshot["status"], "active");
        assert_eq!(snapshot["rollout_percentage"], 50);
        assert_eq!(
            snapshot["target_subjects"],
            serde_json::json!(["Alice", "Bob"])
        );
        assert_eq!(snapshot["created_by"], flag.created_by().to_string());
    }

    #[test]
    fn audit_action_and_entry_roundtrip() {
        for action in [
            FlagAction::Created,
            FlagAction::Updated,
            FlagAction::Archived,
        ] {
            assert_eq!(FlagAction::parse(action.as_str()).unwrap(), action);
        }
        assert!(FlagAction::parse("deleted").is_err());

        let flag = sample_flag();
        let actor = Uuid::new_v4();
        let entry = FlagAuditEntry::new(
            *flag.id(),
            FlagAction::Created,
            actor,
            now(),
            flag.snapshot(),
        );
        assert_eq!(entry.id(), 0);
        assert_eq!(*entry.flag_id(), *flag.id());
        assert_eq!(entry.action(), FlagAction::Created);

        let restored = FlagAuditEntry::restore(
            7,
            *flag.id(),
            FlagAction::Updated,
            actor,
            now(),
            flag.snapshot(),
        );
        assert_eq!(restored.id(), 7);
        assert_eq!(restored.actor_id(), actor);
        assert_eq!(restored.changed_at(), now());
        assert_eq!(restored.snapshot(), &flag.snapshot());
        assert_eq!(restored.flag_id(), entry.flag_id());
    }
}
