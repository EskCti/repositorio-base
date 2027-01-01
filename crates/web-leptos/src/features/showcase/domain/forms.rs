//! Formulários e filtros espelho usados pela UI do Showcase.
//!
//! Contêineres de valores digitados; nenhuma validação de negócio aqui — o
//! backend responde `{ "errors": [...] }` (RN-008).

use crate::features::showcase::domain::{MediaAsset, ShowcaseDetail};

/// Filtros/paginação da galeria pública.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowcaseFilter {
    pub release: Option<String>,
    pub status: Option<String>,
    pub track: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl Default for ShowcaseFilter {
    fn default() -> Self {
        Self {
            release: None,
            status: None,
            track: None,
            page: 1,
            per_page: 20,
        }
    }
}

/// Edição de entrada (`PUT /api/showcase/{idea}`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShowcaseForm {
    pub status: String,
    pub demo_link: String,
    pub readme_md: String,
    pub details_md: String,
    pub repo_link: String,
    pub demo_link_label: String,
    pub media: Vec<MediaAsset>,
}

impl ShowcaseForm {
    pub fn from_detail(detail: &ShowcaseDetail) -> Self {
        Self {
            status: detail.status_enum().as_str().to_string(),
            demo_link: detail.demo_link.clone().unwrap_or_default(),
            readme_md: detail.readme_md.clone(),
            details_md: detail.details_md.clone(),
            repo_link: detail.repo_link.clone().unwrap_or_default(),
            demo_link_label: detail.demo_link_label.clone().unwrap_or_default(),
            media: detail.media.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_defaults_and_form_from_detail() {
        let filter = ShowcaseFilter::default();
        assert_eq!(filter.page, 1);
        assert_eq!(filter.per_page, 20);
        assert!(filter.release.is_none());
        assert!(filter.track.is_none());

        let detail = ShowcaseDetail {
            id: "e1".into(),
            idea_number: 4,
            title: "Sync".into(),
            summary: "s".into(),
            status: "Done".into(),
            release: "R3".into(),
            track: "Portfolio".into(),
            demo_link: Some("https://x.dev".into()),
            readme_md: "# Why".into(),
            project_ref: None,
            details_md: "Detalhes".into(),
            repo_link: Some("https://github.com/acme/x".into()),
            demo_link_label: Some("Ver demo".into()),
            media: vec![MediaAsset::photo("/p.webp", "Foto")],
            cover_media_url: Some("/p.webp".into()),
            media_count: 1,
        };
        let form = ShowcaseForm::from_detail(&detail);
        assert_eq!(form.status, "Done");
        assert_eq!(form.demo_link, "https://x.dev");
        assert_eq!(form.readme_md, "# Why");
        assert_eq!(form.details_md, "Detalhes");
        assert_eq!(form.repo_link, "https://github.com/acme/x");
        assert_eq!(form.demo_link_label, "Ver demo");
        assert_eq!(form.media.len(), 1);
    }
}
