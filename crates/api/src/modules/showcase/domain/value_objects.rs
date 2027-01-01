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

/// Tipo de mídia da galeria do Showcase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaKind {
    Photo,
    Video,
}

impl MediaKind {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "photo" | "image" => Ok(Self::Photo),
            "video" => Ok(Self::Video),
            _ => Err(DomainErrors::single("media kind must be Photo or Video")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Photo => "Photo",
            Self::Video => "Video",
        }
    }

    pub fn is_video(&self) -> bool {
        matches!(self, Self::Video)
    }
}

impl ValueObject for MediaKind {}

/// URL de mídia: `https://` ou caminho estático absoluto (`/...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaUrl(String);

impl MediaUrl {
    pub const DEFAULT_MAX_LEN: usize = 2048;

    pub fn try_new(raw: &str) -> DomainResult<Self> {
        Self::try_new_with_limit(raw, Self::DEFAULT_MAX_LEN)
    }

    pub fn try_new_with_limit(raw: &str, max_len: usize) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("media URL must not be blank"));
        } else {
            if value.chars().count() > max_len {
                errors.add(DomainError::validation(format!(
                    "media URL must have at most {max_len} characters"
                )));
            }
            if !is_valid_media_url(value) {
                errors.add(DomainError::validation(
                    "media URL must be an https URL or an absolute static path",
                ));
            }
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

impl ValueObject for MediaUrl {}

fn is_valid_media_url(value: &str) -> bool {
    if value.chars().any(char::is_whitespace) || value.contains('\\') {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("https://") {
        let rest = &value[8..];
        let host = rest.split('/').next().unwrap_or_default();
        return !host.is_empty() && !host.starts_with('.') && !host.ends_with('.');
    }
    value.starts_with('/') && !value.starts_with("//") && value != "/" && !value.contains("..")
}

/// Texto alternativo obrigatório da mídia (`1..=200`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaAltText(String);

impl MediaAltText {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("media alt text must not be blank"));
        }
        if length > 200 {
            errors.add(DomainError::validation(
                "media alt text must have at most 200 characters",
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

impl ValueObject for MediaAltText {}

/// Legenda opcional da mídia (`<= 300` caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaCaption(String);

impl MediaCaption {
    pub fn try_new(raw: Option<&str>) -> DomainResult<Self> {
        let value = raw.unwrap_or_default().trim();
        if value.chars().count() > 300 {
            return Err(DomainErrors::single(
                "media caption must have at most 300 characters",
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_option(&self) -> Option<&str> {
        if self.0.is_empty() {
            None
        } else {
            Some(&self.0)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl ValueObject for MediaCaption {}

/// Thumbnail/pôster opcional (obrigatório para vídeo).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaThumbnailUrl(Option<MediaUrl>);

impl MediaThumbnailUrl {
    pub fn none() -> Self {
        Self(None)
    }

    pub fn try_new(raw: Option<&str>) -> DomainResult<Self> {
        Self::try_new_with_limit(raw, MediaUrl::DEFAULT_MAX_LEN)
    }

    pub fn try_new_with_limit(raw: Option<&str>, max_len: usize) -> DomainResult<Self> {
        let value = raw.map(str::trim).filter(|value| !value.is_empty());
        match value {
            Some(value) => MediaUrl::try_new_with_limit(value, max_len).map(|url| Self(Some(url))),
            None => Ok(Self(None)),
        }
    }

    pub fn as_deref(&self) -> Option<&str> {
        self.0.as_ref().map(MediaUrl::as_str)
    }

    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }

    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

impl ValueObject for MediaThumbnailUrl {}

/// Item de mídia pertencente ao aggregate `ShowcaseEntry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaAsset {
    id: Uuid,
    position: u16,
    kind: MediaKind,
    url: MediaUrl,
    thumbnail_url: MediaThumbnailUrl,
    alt_text: MediaAltText,
    caption: MediaCaption,
}

impl MediaAsset {
    #[allow(clippy::too_many_arguments)]
    pub fn try_new(
        position: u16,
        kind: MediaKind,
        url: MediaUrl,
        thumbnail_url: MediaThumbnailUrl,
        alt_text: MediaAltText,
        caption: MediaCaption,
    ) -> DomainResult<Self> {
        Self::build(
            Uuid::new_v4(),
            position,
            kind,
            url,
            thumbnail_url,
            alt_text,
            caption,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        position: u16,
        kind: MediaKind,
        url: MediaUrl,
        thumbnail_url: MediaThumbnailUrl,
        alt_text: MediaAltText,
        caption: MediaCaption,
    ) -> DomainResult<Self> {
        Self::build(id, position, kind, url, thumbnail_url, alt_text, caption)
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        id: Uuid,
        position: u16,
        kind: MediaKind,
        url: MediaUrl,
        thumbnail_url: MediaThumbnailUrl,
        alt_text: MediaAltText,
        caption: MediaCaption,
    ) -> DomainResult<Self> {
        if kind.is_video() && thumbnail_url.is_none() {
            return Err(DomainErrors::single(
                "video media requires a thumbnail/poster URL",
            ));
        }
        Ok(Self {
            id,
            position,
            kind,
            url,
            thumbnail_url,
            alt_text,
            caption,
        })
    }

    pub fn with_position(mut self, position: u16) -> Self {
        self.position = position;
        self
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn position(&self) -> u16 {
        self.position
    }

    pub fn kind(&self) -> MediaKind {
        self.kind
    }

    pub fn url(&self) -> &MediaUrl {
        &self.url
    }

    pub fn thumbnail_url(&self) -> &MediaThumbnailUrl {
        &self.thumbnail_url
    }

    pub fn alt_text(&self) -> &MediaAltText {
        &self.alt_text
    }

    pub fn caption(&self) -> &MediaCaption {
        &self.caption
    }
}

/// Galeria ordenada de mídias de uma entrada do Showcase.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaGallery(Vec<MediaAsset>);

impl MediaGallery {
    pub fn empty() -> Self {
        Self(Vec::new())
    }

    pub fn try_new(assets: Vec<MediaAsset>, max_items: usize) -> DomainResult<Self> {
        if assets.len() > max_items {
            return Err(DomainErrors::single(format!(
                "media gallery supports at most {max_items} items"
            )));
        }
        Ok(Self::normalize(assets))
    }

    /// Reconstitui a galeria persistida sem reaplicar o limite configurável.
    pub fn restore(assets: Vec<MediaAsset>) -> Self {
        Self::normalize(assets)
    }

    fn normalize(assets: Vec<MediaAsset>) -> Self {
        Self(
            assets
                .into_iter()
                .enumerate()
                .map(|(index, asset)| asset.with_position(index as u16))
                .collect(),
        )
    }

    pub fn items(&self) -> &[MediaAsset] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn cover_url(&self) -> Option<&str> {
        cover_url_for(&self.0)
    }
}

impl ValueObject for MediaGallery {}

/// Calcula a capa da galeria: primeira foto ou pôster do primeiro vídeo.
pub fn cover_url_for(assets: &[MediaAsset]) -> Option<&str> {
    assets
        .iter()
        .find(|asset| asset.kind() == MediaKind::Photo)
        .map(|asset| asset.url().as_str())
        .or_else(|| {
            assets
                .iter()
                .find(|asset| asset.kind() == MediaKind::Video)
                .and_then(|asset| asset.thumbnail_url().as_deref())
        })
}

/// Descrição detalhada em Markdown (`<= 10.000` caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DetailedDescription(String);

impl DetailedDescription {
    pub const MAX_LEN: usize = 10_000;

    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        if value.chars().count() > Self::MAX_LEN {
            return Err(DomainErrors::single(
                "detailed description must have at most 10000 characters",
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

impl ValueObject for DetailedDescription {}

/// Link de repositório GitHub/HTTP(S) opcional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryLink(String);

impl RepositoryLink {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("repository link must not be blank"));
        } else if !is_valid_demo_link(value) {
            errors.add(DomainError::validation(
                "repository link must be a valid http(s) URL",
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

impl ValueObject for RepositoryLink {}

/// Rótulo acessível do link de demonstração (`1..=120`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoLinkLabel(String);

impl DemoLinkLabel {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();
        if value.is_empty() {
            errors.add(DomainError::validation("demo link label must not be blank"));
        }
        if length > 120 {
            errors.add(DomainError::validation(
                "demo link label must have at most 120 characters",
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

impl ValueObject for DemoLinkLabel {}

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
    #[test]
    fn media_kind_parse_and_format() {
        assert_eq!(MediaKind::parse("photo").unwrap(), MediaKind::Photo);
        assert_eq!(MediaKind::parse(" IMAGE ").unwrap(), MediaKind::Photo);
        assert_eq!(MediaKind::parse("video").unwrap(), MediaKind::Video);
        assert!(MediaKind::parse("audio").is_err());
        assert_eq!(MediaKind::Photo.as_str(), "Photo");
        assert_eq!(MediaKind::Video.as_str(), "Video");
        assert!(MediaKind::Video.is_video());
        assert!(!MediaKind::Photo.is_video());
    }

    #[test]
    fn media_url_accepts_https_and_static_paths_only() {
        assert_eq!(
            MediaUrl::try_new(" https://cdn.example.com/a.webp ")
                .unwrap()
                .as_str(),
            "https://cdn.example.com/a.webp"
        );
        assert_eq!(
            MediaUrl::try_new("/media/photo.webp").unwrap().as_str(),
            "/media/photo.webp"
        );
        for raw in [
            "",
            "   ",
            "http://cdn.example.com/a.webp",
            "/",
            "//cdn.example.com/a.webp",
            "/media/../secret.webp",
            "media/a.webp",
            "https://",
            "https:///a.webp",
            "https://.example.com/a.webp",
            "https://cdn.example.com/a b.webp",
            "https://cdn.example.com\\a.webp",
        ] {
            assert!(MediaUrl::try_new(raw).is_err(), "expected err for {raw:?}");
        }
        assert!(MediaUrl::try_new_with_limit("/a.webp", 5).is_err());
        assert!(MediaUrl::try_new_with_limit("/a.webp", 7).is_ok());
    }

    #[test]
    fn media_text_vos_validate_boundaries() {
        assert!(MediaAltText::try_new("   ").is_err());
        assert!(MediaAltText::try_new(&"a".repeat(201)).is_err());
        assert_eq!(MediaAltText::try_new("  foto  ").unwrap().as_str(), "foto");

        assert!(MediaCaption::try_new(None).unwrap().is_empty());
        assert_eq!(
            MediaCaption::try_new(Some("  legenda ")).unwrap().as_str(),
            "legenda"
        );
        assert_eq!(
            MediaCaption::try_new(Some(" legenda "))
                .unwrap()
                .as_option(),
            Some("legenda")
        );
        assert!(MediaCaption::try_new(Some(&"a".repeat(301))).is_err());

        assert!(MediaThumbnailUrl::none().is_none());
        assert!(MediaThumbnailUrl::try_new(Some("  ")).unwrap().is_none());
        assert!(MediaThumbnailUrl::try_new(Some("http://x")).is_err());
        assert_eq!(
            MediaThumbnailUrl::try_new(Some("/p.webp"))
                .unwrap()
                .as_deref(),
            Some("/p.webp")
        );
        assert!(MediaThumbnailUrl::try_new(Some("/p.webp"))
            .unwrap()
            .is_some());
    }

    #[test]
    fn media_asset_enforces_video_thumbnail_and_accessors() {
        let photo = MediaAsset::try_new(
            3,
            MediaKind::Photo,
            MediaUrl::try_new("/a.webp").unwrap(),
            MediaThumbnailUrl::none(),
            MediaAltText::try_new("foto").unwrap(),
            MediaCaption::try_new(Some("cap")).unwrap(),
        )
        .unwrap();
        assert_eq!(photo.position(), 3);
        assert_eq!(photo.kind(), MediaKind::Photo);
        assert_eq!(photo.url().as_str(), "/a.webp");
        assert!(photo.thumbnail_url().is_none());
        assert_eq!(photo.alt_text().as_str(), "foto");
        assert_eq!(photo.caption().as_str(), "cap");
        let photo_id = photo.id();
        assert_eq!(photo.clone().with_position(0).position(), 0);
        assert_eq!(photo.id(), photo_id);

        let missing_poster = MediaAsset::try_new(
            0,
            MediaKind::Video,
            MediaUrl::try_new("/a.mp4").unwrap(),
            MediaThumbnailUrl::none(),
            MediaAltText::try_new("video").unwrap(),
            MediaCaption::try_new(None).unwrap(),
        );
        assert!(missing_poster.is_err());

        let restored = MediaAsset::restore(
            photo.id(),
            0,
            MediaKind::Video,
            MediaUrl::try_new("/a.mp4").unwrap(),
            MediaThumbnailUrl::try_new(Some("/p.webp")).unwrap(),
            MediaAltText::try_new("video").unwrap(),
            MediaCaption::try_new(None).unwrap(),
        )
        .unwrap();
        assert_eq!(restored.id(), photo.id());
    }

    #[test]
    fn gallery_enforces_limit_normalizes_and_covers() {
        let photo = |pos: u16| {
            MediaAsset::try_new(
                pos,
                MediaKind::Photo,
                MediaUrl::try_new("/a.webp").unwrap(),
                MediaThumbnailUrl::none(),
                MediaAltText::try_new("foto").unwrap(),
                MediaCaption::try_new(None).unwrap(),
            )
            .unwrap()
        };
        let video = MediaAsset::try_new(
            5,
            MediaKind::Video,
            MediaUrl::try_new("/v.mp4").unwrap(),
            MediaThumbnailUrl::try_new(Some("/poster.webp")).unwrap(),
            MediaAltText::try_new("video").unwrap(),
            MediaCaption::try_new(None).unwrap(),
        )
        .unwrap();

        let gallery = MediaGallery::try_new(vec![video.clone(), photo(9)], 2).unwrap();
        assert_eq!(gallery.len(), 2);
        assert_eq!(gallery.items()[0].position(), 0);
        assert_eq!(gallery.items()[1].position(), 1);
        assert_eq!(gallery.cover_url(), Some("/a.webp"));
        assert!(!gallery.is_empty());

        let videos_only = MediaGallery::restore(vec![video.clone()]);
        assert_eq!(videos_only.cover_url(), Some("/poster.webp"));
        assert!(MediaGallery::empty().cover_url().is_none());
        assert!(MediaGallery::try_new(vec![video, photo(1)], 1).is_err());
    }

    #[test]
    fn rich_text_and_link_vos_validate() {
        assert_eq!(
            DetailedDescription::try_new("  # detalhes ")
                .unwrap()
                .as_str(),
            "# detalhes"
        );
        assert!(DetailedDescription::try_new(&"a".repeat(10_001)).is_err());
        assert!(DetailedDescription::default().is_empty());

        assert_eq!(
            RepositoryLink::try_new(" https://github.com/acme/repo ")
                .unwrap()
                .as_str(),
            "https://github.com/acme/repo"
        );
        assert!(RepositoryLink::try_new("   ").is_err());
        assert!(RepositoryLink::try_new("github.com/acme/repo").is_err());

        assert_eq!(
            DemoLinkLabel::try_new("  Ver demo ").unwrap().as_str(),
            "Ver demo"
        );
        assert!(DemoLinkLabel::try_new("   ").is_err());
        assert!(DemoLinkLabel::try_new(&"a".repeat(121)).is_err());
    }
}
