use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::showcase::domain::ports::{
    Page, ShowcaseCard, ShowcaseDetail, ShowcaseEntryRepository,
};
use crate::modules::showcase::domain::{
    DemoLink, ReadmeMarkdown, ReleaseTag, ShowcaseEntry, ShowcaseStatus, ShowcaseTrack,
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

        let params: ListShowcaseParams = serde_json::from_str("{}").unwrap();
        assert!(params.track.is_none());
        let params: ListShowcaseParams = serde_json::from_str(r#"{"track":"Protheus"}"#).unwrap();
        assert_eq!(params.track.as_deref(), Some("Protheus"));

        let full: ShowcaseEntryInDTO = serde_json::from_str(
            r##"{"status":"Done","demo_link":"https://x.dev","readme_md":"# Why","project_ref":"p"}"##,
        )
        .unwrap();
        assert_eq!(full.status.as_deref(), Some("Done"));
        assert_eq!(full.demo_link.as_deref(), Some("https://x.dev"));
        assert_eq!(full.readme_md.as_deref(), Some("# Why"));
        assert_eq!(full.project_ref.as_deref(), Some("p"));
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
}
