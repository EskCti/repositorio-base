use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::showcase::domain::ports::{
    Page, ShowcaseCard, ShowcaseDetail, ShowcaseEntryRepository,
};
use crate::modules::showcase::domain::{
    DemoLink, MediaAsset, ReadmeMarkdown, ReleaseTag, ShowcaseEntry, ShowcaseStatus, ShowcaseTrack,
};

pub use crate::modules::showcase::domain::ports::ShowcaseReadRepository;

/// Contrato de entrada da edição de uma entrada do Showcase.
///
/// Campos omitidos preservam o valor atual; `demo_link`/`project_ref` vazios
/// limpam o valor.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ShowcaseEntryInDTO {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub demo_link: Option<String>,
    #[serde(default)]
    pub readme_md: Option<String>,
    #[serde(default)]
    pub project_ref: Option<String>,
    #[serde(default)]
    pub details_md: Option<String>,
    #[serde(default)]
    pub repo_link: Option<String>,
    #[serde(default)]
    pub demo_link_label: Option<String>,
    #[serde(default)]
    pub media: Option<Vec<MediaAssetInDTO>>,
}

/// Item de mídia recebido na edição de uma entrada.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct MediaAssetInDTO {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub thumbnail_url: Option<String>,
    #[serde(default, alias = "alt")]
    pub alt_text: String,
    #[serde(default)]
    pub caption: Option<String>,
}

/// Item de mídia exposto pela API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MediaAssetOutDTO {
    pub id: String,
    pub position: u16,
    pub kind: String,
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub alt_text: String,
    pub caption: Option<String>,
}

impl MediaAssetOutDTO {
    pub fn from_asset(asset: &MediaAsset) -> Self {
        Self {
            id: asset.id().to_string(),
            position: asset.position(),
            kind: asset.kind().as_str().to_string(),
            url: asset.url().as_str().to_string(),
            thumbnail_url: asset.thumbnail_url().as_deref().map(str::to_string),
            alt_text: asset.alt_text().as_str().to_string(),
            caption: asset.caption().as_option().map(str::to_string),
        }
    }
}

/// Entrada do Showcase exposta pela API (detalhe/edição).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ShowcaseEntryOutDTO {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub release: String,
    pub track: String,
    pub demo_link: Option<String>,
    pub readme_md: String,
    pub project_ref: Option<String>,
    pub details_md: String,
    pub repo_link: Option<String>,
    pub demo_link_label: Option<String>,
    pub media: Vec<MediaAssetOutDTO>,
    pub cover_media_url: Option<String>,
    pub media_count: u32,
}

impl ShowcaseEntryOutDTO {
    pub fn from_entry(entry: &ShowcaseEntry) -> Self {
        Self {
            id: entry.id().to_string(),
            idea_number: entry.idea_number().as_u8(),
            title: entry.title().as_str().to_string(),
            summary: entry.summary().as_str().to_string(),
            status: entry.status().as_str().to_string(),
            release: entry.release().as_str().to_string(),
            track: entry.track().as_str().to_string(),
            demo_link: entry.demo_link().map(|link| link.as_str().to_string()),
            readme_md: entry.readme_md().as_str().to_string(),
            project_ref: entry.project_ref().project_id().map(|id| id.to_string()),
            details_md: entry.details_md().as_str().to_string(),
            repo_link: entry.repo_link().map(|link| link.as_str().to_string()),
            demo_link_label: entry
                .demo_link_label()
                .map(|label| label.as_str().to_string()),
            media: entry
                .media()
                .items()
                .iter()
                .map(MediaAssetOutDTO::from_asset)
                .collect(),
            cover_media_url: entry.cover_media_url().map(str::to_string),
            media_count: entry.media_count(),
        }
    }

    pub fn from_detail(detail: &ShowcaseDetail) -> Self {
        Self {
            id: detail.id.to_string(),
            idea_number: detail.idea_number.as_u8(),
            title: detail.title.clone(),
            summary: detail.summary.clone(),
            status: detail.status.as_str().to_string(),
            release: detail.release.as_str().to_string(),
            track: detail.track.as_str().to_string(),
            demo_link: detail.demo_link.clone(),
            readme_md: detail.readme_md.clone(),
            project_ref: detail.project_ref.map(|id| id.to_string()),
            details_md: detail.details_md.clone(),
            repo_link: detail.repo_link.clone(),
            demo_link_label: detail.demo_link_label.clone(),
            media: detail
                .media
                .iter()
                .map(MediaAssetOutDTO::from_asset)
                .collect(),
            cover_media_url: detail.cover_media_url().map(str::to_string),
            media_count: detail.media_count(),
        }
    }
}

/// Card da galeria pública do Showcase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ShowcaseCardDTO {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub release: String,
    pub track: String,
    pub demo_link: Option<String>,
    pub project_ref: Option<String>,
    pub details_md: String,
    pub repo_link: Option<String>,
    pub demo_link_label: Option<String>,
    pub cover_media_url: Option<String>,
    pub media_count: u32,
}

impl ShowcaseCardDTO {
    pub fn from_card(card: &ShowcaseCard) -> Self {
        Self {
            id: card.id.to_string(),
            idea_number: card.idea_number.as_u8(),
            title: card.title.clone(),
            summary: card.summary.clone(),
            status: card.status.as_str().to_string(),
            release: card.release.as_str().to_string(),
            track: card.track.as_str().to_string(),
            demo_link: card.demo_link.clone(),
            project_ref: card.project_ref.map(|id| id.to_string()),
            details_md: card.details_md.clone(),
            repo_link: card.repo_link.clone(),
            demo_link_label: card.demo_link_label.clone(),
            cover_media_url: card.cover_media_url.clone(),
            media_count: card.media_count,
        }
    }
}

/// Página da galeria pública.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ShowcasePageOutDTO {
    pub items: Vec<ShowcaseCardDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl ShowcasePageOutDTO {
    pub fn from_page(page: Page<ShowcaseCard>) -> Self {
        Self {
            items: page.items.iter().map(ShowcaseCardDTO::from_card).collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Parâmetros de query da listagem pública do Showcase.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListShowcaseParams {
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub track: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Repositório de leitura importado apenas para reexport estável do contrato.
pub type ShowcaseEntries = std::sync::Arc<dyn ShowcaseEntryRepository>;

/// Helpers de DTO/domain usados por mapeamentos internos.
pub fn demo_link_str(link: &DemoLink) -> &str {
    link.as_str()
}

pub fn readme_str(readme: &ReadmeMarkdown) -> &str {
    readme.as_str()
}

pub fn status_str(status: ShowcaseStatus) -> &'static str {
    status.as_str()
}

pub fn release_str(release: ReleaseTag) -> &'static str {
    release.as_str()
}

pub fn track_str(track: ShowcaseTrack) -> &'static str {
    track.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::domain::ProjectId;
    use crate::modules::showcase::application::test_support::{
        sample_card, sample_detail, sample_entry,
    };
    use crate::modules::showcase::domain::{IdeaNumber, IdeaSummary, IdeaTitle};

    #[test]
    fn out_dto_maps_entry_fields() {
        let entry = sample_entry(3);
        let out = ShowcaseEntryOutDTO::from_entry(&entry);
        assert_eq!(out.id, entry.id().to_string());
        assert_eq!(out.idea_number, 3);
        assert_eq!(out.title, entry.title().as_str());
        assert_eq!(out.summary, entry.summary().as_str());
        assert_eq!(out.status, "Planned");
        assert_eq!(out.release, "R1");
        assert_eq!(out.track, "Portfolio");
        assert!(out.demo_link.is_none());
        assert_eq!(out.readme_md, "");
        assert!(out.project_ref.is_none());
        assert_eq!(out.details_md, "");
        assert!(out.repo_link.is_none());
        assert!(out.demo_link_label.is_none());
        assert!(out.media.is_empty());
        assert!(out.cover_media_url.is_none());
        assert_eq!(out.media_count, 0);
    }

    #[test]
    fn out_dto_maps_detail_with_links() {
        let detail = sample_detail(4);
        let out = ShowcaseEntryOutDTO::from_detail(&detail);
        assert_eq!(out.idea_number, 4);
        assert_eq!(out.title, detail.title);
        assert_eq!(out.readme_md, detail.readme_md);
        assert_eq!(out.project_ref, detail.project_ref.map(|id| id.to_string()));
    }

    #[test]
    fn card_and_page_dtos_map_projection() {
        let card = sample_card(5);
        let dto = ShowcaseCardDTO::from_card(&card);
        assert_eq!(dto.idea_number, 5);
        assert_eq!(dto.release, card.release.as_str());
        assert_eq!(dto.track, card.track.as_str());

        let page = Page::new(vec![card], 2, 10, 21);
        let dto_page = ShowcasePageOutDTO::from_page(page);
        assert_eq!(dto_page.items.len(), 1);
        assert_eq!(dto_page.page, 2);
        assert_eq!(dto_page.per_page, 10);
        assert_eq!(dto_page.total, 21);
    }

    #[test]
    fn in_dto_deserializes_with_defaults() {
        let empty: ShowcaseEntryInDTO = serde_json::from_str("{}").unwrap();
        assert!(empty.status.is_none());
        assert!(empty.demo_link.is_none());
        assert!(empty.readme_md.is_none());
        assert!(empty.project_ref.is_none());
        assert!(empty.details_md.is_none());
        assert!(empty.repo_link.is_none());
        assert!(empty.demo_link_label.is_none());
        assert!(empty.media.is_none());

        let params: ListShowcaseParams = serde_json::from_str("{}").unwrap();
        assert!(params.track.is_none());
        let params: ListShowcaseParams = serde_json::from_str(r#"{"track":"Protheus"}"#).unwrap();
        assert_eq!(params.track.as_deref(), Some("Protheus"));

        let full: ShowcaseEntryInDTO = serde_json::from_str(
            r##"{"status":"Done","demo_link":"https://x.dev","readme_md":"# Why","project_ref":"p","details_md":"# D","repo_link":"https://github.com/a/b","demo_link_label":"Demo","media":[{"kind":"Photo","url":"/a.webp","alt":"Foto","caption":"cap"}]}"##,
        )
        .unwrap();
        assert_eq!(full.status.as_deref(), Some("Done"));
        assert_eq!(full.demo_link.as_deref(), Some("https://x.dev"));
        assert_eq!(full.readme_md.as_deref(), Some("# Why"));
        assert_eq!(full.project_ref.as_deref(), Some("p"));
        assert_eq!(full.details_md.as_deref(), Some("# D"));
        assert_eq!(full.repo_link.as_deref(), Some("https://github.com/a/b"));
        assert_eq!(full.demo_link_label.as_deref(), Some("Demo"));
        let media = full.media.unwrap();
        assert_eq!(media[0].alt_text, "Foto");
        assert_eq!(media[0].caption.as_deref(), Some("cap"));
        assert_eq!(media[0].thumbnail_url, None);
    }

    #[test]
    fn helper_accessors_and_vo_reexports_work() {
        let link = DemoLink::try_new("https://x.dev").unwrap();
        assert_eq!(demo_link_str(&link), "https://x.dev");
        let readme = ReadmeMarkdown::try_new(" # Why ").unwrap();
        assert_eq!(readme_str(&readme), "# Why");
        assert_eq!(status_str(ShowcaseStatus::Done), "Done");
        assert_eq!(release_str(ReleaseTag::Mvp), "Mvp");
        assert_eq!(track_str(ShowcaseTrack::Portfolio), "Portfolio");
        assert_eq!(track_str(ShowcaseTrack::Protheus), "Protheus");

        let entry = ShowcaseEntry::create(
            crate::modules::showcase::domain::ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(1).unwrap(),
            IdeaTitle::try_new("Title").unwrap(),
            IdeaSummary::try_new("").unwrap(),
            ReleaseTag::Mvp,
            ShowcaseTrack::Portfolio,
        )
        .unwrap();
        let _ = ProjectId::new_v4();
        assert_eq!(entry.idea_number().as_u8(), 1);
    }
    #[test]
    fn media_and_rich_fields_map_in_out_dtos() {
        use crate::modules::showcase::domain::{
            DemoLinkLabel, DetailedDescription, MediaAltText, MediaAsset, MediaCaption,
            MediaGallery, MediaKind, MediaThumbnailUrl, MediaUrl, RepositoryLink,
        };

        let mut entry = sample_entry(2);
        entry
            .change_details(DetailedDescription::try_new("# Detalhes").unwrap())
            .unwrap();
        entry
            .change_repo_link(Some(
                RepositoryLink::try_new("https://github.com/acme/repo").unwrap(),
            ))
            .unwrap();
        entry
            .change_demo_link_label(Some(DemoLinkLabel::try_new("Ver demo").unwrap()))
            .unwrap();
        let asset = MediaAsset::try_new(
            0,
            MediaKind::Photo,
            MediaUrl::try_new("/media/a.webp").unwrap(),
            MediaThumbnailUrl::none(),
            MediaAltText::try_new("Foto").unwrap(),
            MediaCaption::try_new(Some("Legenda")).unwrap(),
        )
        .unwrap();
        entry
            .replace_media(MediaGallery::try_new(vec![asset], 8).unwrap())
            .unwrap();

        let out = ShowcaseEntryOutDTO::from_entry(&entry);
        assert_eq!(out.details_md, "# Detalhes");
        assert_eq!(
            out.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(out.demo_link_label.as_deref(), Some("Ver demo"));
        assert_eq!(out.media.len(), 1);
        assert_eq!(out.media[0].kind, "Photo");
        assert_eq!(out.media[0].url, "/media/a.webp");
        assert_eq!(out.media[0].alt_text, "Foto");
        assert_eq!(out.media[0].caption.as_deref(), Some("Legenda"));
        assert_eq!(out.cover_media_url.as_deref(), Some("/media/a.webp"));
        assert_eq!(out.media_count, 1);
    }

    #[test]
    fn card_dto_maps_cover_and_count() {
        let mut card = sample_card(6);
        card.details_md = "detalhes".into();
        card.repo_link = Some("https://github.com/acme/repo".into());
        card.demo_link_label = Some("Demo".into());
        card.cover_media_url = Some("/media/cover.webp".into());
        card.media_count = 3;
        let dto = ShowcaseCardDTO::from_card(&card);
        assert_eq!(dto.details_md, "detalhes");
        assert_eq!(
            dto.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(dto.demo_link_label.as_deref(), Some("Demo"));
        assert_eq!(dto.cover_media_url.as_deref(), Some("/media/cover.webp"));
        assert_eq!(dto.media_count, 3);
    }
}
