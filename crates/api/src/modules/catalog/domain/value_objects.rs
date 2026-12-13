use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Project VOs
// ---------------------------------------------------------------------------

/// Identidade de `Project` — wrapper tipado sobre `Uuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectId(Uuid);

impl ProjectId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid project id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for ProjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ProjectId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for ProjectId {}

/// Nome do projeto: `trim` + 2..=120 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

impl ProjectName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("project name must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "project name must have at least 2 characters",
            ));
        }
        if length > 120 {
            errors.add(DomainError::validation(
                "project name must have at most 120 characters",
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

impl ValueObject for ProjectName {}

/// Descrição do projeto (opcional): `trim` + máx. 2000 caracteres.
///
/// Um valor vazio representa "sem descrição" e é aceito.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectDescription(String);

impl ProjectDescription {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();

        if length > 2000 {
            return Err(DomainErrors::single(
                "project description must have at most 2000 characters",
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl ValueObject for ProjectDescription {}

/// Dono do projeto: referência não vazia a um usuário do Identity (RN-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(Uuid);

impl OwnerId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        if raw.trim().is_empty() {
            return Err(DomainErrors::single("owner id must not be blank"));
        }
        Uuid::parse_str(raw.trim())
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid owner id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for OwnerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for OwnerId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for OwnerId {}

/// Período do projeto: `start <= end` (RN-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    start: NaiveDate,
    end: NaiveDate,
}

impl Period {
    pub fn try_new(start: NaiveDate, end: NaiveDate) -> DomainResult<Self> {
        if start > end {
            return Err(DomainErrors::single(
                "period start must be on or before end",
            ));
        }
        Ok(Self { start, end })
    }

    pub fn start(&self) -> NaiveDate {
        self.start
    }

    pub fn end(&self) -> NaiveDate {
        self.end
    }
}

impl ValueObject for Period {}

/// Status do ciclo de vida do projeto (RN-001/DEC-011).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectStatus {
    Planned,
    InProgress,
    Completed,
    Cancelled,
    Archived,
}

impl ProjectStatus {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .collect();
        match normalized.as_str() {
            "planned" => Ok(Self::Planned),
            "inprogress" => Ok(Self::InProgress),
            "completed" => Ok(Self::Completed),
            "cancelled" => Ok(Self::Cancelled),
            "archived" => Ok(Self::Archived),
            _ => Err(DomainErrors::single("invalid project status")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::InProgress => "InProgress",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
            Self::Archived => "Archived",
        }
    }

    /// RN-001: só pode arquivar quando `Completed` ou `Cancelled`.
    pub fn can_archive(&self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }

    /// `Archived` é terminal (DEC-011).
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Archived)
    }
}

impl ValueObject for ProjectStatus {}

impl Serialize for ProjectStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ProjectStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

// ---------------------------------------------------------------------------
// Team + Member VOs
// ---------------------------------------------------------------------------

/// Identidade de `Team` — wrapper tipado sobre `Uuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamId(Uuid);

impl TeamId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid team id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for TeamId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TeamId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for TeamId {}

/// Nome da equipe: `trim` + 2..=100 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamName(String);

impl TeamName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("team name must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "team name must have at least 2 characters",
            ));
        }
        if length > 100 {
            errors.add(DomainError::validation(
                "team name must have at most 100 characters",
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

impl ValueObject for TeamName {}

/// Identidade de `Member` (entidade interna de `Team`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemberId(Uuid);

impl MemberId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid member id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for MemberId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for MemberId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for MemberId {}

/// Nome do membro: `trim` + 2..=100 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberName(String);

impl MemberName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("member name must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "member name must have at least 2 characters",
            ));
        }
        if length > 100 {
            errors.add(DomainError::validation(
                "member name must have at most 100 characters",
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

impl ValueObject for MemberName {}

/// E-mail do membro normalizado (`trim` + lowercase), usado como chave de
/// unicidade dentro da equipe (RN-004/DEC-012).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MemberEmail(String);

impl MemberEmail {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let normalized = raw.trim().to_lowercase();
        let mut errors = DomainErrors::new();

        if normalized.is_empty() {
            errors.add(DomainError::validation("member email must not be blank"));
        } else if !is_valid_email(&normalized) {
            errors.add(DomainError::validation("invalid member email format"));
        }

        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for MemberEmail {}

fn is_valid_email(value: &str) -> bool {
    let mut parts = value.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();
    if parts.next().is_some() {
        return false;
    }
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !value.chars().any(char::is_whitespace)
}

/// Papel do membro dentro da equipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MemberRole {
    Leader,
    Developer,
    Qa,
    ProductOwner,
    Designer,
    #[default]
    Other,
}

impl MemberRole {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .collect();
        match normalized.as_str() {
            "leader" => Ok(Self::Leader),
            "developer" => Ok(Self::Developer),
            "qa" => Ok(Self::Qa),
            "productowner" => Ok(Self::ProductOwner),
            "designer" => Ok(Self::Designer),
            "other" => Ok(Self::Other),
            _ => Err(DomainErrors::single("invalid member role")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Leader => "Leader",
            Self::Developer => "Developer",
            Self::Qa => "QA",
            Self::ProductOwner => "ProductOwner",
            Self::Designer => "Designer",
            Self::Other => "Other",
        }
    }
}

impl ValueObject for MemberRole {}

impl Serialize for MemberRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MemberRole {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

// ---------------------------------------------------------------------------
// Technology VOs
// ---------------------------------------------------------------------------

/// Identidade de `Technology` — wrapper tipado sobre `Uuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TechId(Uuid);

impl TechId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid technology id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for TechId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TechId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for TechId {}

/// Tag de tecnologia normalizada: `trim` + lowercase + colapso de espaços,
/// 1..=40 caracteres (RN-005/DEC-016).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TechTag(String);

impl TechTag {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let normalized = raw
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let length = normalized.chars().count();
        let mut errors = DomainErrors::new();

        if normalized.is_empty() {
            errors.add(DomainError::validation("tech tag must not be blank"));
        }
        if length > 40 {
            errors.add(DomainError::validation(
                "tech tag must have at most 40 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TechTag {}

/// Categoria da tecnologia (opcional quando ausente no aggregate).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TechCategory {
    Language,
    Framework,
    Database,
    Cloud,
    Tool,
    #[default]
    Other,
}

impl TechCategory {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .collect();
        match normalized.as_str() {
            "language" => Ok(Self::Language),
            "framework" => Ok(Self::Framework),
            "database" => Ok(Self::Database),
            "cloud" => Ok(Self::Cloud),
            "tool" => Ok(Self::Tool),
            "other" => Ok(Self::Other),
            _ => Err(DomainErrors::single("invalid tech category")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Language => "Language",
            Self::Framework => "Framework",
            Self::Database => "Database",
            Self::Cloud => "Cloud",
            Self::Tool => "Tool",
            Self::Other => "Other",
        }
    }
}

impl ValueObject for TechCategory {}

impl Serialize for TechCategory {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TechCategory {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

fn join_errors(errors: &DomainErrors) -> String {
    errors
        .as_slice()
        .iter()
        .map(DomainError::message)
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(raw: &str) -> NaiveDate {
        NaiveDate::parse_from_str(raw, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn project_id_supports_creation_parsing_and_display() {
        let id = ProjectId::new_v4();
        assert_eq!(id, ProjectId::from(*id.as_uuid()));
        assert_eq!(id.into_inner(), *id.as_uuid());
        assert_eq!(ProjectId::parse(&id.to_string()).unwrap(), id);
        assert!(ProjectId::parse("not-a-uuid").is_err());
    }

    #[test]
    fn project_name_trims_and_accepts_valid_range() {
        let name = ProjectName::try_new("  Atlas  ").unwrap();
        assert_eq!(name.as_str(), "Atlas");
    }

    #[test]
    fn project_name_accumulates_blank_and_short_errors() {
        let errors = ProjectName::try_new("   ").unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[test]
    fn project_name_rejects_too_long() {
        let errors = ProjectName::try_new(&"a".repeat(121)).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
        assert!(errors.as_slice()[0].message().contains("at most 120"));
    }

    #[test]
    fn project_description_allows_empty_and_trims() {
        assert!(ProjectDescription::try_new("   ").unwrap().is_empty());
        let description = ProjectDescription::try_new("  desc  ").unwrap();
        assert_eq!(description.as_str(), "desc");
        assert_eq!(ProjectDescription::default().as_str(), "");
    }

    #[test]
    fn project_description_rejects_too_long() {
        let errors = ProjectDescription::try_new(&"a".repeat(2001)).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
    }

    #[test]
    fn owner_id_rejects_blank_and_invalid() {
        assert!(OwnerId::parse("   ").is_err());
        assert!(OwnerId::parse("not-a-uuid").is_err());
        let id = OwnerId::new_v4();
        assert_eq!(OwnerId::parse(&id.to_string()).unwrap(), id);
    }

    #[test]
    fn period_accepts_start_before_or_equal_end() {
        let period = Period::try_new(date("2026-01-01"), date("2026-02-01")).unwrap();
        assert_eq!(period.start(), date("2026-01-01"));
        assert_eq!(period.end(), date("2026-02-01"));

        let same = Period::try_new(date("2026-01-01"), date("2026-01-01")).unwrap();
        assert_eq!(same.start(), same.end());
    }

    #[test]
    fn period_rejects_start_after_end() {
        let errors = Period::try_new(date("2026-02-01"), date("2026-01-01")).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
        assert!(errors.as_slice()[0].message().contains("before"));
    }

    #[test]
    fn project_status_parse_and_format_are_lenient() {
        assert_eq!(
            ProjectStatus::parse(" planned ").unwrap(),
            ProjectStatus::Planned
        );
        assert_eq!(
            ProjectStatus::parse("in progress").unwrap(),
            ProjectStatus::InProgress
        );
        assert_eq!(
            ProjectStatus::parse("in_progress").unwrap(),
            ProjectStatus::InProgress
        );
        assert_eq!(
            ProjectStatus::parse("Completed").unwrap(),
            ProjectStatus::Completed
        );
        assert_eq!(
            ProjectStatus::parse("CANCELLED").unwrap(),
            ProjectStatus::Cancelled
        );
        assert_eq!(
            ProjectStatus::parse("archived").unwrap(),
            ProjectStatus::Archived
        );
        assert!(ProjectStatus::parse("unknown").is_err());
        assert_eq!(ProjectStatus::InProgress.as_str(), "InProgress");
        assert_eq!(ProjectStatus::Cancelled.as_str(), "Cancelled");
    }

    #[test]
    fn project_status_archive_and_terminal_rules() {
        assert!(ProjectStatus::Completed.can_archive());
        assert!(ProjectStatus::Cancelled.can_archive());
        assert!(!ProjectStatus::Planned.can_archive());
        assert!(!ProjectStatus::InProgress.can_archive());
        assert!(!ProjectStatus::Archived.can_archive());

        assert!(ProjectStatus::Archived.is_terminal());
        assert!(!ProjectStatus::Completed.is_terminal());
    }

    #[test]
    fn team_and_member_vos_validate_ranges() {
        assert_eq!(TeamName::try_new("  Core  ").unwrap().as_str(), "Core");
        assert_eq!(TeamName::try_new("   ").unwrap_err().as_slice().len(), 2);
        assert!(TeamName::try_new(&"a".repeat(101)).is_err());

        assert_eq!(MemberName::try_new("  Ana  ").unwrap().as_str(), "Ana");
        assert_eq!(MemberName::try_new("   ").unwrap_err().as_slice().len(), 2);
        assert!(MemberName::try_new(&"a".repeat(101)).is_err());
    }

    #[test]
    fn team_and_member_ids_parse() {
        let team = TeamId::new_v4();
        assert_eq!(TeamId::parse(&team.to_string()).unwrap(), team);
        assert!(TeamId::parse("x").is_err());

        let member = MemberId::new_v4();
        assert_eq!(MemberId::parse(&member.to_string()).unwrap(), member);
        assert!(MemberId::parse("x").is_err());
    }

    #[test]
    fn member_email_normalizes_and_rejects_invalid() {
        let email = MemberEmail::try_new("  Ana.Silva@Example.COM ").unwrap();
        assert_eq!(email.as_str(), "ana.silva@example.com");
        assert!(MemberEmail::try_new("   ").is_err());
        assert!(MemberEmail::try_new("no-at-sign").is_err());
        assert!(MemberEmail::try_new("a@b").is_err());
        assert!(MemberEmail::try_new("a b@c.com").is_err());
    }

    #[test]
    fn member_role_parsing_and_default() {
        assert_eq!(MemberRole::parse(" Leader ").unwrap(), MemberRole::Leader);
        assert_eq!(
            MemberRole::parse("developer").unwrap(),
            MemberRole::Developer
        );
        assert_eq!(MemberRole::parse("QA").unwrap(), MemberRole::Qa);
        assert_eq!(
            MemberRole::parse("product owner").unwrap(),
            MemberRole::ProductOwner
        );
        assert_eq!(MemberRole::parse("designer").unwrap(), MemberRole::Designer);
        assert_eq!(MemberRole::parse("other").unwrap(), MemberRole::Other);
        assert!(MemberRole::parse("manager").is_err());
        assert_eq!(MemberRole::default(), MemberRole::Other);
        assert_eq!(MemberRole::Qa.as_str(), "QA");
        assert_eq!(MemberRole::ProductOwner.as_str(), "ProductOwner");
    }

    #[test]
    fn tech_tag_normalizes_case_and_collapses_spaces() {
        assert_eq!(TechTag::try_new("  Rust  ").unwrap().as_str(), "rust");
        assert_eq!(TechTag::try_new("RUST").unwrap().as_str(), "rust");
        assert_eq!(
            TechTag::try_new("  Spring   Boot ").unwrap().as_str(),
            "spring boot"
        );
    }

    #[test]
    fn tech_tag_rejects_blank_and_too_long() {
        assert_eq!(TechTag::try_new("   ").unwrap_err().as_slice().len(), 1);
        let errors = TechTag::try_new(&"a".repeat(41)).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
        assert!(errors.as_slice()[0].message().contains("at most 40"));
    }

    #[test]
    fn tech_id_parses_and_tech_category_parses() {
        let tech = TechId::new_v4();
        assert_eq!(TechId::parse(&tech.to_string()).unwrap(), tech);
        assert!(TechId::parse("x").is_err());

        assert_eq!(
            TechCategory::parse("  Language ").unwrap(),
            TechCategory::Language
        );
        assert_eq!(TechCategory::parse("cloud").unwrap(), TechCategory::Cloud);
        assert_eq!(
            TechCategory::parse("framework").unwrap(),
            TechCategory::Framework
        );
        assert_eq!(
            TechCategory::parse("database").unwrap(),
            TechCategory::Database
        );
        assert_eq!(TechCategory::parse("tool").unwrap(), TechCategory::Tool);
        assert_eq!(TechCategory::parse("other").unwrap(), TechCategory::Other);
        assert!(TechCategory::parse("scripting").is_err());
        assert_eq!(TechCategory::default(), TechCategory::Other);
        assert_eq!(TechCategory::Cloud.as_str(), "Cloud");
    }

    #[test]
    fn project_status_serde_round_trip_uses_as_str_and_parse() {
        assert_eq!(
            serde_json::to_string(&ProjectStatus::InProgress).unwrap(),
            "\"InProgress\""
        );
        assert_eq!(
            serde_json::from_str::<ProjectStatus>("\"in progress\"").unwrap(),
            ProjectStatus::InProgress
        );
        assert_eq!(
            serde_json::from_str::<ProjectStatus>("\"Archived\"").unwrap(),
            ProjectStatus::Archived
        );
        assert!(serde_json::from_str::<ProjectStatus>("\"unknown\"").is_err());
    }

    #[test]
    fn member_role_serde_round_trip_uses_as_str_and_parse() {
        assert_eq!(serde_json::to_string(&MemberRole::Qa).unwrap(), "\"QA\"");
        assert_eq!(
            serde_json::from_str::<MemberRole>("\"QA\"").unwrap(),
            MemberRole::Qa
        );
        assert_eq!(
            serde_json::from_str::<MemberRole>("\"product owner\"").unwrap(),
            MemberRole::ProductOwner
        );
        assert!(serde_json::from_str::<MemberRole>("\"manager\"").is_err());
    }

    #[test]
    fn tech_category_serde_round_trip() {
        assert_eq!(
            serde_json::to_string(&TechCategory::Language).unwrap(),
            "\"Language\""
        );
        assert_eq!(
            serde_json::from_str::<TechCategory>("\"cloud\"").unwrap(),
            TechCategory::Cloud
        );
        assert!(serde_json::from_str::<TechCategory>("\"invalid\"").is_err());
    }

    #[test]
    fn value_objects_accept_inclusive_boundaries() {
        assert!(ProjectName::try_new(&"a".repeat(2)).is_ok());
        assert!(ProjectName::try_new(&"a".repeat(120)).is_ok());
        assert!(TeamName::try_new(&"a".repeat(2)).is_ok());
        assert!(TeamName::try_new(&"a".repeat(100)).is_ok());
        assert!(MemberName::try_new(&"a".repeat(2)).is_ok());
        assert!(MemberName::try_new(&"a".repeat(100)).is_ok());
        assert!(TechTag::try_new("x").is_ok());
        assert!(TechTag::try_new(&"a".repeat(40)).is_ok());
        assert!(ProjectDescription::try_new(&"a".repeat(2000)).is_ok());
    }
}
