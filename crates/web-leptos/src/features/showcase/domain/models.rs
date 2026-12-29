//! Enumerações e DTOs espelho do contrato HTTP do Showcase.
//!
//! Nenhuma regra de negócio (DEC-014) é decidida aqui; o backend é a fonte de
//! verdade. Apenas normalização leve de enums e rótulos de UI.

use serde::{Deserialize, Serialize};

/// Release da ideia (`Mvp`, `R1`..`R4`). Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReleaseTag {
    #[default]
    Mvp,
    R1,
    R2,
    R3,
    R4,
}

impl ReleaseTag {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "mvp" => Self::Mvp,
            "r1" => Self::R1,
            "r2" => Self::R2,
            "r3" => Self::R3,
            "r4" => Self::R4,
            _ => Self::Mvp,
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

    pub fn label(&self) -> &'static str {
        match self {
            Self::Mvp => "MVP",
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
            Self::R4 => "R4",
        }
    }

    pub fn all() -> [ReleaseTag; 5] {
        [Self::Mvp, Self::R1, Self::R2, Self::R3, Self::R4]
    }
}

/// Status da entrada do Showcase. Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowcaseStatus {
    #[default]
    Planned,
    InProgress,
    Done,
}

impl ShowcaseStatus {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "inprogress" => Self::InProgress,
            "done" => Self::Done,
            _ => Self::Planned,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::InProgress => "InProgress",
            Self::Done => "Done",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Planned => "Planejado",
            Self::InProgress => "Em andamento",
            Self::Done => "Concluído",
        }
    }

    pub fn all() -> [ShowcaseStatus; 3] {
        [Self::Planned, Self::InProgress, Self::Done]
    }
}

/// Trilha da entrada do Showcase. Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowcaseTrack {
    #[default]
    Portfolio,
    Protheus,
}

impl ShowcaseTrack {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "protheus" => Self::Protheus,
            _ => Self::Portfolio,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Portfolio => "Portfolio",
            Self::Protheus => "Protheus",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Portfolio => "Portfólio",
            Self::Protheus => "Trilha Protheus",
        }
    }

    pub fn all() -> [ShowcaseTrack; 2] {
        [Self::Portfolio, Self::Protheus]
    }
}

fn default_track() -> String {
    ShowcaseTrack::Portfolio.as_str().to_string()
}

/// Card da galeria (`GET /api/showcase`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcaseCard {
    pub id: String,
    pub idea_number: u32,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    pub status: String,
    pub release: String,
    #[serde(default = "default_track")]
    pub track: String,
    #[serde(default)]
    pub demo_link: Option<String>,
    #[serde(default)]
    pub project_ref: Option<String>,
}

impl ShowcaseCard {
    pub fn status_enum(&self) -> ShowcaseStatus {
        ShowcaseStatus::parse(&self.status)
    }

    pub fn release_enum(&self) -> ReleaseTag {
        ReleaseTag::parse(&self.release)
    }

    pub fn track_enum(&self) -> ShowcaseTrack {
        ShowcaseTrack::parse(&self.track)
    }
}

/// Página da galeria (`GET /api/showcase`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcasePage {
    pub items: Vec<ShowcaseCard>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Detalhe da entrada (`GET /api/showcase/{idea}`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcaseDetail {
    pub id: String,
    pub idea_number: u32,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    pub status: String,
    pub release: String,
    #[serde(default = "default_track")]
    pub track: String,
    #[serde(default)]
    pub demo_link: Option<String>,
    #[serde(default)]
    pub readme_md: String,
    #[serde(default)]
    pub project_ref: Option<String>,
}

impl ShowcaseDetail {
    pub fn status_enum(&self) -> ShowcaseStatus {
        ShowcaseStatus::parse(&self.status)
    }

    pub fn release_enum(&self) -> ReleaseTag {
        ReleaseTag::parse(&self.release)
    }

    pub fn track_enum(&self) -> ShowcaseTrack {
        ShowcaseTrack::parse(&self.track)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_parse_format_and_labels() {
        assert_eq!(ReleaseTag::parse("MVP"), ReleaseTag::Mvp);
        assert_eq!(ReleaseTag::parse(" r2 "), ReleaseTag::R2);
        assert_eq!(ReleaseTag::parse("unknown"), ReleaseTag::Mvp);
        assert_eq!(ReleaseTag::Mvp.label(), "MVP");
        assert_eq!(ReleaseTag::R3.as_str(), "R3");
        assert_eq!(ReleaseTag::all().len(), 5);

        assert_eq!(
            ShowcaseStatus::parse("in_progress"),
            ShowcaseStatus::InProgress
        );
        assert_eq!(ShowcaseStatus::parse("Done"), ShowcaseStatus::Done);
        assert_eq!(ShowcaseStatus::parse("other"), ShowcaseStatus::Planned);
        assert_eq!(ShowcaseStatus::Done.label(), "Concluído");
        assert_eq!(ShowcaseStatus::all().len(), 3);
    }

    #[test]
    fn deserializes_page_and_detail() {
        let page: ShowcasePage = serde_json::from_str(
            r#"{"items":[{"id":"e1","idea_number":1,"title":"Gateway","summary":"s","status":"InProgress","release":"R1","demo_link":"https://x.dev","project_ref":null},{"id":"e2","idea_number":21,"title":"API REST TLPP","summary":"s","status":"Planned","release":"R2","track":"Protheus","project_ref":null}],"page":1,"per_page":20,"total":2}"#,
        )
        .unwrap();
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].status_enum(), ShowcaseStatus::InProgress);
        assert_eq!(page.items[0].release_enum(), ReleaseTag::R1);
        assert_eq!(page.items[0].track_enum(), ShowcaseTrack::Portfolio);
        assert_eq!(page.items[0].demo_link.as_deref(), Some("https://x.dev"));
        assert_eq!(page.items[1].track_enum(), ShowcaseTrack::Protheus);

        let detail: ShowcaseDetail = serde_json::from_str(
            r##"{"id":"e1","idea_number":20,"title":"Hub","summary":"s","status":"Done","release":"Mvp","demo_link":"https://x.dev","readme_md":"# Why","project_ref":null}"##,
        )
        .unwrap();
        assert_eq!(detail.idea_number, 20);
        assert_eq!(detail.readme_md, "# Why");
        assert_eq!(detail.status_enum(), ShowcaseStatus::Done);
        assert_eq!(detail.release_enum(), ReleaseTag::Mvp);
        assert_eq!(detail.track_enum(), ShowcaseTrack::Portfolio);

        let track_detail: ShowcaseDetail = serde_json::from_str(
            r##"{"id":"e2","idea_number":24,"title":"Marketplaces","summary":"s","status":"Planned","release":"R2","track":"Protheus","readme_md":""}"##,
        )
        .unwrap();
        assert_eq!(track_detail.track_enum(), ShowcaseTrack::Protheus);
    }

    #[test]
    fn track_parse_labels_and_all() {
        assert_eq!(ShowcaseTrack::parse("protheus"), ShowcaseTrack::Protheus);
        assert_eq!(ShowcaseTrack::parse(" PROTHEUS "), ShowcaseTrack::Protheus);
        assert_eq!(ShowcaseTrack::parse("portfolio"), ShowcaseTrack::Portfolio);
        assert_eq!(ShowcaseTrack::parse("unknown"), ShowcaseTrack::Portfolio);
        assert_eq!(ShowcaseTrack::Portfolio.as_str(), "Portfolio");
        assert_eq!(ShowcaseTrack::Protheus.label(), "Trilha Protheus");
        assert_eq!(ShowcaseTrack::all().len(), 2);
    }
}
