use serde::{Deserialize, Deserializer, Serialize, Serializer};
use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

use crate::modules::catalog::domain::ProjectId;

/// Identidade de `ShowcaseEntry` — wrapper tipado sobre `Uuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShowcaseEntryId(Uuid);

impl ShowcaseEntryId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid showcase entry id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for ShowcaseEntryId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for ShowcaseEntryId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for ShowcaseEntryId {}

/// Número da ideia no intervalo 1..=24 (20 ideias + 4 passos da trilha Protheus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdeaNumber(u8);

impl IdeaNumber {
    pub const MIN: u8 = 1;
    pub const MAX: u8 = 24;
    pub const PORTFOLIO_MAX: u8 = 20;
    pub const PROTHEUS_MIN: u8 = 21;

    pub fn try_new(value: u8) -> DomainResult<Self> {
        if !(Self::MIN..=Self::MAX).contains(&value) {
            return Err(DomainErrors::single("idea number must be between 1 and 24"));
        }
        Ok(Self(value))
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("idea number must not be blank"));
        }
        let value = trimmed
            .parse::<u8>()
            .map_err(|_| DomainErrors::single("invalid idea number"))?;
        Self::try_new(value)
    }

    pub fn from_i16(value: i16) -> DomainResult<Self> {
        let converted = u8::try_from(value)
            .map_err(|_| DomainErrors::single("idea number must be between 1 and 24"))?;
        Self::try_new(converted)
    }

    pub fn as_u8(&self) -> u8 {
        self.0
    }

    pub fn as_i16(&self) -> i16 {
        self.0 as i16
    }
}

impl ValueObject for IdeaNumber {}

/// Título da ideia: `trim` + 2..=120 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdeaTitle(String);

impl IdeaTitle {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("idea title must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "idea title must have at least 2 characters",
            ));
        }
        if length > 120 {
            errors.add(DomainError::validation(
                "idea title must have at most 120 characters",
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

impl ValueObject for IdeaTitle {}

/// Resumo da ideia (opcional): `trim` + máx. 500 caracteres.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdeaSummary(String);

impl IdeaSummary {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        if value.chars().count() > 500 {
            return Err(DomainErrors::single(
                "idea summary must have at most 500 characters",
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

impl ValueObject for IdeaSummary {}

/// Release da ideia (`Mvp`, `R1`..`R4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReleaseTag {
    Mvp,
    R1,
    R2,
    R3,
    R4,
}

impl ReleaseTag {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .collect();
        match normalized.as_str() {
            "mvp" => Ok(Self::Mvp),
            "r1" => Ok(Self::R1),
            "r2" => Ok(Self::R2),
            "r3" => Ok(Self::R3),
            "r4" => Ok(Self::R4),
            _ => Err(DomainErrors::single("invalid release tag")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mvp => "Mvp",
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
            Self::R4 => "R4",
        }
    }
}

impl ValueObject for ReleaseTag {}

impl Serialize for ReleaseTag {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ReleaseTag {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

/// Trilha da entrada da vitrine (`Portfolio` = 20 ideias; `Protheus` = trilha 21..24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum ShowcaseTrack {
    #[default]
    Portfolio,
    Protheus,
}

impl ShowcaseTrack {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '_' | '-'))
            .collect();
        match normalized.as_str() {
            "portfolio" => Ok(Self::Portfolio),
            "protheus" => Ok(Self::Protheus),
            _ => Err(DomainErrors::single("invalid showcase track")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Portfolio => "Portfolio",
            Self::Protheus => "Protheus",
        }
    }

    /// Define a trilha esperada para um número de ideia.
    pub fn for_idea_number(idea_number: IdeaNumber) -> Self {
        if idea_number.as_u8() <= IdeaNumber::PORTFOLIO_MAX {
            Self::Portfolio
        } else {
            Self::Protheus
        }
    }

    pub fn matches_idea_number(&self, idea_number: IdeaNumber) -> bool {
        *self == Self::for_idea_number(idea_number)
    }
}

impl ValueObject for ShowcaseTrack {}

impl Serialize for ShowcaseTrack {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ShowcaseTrack {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

/// Status da entrada da vitrine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ShowcaseStatus {
    Planned,
    InProgress,
    Done,
}

impl ShowcaseStatus {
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
            "done" => Ok(Self::Done),
            _ => Err(DomainErrors::single("invalid showcase status")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::InProgress => "InProgress",
            Self::Done => "Done",
        }
    }
}

impl ValueObject for ShowcaseStatus {}

impl Serialize for ShowcaseStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ShowcaseStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(|errors| serde::de::Error::custom(join_errors(&errors)))
    }
}

/// Link de demonstração validado (`http(s)://host`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoLink(String);

impl DemoLink {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("demo link must not be blank"));
        } else if !is_valid_demo_link(value) {
            errors.add(DomainError::validation(
                "demo link must be a valid http(s) URL",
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

impl ValueObject for DemoLink {}

fn is_valid_demo_link(value: &str) -> bool {
    if value.chars().any(char::is_whitespace) {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    let rest = if lower.starts_with("https://") {
        &value[8..]
    } else if lower.starts_with("http://") {
        &value[7..]
    } else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or_default();
    !host.is_empty() && !host.starts_with('.') && !host.ends_with('.')
}

/// README "Por que esta arquitetura?" em Markdown (vazio permitido fora de `Done`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadmeMarkdown(String);

impl ReadmeMarkdown {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        Ok(Self(raw.trim().to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl ValueObject for ReadmeMarkdown {}

/// Referência opcional a um projeto do Catalog (`ProjectRef`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProjectRef(Option<ProjectId>);

impl ProjectRef {
    pub fn none() -> Self {
        Self(None)
    }

    pub fn new(project_id: ProjectId) -> Self {
        Self(Some(project_id))
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("project ref must not be blank"));
        }
        ProjectId::parse(trimmed).map(Self::new)
    }

    pub fn project_id(&self) -> Option<&ProjectId> {
        self.0.as_ref()
    }

    pub fn into_option(self) -> Option<ProjectId> {
        self.0
    }

    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }
}

impl ValueObject for ProjectRef {}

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

    #[test]
    fn showcase_entry_id_supports_creation_parsing_and_display() {
        let id = ShowcaseEntryId::new_v4();
        assert_eq!(id, ShowcaseEntryId::from(*id.as_uuid()));
        assert_eq!(id.into_inner(), *id.as_uuid());
        assert_eq!(ShowcaseEntryId::parse(&id.to_string()).unwrap(), id);
        assert!(ShowcaseEntryId::parse("not-a-uuid").is_err());
    }

    #[test]
    fn idea_number_accepts_boundaries_and_rejects_out_of_range() {
        assert_eq!(IdeaNumber::try_new(1).unwrap().as_u8(), 1);
        assert_eq!(IdeaNumber::try_new(20).unwrap().as_u8(), 20);
        assert_eq!(IdeaNumber::try_new(24).unwrap().as_u8(), 24);
        assert_eq!(IdeaNumber::try_new(7).unwrap().as_i16(), 7);
        assert_eq!(IdeaNumber::from_i16(20).unwrap().as_u8(), 20);
        assert_eq!(IdeaNumber::from_i16(24).unwrap().as_u8(), 24);
        assert!(IdeaNumber::try_new(0).is_err());
        assert!(IdeaNumber::try_new(25).is_err());
        assert!(IdeaNumber::from_i16(0).is_err());
        assert!(IdeaNumber::from_i16(25).is_err());
    }

    #[test]
    fn idea_number_parse_handles_blank_and_invalid() {
        assert_eq!(IdeaNumber::parse(" 3 ").unwrap().as_u8(), 3);
        assert_eq!(IdeaNumber::parse("21").unwrap().as_u8(), 21);
        assert_eq!(IdeaNumber::parse("24").unwrap().as_u8(), 24);
        assert_eq!(
            IdeaNumber::parse("").unwrap_err().as_slice()[0].message(),
            "idea number must not be blank"
        );
        assert_eq!(
            IdeaNumber::parse("abc").unwrap_err().as_slice()[0].message(),
            "invalid idea number"
        );
        assert!(IdeaNumber::parse("25").is_err());
        assert!(IdeaNumber::parse("999").is_err());
    }

    #[test]
    fn showcase_track_parse_format_coherence_and_serde() {
        assert_eq!(ShowcaseTrack::default(), ShowcaseTrack::Portfolio);
        assert_eq!(
            ShowcaseTrack::parse("portfolio").unwrap(),
            ShowcaseTrack::Portfolio
        );
        assert_eq!(
            ShowcaseTrack::parse(" PROTHEUS ").unwrap(),
            ShowcaseTrack::Protheus
        );
        assert!(ShowcaseTrack::parse("unknown").is_err());
        assert_eq!(ShowcaseTrack::Portfolio.as_str(), "Portfolio");
        assert_eq!(ShowcaseTrack::Protheus.as_str(), "Protheus");

        let portfolio_idea = IdeaNumber::try_new(20).unwrap();
        let protheus_idea = IdeaNumber::try_new(21).unwrap();
        assert_eq!(
            ShowcaseTrack::for_idea_number(portfolio_idea),
            ShowcaseTrack::Portfolio
        );
        assert_eq!(
            ShowcaseTrack::for_idea_number(protheus_idea),
            ShowcaseTrack::Protheus
        );
        assert!(ShowcaseTrack::Portfolio.matches_idea_number(portfolio_idea));
        assert!(!ShowcaseTrack::Portfolio.matches_idea_number(protheus_idea));
        assert!(ShowcaseTrack::Protheus.matches_idea_number(protheus_idea));

        assert_eq!(
            serde_json::to_string(&ShowcaseTrack::Protheus).unwrap(),
            "\"Protheus\""
        );
        assert_eq!(
            serde_json::from_str::<ShowcaseTrack>("\"protheus\"").unwrap(),
            ShowcaseTrack::Protheus
        );
        assert!(serde_json::from_str::<ShowcaseTrack>("\"other\"").is_err());
    }

    #[test]
    fn idea_title_validates_range_and_accumulates() {
        assert_eq!(IdeaTitle::try_new("  Hub  ").unwrap().as_str(), "Hub");
        assert_eq!(IdeaTitle::try_new("   ").unwrap_err().as_slice().len(), 2);
        assert!(IdeaTitle::try_new(&"a".repeat(121)).is_err());
        assert!(IdeaTitle::try_new("x").is_err());
        assert!(IdeaTitle::try_new(&"a".repeat(120)).is_ok());
    }

    #[test]
    fn idea_summary_allows_empty_and_rejects_too_long() {
        assert!(IdeaSummary::try_new("   ").unwrap().is_empty());
        assert_eq!(
            IdeaSummary::try_new("  resumo  ").unwrap().as_str(),
            "resumo"
        );
        assert_eq!(IdeaSummary::default().as_str(), "");
        assert!(IdeaSummary::try_new(&"a".repeat(500)).is_ok());
        assert!(IdeaSummary::try_new(&"a".repeat(501)).is_err());
    }

    #[test]
    fn release_tag_parse_and_format_are_lenient() {
        assert_eq!(ReleaseTag::parse("MVP").unwrap(), ReleaseTag::Mvp);
        assert_eq!(ReleaseTag::parse(" mvp ").unwrap(), ReleaseTag::Mvp);
        assert_eq!(ReleaseTag::parse("R1").unwrap(), ReleaseTag::R1);
        assert_eq!(ReleaseTag::parse("r2").unwrap(), ReleaseTag::R2);
        assert_eq!(ReleaseTag::parse("R3").unwrap(), ReleaseTag::R3);
        assert_eq!(ReleaseTag::parse("R4").unwrap(), ReleaseTag::R4);
        assert!(ReleaseTag::parse("R5").is_err());
        assert_eq!(ReleaseTag::Mvp.as_str(), "Mvp");
        assert_eq!(ReleaseTag::R4.as_str(), "R4");
    }

    #[test]
    fn showcase_status_parse_and_format_are_lenient() {
        assert_eq!(
            ShowcaseStatus::parse(" planned ").unwrap(),
            ShowcaseStatus::Planned
        );
        assert_eq!(
            ShowcaseStatus::parse("in progress").unwrap(),
            ShowcaseStatus::InProgress
        );
        assert_eq!(
            ShowcaseStatus::parse("in_progress").unwrap(),
            ShowcaseStatus::InProgress
        );
        assert_eq!(ShowcaseStatus::parse("DONE").unwrap(), ShowcaseStatus::Done);
        assert!(ShowcaseStatus::parse("archived").is_err());
        assert_eq!(ShowcaseStatus::InProgress.as_str(), "InProgress");
    }

    #[test]
    fn demo_link_accepts_http_and_https() {
        assert_eq!(
            DemoLink::try_new(" https://demo.example.com/app ")
                .unwrap()
                .as_str(),
            "https://demo.example.com/app"
        );
        assert_eq!(
            DemoLink::try_new("http://localhost:3000").unwrap().as_str(),
            "http://localhost:3000"
        );
    }

    #[test]
    fn demo_link_rejects_blank_invalid_scheme_and_host() {
        let blank = DemoLink::try_new("   ").unwrap_err();
        assert_eq!(blank.as_slice().len(), 1);
        assert!(blank.as_slice()[0].message().contains("blank"));

        for raw in [
            "ftp://example.com",
            "example.com",
            "https://",
            "https:///path",
            "https://exa mple.com",
            "https://.example.com",
        ] {
            assert!(DemoLink::try_new(raw).is_err(), "expected err for {raw}");
        }
    }

    #[test]
    fn readme_markdown_trims_and_allows_empty() {
        assert!(ReadmeMarkdown::try_new("   ").unwrap().is_empty());
        assert_eq!(
            ReadmeMarkdown::try_new("  # Why  ").unwrap().as_str(),
            "# Why"
        );
        assert_eq!(ReadmeMarkdown::default().as_str(), "");
    }

    #[test]
    fn project_ref_supports_none_project_and_parse() {
        let none = ProjectRef::none();
        assert!(none.is_none());
        assert!(none.project_id().is_none());

        let project_id = ProjectId::new_v4();
        let reference = ProjectRef::new(project_id);
        assert!(reference.is_some());
        assert_eq!(reference.project_id(), Some(&project_id));
        assert_eq!(reference.into_option(), Some(project_id));

        assert_eq!(
            ProjectRef::parse(&project_id.to_string()).unwrap(),
            reference
        );
        assert!(ProjectRef::parse("  ").is_err());
        assert!(ProjectRef::parse("not-a-uuid").is_err());
    }

    #[test]
    fn enums_serde_round_trip_with_as_str_and_parse() {
        assert_eq!(serde_json::to_string(&ReleaseTag::Mvp).unwrap(), "\"Mvp\"");
        assert_eq!(
            serde_json::from_str::<ReleaseTag>("\"mvp\"").unwrap(),
            ReleaseTag::Mvp
        );
        assert_eq!(
            serde_json::from_str::<ReleaseTag>("\"R2\"").unwrap(),
            ReleaseTag::R2
        );
        assert!(serde_json::from_str::<ReleaseTag>("\"R9\"").is_err());

        assert_eq!(
            serde_json::to_string(&ShowcaseStatus::Done).unwrap(),
            "\"Done\""
        );
        assert_eq!(
            serde_json::from_str::<ShowcaseStatus>("\"in_progress\"").unwrap(),
            ShowcaseStatus::InProgress
        );
        assert!(serde_json::from_str::<ShowcaseStatus>("\"unknown\"").is_err());
    }
}
