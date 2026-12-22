use std::fmt;
use std::str::FromStr;

use shared_kernel::{DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

/// Identidade de uma feature flag (`feature_flags.id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FlagId(Uuid);

impl FlagId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid feature flag id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for FlagId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for FlagId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for FlagId {}

/// Chave única da flag dentro de um ambiente (`trim` + 1..=64 no padrão `[a-z0-9._-]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FlagKey(String);

impl FlagKey {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("flag key is required"));
        }
        if trimmed.chars().count() > 64 {
            return Err(DomainErrors::single(
                "flag key must be at most 64 characters",
            ));
        }
        if !trimmed
            .chars()
            .all(|character| character.is_ascii_lowercase() || is_key_symbol(character))
        {
            return Err(DomainErrors::single("flag key must match [a-z0-9._-]"));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_key_symbol(character: char) -> bool {
    character.is_ascii_digit() || matches!(character, '.' | '_' | '-')
}

impl ValueObject for FlagKey {}

/// Nome legível da flag (`trim` + 2..=120 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagName(String);

impl FlagName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        let length = trimmed.chars().count();
        if !(2..=120).contains(&length) {
            return Err(DomainErrors::single(
                "flag name must be between 2 and 120 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for FlagName {}

/// Descrição opcional da flag (`trim` + 1..=500 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagDescription(String);

impl FlagDescription {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single(
                "flag description must not be blank when provided",
            ));
        }
        if trimmed.chars().count() > 500 {
            return Err(DomainErrors::single(
                "flag description must be at most 500 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for FlagDescription {}

/// Ambiente de aplicação da flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlagEnvironment {
    Development,
    Staging,
    Production,
}

impl FlagEnvironment {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "development" => Ok(Self::Development),
            "staging" => Ok(Self::Staging),
            "production" => Ok(Self::Production),
            _ => Err(DomainErrors::single("invalid flag environment")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }
}

impl ValueObject for FlagEnvironment {}

/// Percentual de rollout (0..=100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RolloutPercentage(u8);

impl RolloutPercentage {
    pub fn try_new(value: i64) -> DomainResult<Self> {
        if !(0..=100).contains(&value) {
            return Err(DomainErrors::single(
                "rollout percentage must be between 0 and 100",
            ));
        }
        Ok(Self(value as u8))
    }

    pub fn as_u8(&self) -> u8 {
        self.0
    }
}

impl ValueObject for RolloutPercentage {}

/// Subject individual da allowlist (`trim` + 1..=100 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TargetSubject(String);

impl TargetSubject {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("target subject must not be blank"));
        }
        if trimmed.chars().count() > 100 {
            return Err(DomainErrors::single(
                "target subject must be at most 100 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn matches(&self, normalized_subject: &str) -> bool {
        self.0.to_lowercase() == normalized_subject
    }
}

impl ValueObject for TargetSubject {}

/// Conjunto ordenado de subjects alvo, sem duplicatas (comparação case-insensitive).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TargetSubjects(Vec<TargetSubject>);

impl TargetSubjects {
    pub const MAX_ITEMS: usize = 500;

    pub fn try_new(raw: &[String]) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        if raw.len() > Self::MAX_ITEMS {
            errors.extend(DomainErrors::single(format!(
                "target subjects must contain at most {} items",
                Self::MAX_ITEMS
            )));
        }
        let mut subjects = Vec::with_capacity(raw.len());
        let mut seen = std::collections::HashSet::new();
        for item in raw {
            match TargetSubject::try_new(item) {
                Ok(subject) => {
                    let key = subject.as_str().to_lowercase();
                    if seen.insert(key) {
                        subjects.push(subject);
                    } else {
                        errors.extend(DomainErrors::single(format!(
                            "duplicate target subject: {}",
                            subject.as_str()
                        )));
                    }
                }
                Err(found) => errors.extend(found),
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(subjects))
    }

    pub fn as_slice(&self) -> &[TargetSubject] {
        &self.0
    }

    pub fn to_vec(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|subject| subject.as_str().to_string())
            .collect()
    }

    pub fn contains(&self, normalized_subject: &str) -> bool {
        self.0
            .iter()
            .any(|subject| subject.matches(normalized_subject))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl ValueObject for TargetSubjects {}

/// Status do ciclo de vida da flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlagStatus {
    Active,
    Archived,
}

impl FlagStatus {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "archived" => Ok(Self::Archived),
            _ => Err(DomainErrors::single("invalid flag status")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn is_archived(&self) -> bool {
        matches!(self, Self::Archived)
    }
}

impl ValueObject for FlagStatus {}

impl FromStr for FlagEnvironment {
    type Err = DomainErrors;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Self::parse(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_id_parses_and_displays() {
        let id = FlagId::new_v4();
        assert_eq!(FlagId::parse(&id.to_string()).unwrap(), id);
        assert!(FlagId::parse("not-a-uuid").is_err());
        assert_eq!(FlagId::from(*id.as_uuid()), id);
        assert_eq!(id.into_inner(), *id.as_uuid());
    }

    #[test]
    fn flag_key_validates_pattern_and_length() {
        assert_eq!(
            FlagKey::try_new(" checkout-v2 ").unwrap().as_str(),
            "checkout-v2"
        );
        assert_eq!(FlagKey::try_new("a.b_c-1").unwrap().as_str(), "a.b_c-1");
        assert!(FlagKey::try_new("").is_err());
        assert!(FlagKey::try_new("   ").is_err());
        assert!(FlagKey::try_new("Checkout").is_err());
        assert!(FlagKey::try_new("has space").is_err());
        assert!(FlagKey::try_new(&"a".repeat(65)).is_err());
        assert!(FlagKey::try_new(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn flag_name_and_description_validate_lengths() {
        assert_eq!(
            FlagName::try_new(" Checkout ").unwrap().as_str(),
            "Checkout"
        );
        assert!(FlagName::try_new("a").is_err());
        assert!(FlagName::try_new(&"a".repeat(121)).is_err());
        assert!(FlagName::try_new(&"a".repeat(120)).is_ok());

        assert_eq!(FlagDescription::try_new(" desc ").unwrap().as_str(), "desc");
        assert!(FlagDescription::try_new("  ").is_err());
        assert!(FlagDescription::try_new(&"a".repeat(501)).is_err());
        assert!(FlagDescription::try_new(&"a".repeat(500)).is_ok());
    }

    #[test]
    fn environment_and_status_parse_case_insensitively() {
        assert_eq!(
            FlagEnvironment::parse("Production").unwrap(),
            FlagEnvironment::Production
        );
        assert_eq!(
            "staging".parse::<FlagEnvironment>().unwrap(),
            FlagEnvironment::Staging
        );
        assert_eq!(FlagEnvironment::Development.as_str(), "development");
        assert!(FlagEnvironment::parse("qa").is_err());

        assert_eq!(FlagStatus::parse("active").unwrap(), FlagStatus::Active);
        assert_eq!(FlagStatus::parse("ARCHIVED").unwrap(), FlagStatus::Archived);
        assert!(FlagStatus::parse("deleted").is_err());
        assert!(!FlagStatus::Active.is_archived());
        assert!(FlagStatus::Archived.is_archived());
        assert_eq!(FlagStatus::Active.as_str(), "active");
        assert_eq!(FlagStatus::Archived.as_str(), "archived");
    }

    #[test]
    fn rollout_percentage_validates_range() {
        assert_eq!(RolloutPercentage::try_new(0).unwrap().as_u8(), 0);
        assert_eq!(RolloutPercentage::try_new(100).unwrap().as_u8(), 100);
        assert_eq!(RolloutPercentage::try_new(50).unwrap().as_u8(), 50);
        assert!(RolloutPercentage::try_new(-1).is_err());
        assert!(RolloutPercentage::try_new(101).is_err());
    }

    #[test]
    fn target_subject_validates_trim_and_length() {
        let subject = TargetSubject::try_new("  Alice ").unwrap();
        assert_eq!(subject.as_str(), "Alice");
        assert!(subject.matches("alice"));
        assert!(TargetSubject::try_new(" ").is_err());
        assert!(TargetSubject::try_new(&"s".repeat(101)).is_err());
        assert!(TargetSubject::try_new(&"s".repeat(100)).is_ok());
    }

    #[test]
    fn target_subjects_rejects_duplicates_case_insensitively_and_accumulates() {
        let subjects = TargetSubjects::try_new(&[
            " Alice ".to_string(),
            "Bob".to_string(),
            "bob".to_string(),
            " ".to_string(),
        ])
        .unwrap_err();
        assert_eq!(subjects.as_slice().len(), 2);
        assert!(subjects
            .as_slice()
            .iter()
            .any(|error| error.message().contains("duplicate target subject: bob")));
        assert!(subjects
            .as_slice()
            .iter()
            .any(|error| error.message().contains("must not be blank")));

        let valid = TargetSubjects::try_new(&["Alice".into(), "Bob".into()]).unwrap();
        assert_eq!(valid.len(), 2);
        assert!(!valid.is_empty());
        assert_eq!(valid.to_vec(), vec!["Alice".to_string(), "Bob".to_string()]);
        assert!(valid.contains("alice"));
        assert!(!valid.contains("carol"));
    }

    #[test]
    fn target_subjects_limits_item_count() {
        let raw: Vec<String> = (0..=TargetSubjects::MAX_ITEMS)
            .map(|index| format!("subject-{index}"))
            .collect();
        let errors = TargetSubjects::try_new(&raw).unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("at most 500 items")));
        assert!(TargetSubjects::default().is_empty());
    }
}
