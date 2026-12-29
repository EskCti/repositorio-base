use serde::{Deserialize, Serialize};

use super::super::domain::{ShowcaseCard, ShowcaseEntry, ShowcasePage};

/// Parâmetros de filtro/paginação da vitrine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListShowcaseParams {
    pub release: Option<String>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShowcaseCardDTO {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    pub status: String,
    pub release: String,
    #[serde(default)]
    pub track: Option<String>,
    #[serde(default)]
    pub demo_link: Option<String>,
    #[serde(default)]
    pub project_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShowcasePageOutDTO {
    #[serde(default)]
    pub items: Vec<ShowcaseCardDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShowcaseEntryOutDTO {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    pub status: String,
    pub release: String,
    #[serde(default)]
    pub track: Option<String>,
    #[serde(default)]
    pub demo_link: Option<String>,
    #[serde(default)]
    pub readme_md: String,
    #[serde(default)]
    pub project_ref: Option<String>,
}

impl From<&ShowcaseCardDTO> for ShowcaseCard {
    fn from(dto: &ShowcaseCardDTO) -> Self {
        Self {
            id: dto.id.clone(),
            idea_number: dto.idea_number,
            title: dto.title.clone(),
            summary: dto.summary.clone(),
            status: dto.status.clone(),
            release: dto.release.clone(),
            track: dto.track.clone(),
            demo_link: dto.demo_link.clone(),
            project_ref: dto.project_ref.clone(),
        }
    }
}

impl From<&ShowcasePageOutDTO> for ShowcasePage {
    fn from(dto: &ShowcasePageOutDTO) -> Self {
        Self {
            items: dto.items.iter().map(ShowcaseCard::from).collect::<Vec<_>>(),
            page: dto.page,
            per_page: dto.per_page,
            total: dto.total,
        }
    }
}

impl From<&ShowcaseEntryOutDTO> for ShowcaseEntry {
    fn from(dto: &ShowcaseEntryOutDTO) -> Self {
        Self {
            id: dto.id.clone(),
            idea_number: dto.idea_number,
            title: dto.title.clone(),
            summary: dto.summary.clone(),
            status: dto.status.clone(),
            release: dto.release.clone(),
            track: dto.track.clone(),
            demo_link: dto.demo_link.clone(),
            readme_md: dto.readme_md.clone(),
            project_ref: dto.project_ref.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_page_dto_deserializes_real_payload_and_maps() {
        let raw = r##"{
            "items": [
                {
                    "id": "s1",
                    "idea_number": 1,
                    "title": "Gateway",
                    "summary": "resumo",
                    "status": "Planned",
                    "release": "Mvp",
                    "demo_link": "https://demo.example.com",
                    "project_ref": "p1"
                },
                {
                    "id": "s21",
                    "idea_number": 21,
                    "title": "API REST TLPP",
                    "summary": "resumo trilha",
                    "status": "Planned",
                    "release": "R2",
                    "track": "Protheus",
                    "demo_link": null,
                    "project_ref": null
                }
            ],
            "page": 1,
            "per_page": 24,
            "total": 24
        }"##;
        let dto: ShowcasePageOutDTO = serde_json::from_str(raw).unwrap();
        let page = ShowcasePage::from(&dto);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 24);
        assert_eq!(page.total, 24);
        assert_eq!(page.items[0].idea_number, 1);
        assert_eq!(page.items[0].title, "Gateway");
        assert_eq!(page.items[0].status, "Planned");
        assert_eq!(page.items[0].release, "Mvp");
        assert_eq!(page.items[0].track, None);
        assert_eq!(
            page.items[0].demo_link.as_deref(),
            Some("https://demo.example.com")
        );
        assert_eq!(page.items[0].project_ref.as_deref(), Some("p1"));
        assert_eq!(page.items[1].idea_number, 21);
        assert_eq!(page.items[1].track.as_deref(), Some("Protheus"));

        let empty: ShowcasePageOutDTO =
            serde_json::from_str(r#"{"page":1,"per_page":20,"total":0}"#).unwrap();
        assert!(ShowcasePage::from(&empty).items.is_empty());
    }

    #[test]
    fn showcase_entry_dto_deserializes_and_maps_with_defaults() {
        let raw = r##"{
            "id": "s2",
            "idea_number": 2,
            "title": "Bulk",
            "summary": "resumo",
            "status": "Done",
            "release": "R1",
            "track": "Portfolio",
            "demo_link": null,
            "readme_md": "# Why",
            "project_ref": null
        }"##;
        let dto: ShowcaseEntryOutDTO = serde_json::from_str(raw).unwrap();
        let entry = ShowcaseEntry::from(&dto);
        assert_eq!(entry.id, "s2");
        assert_eq!(entry.idea_number, 2);
        assert_eq!(entry.title, "Bulk");
        assert_eq!(entry.summary, "resumo");
        assert_eq!(entry.status, "Done");
        assert_eq!(entry.release, "R1");
        assert_eq!(entry.track.as_deref(), Some("Portfolio"));
        assert_eq!(entry.demo_link, None);
        assert_eq!(entry.readme_md, "# Why");

        let defaults: ShowcaseEntryOutDTO = serde_json::from_str(
            r#"{"id":"s3","idea_number":3,"title":"T","status":"Planned","release":"Mvp"}"#,
        )
        .unwrap();
        assert_eq!(defaults.summary, "");
        assert_eq!(defaults.readme_md, "");
        assert_eq!(defaults.demo_link, None);
        assert_eq!(defaults.track, None);

        let track_entry: ShowcaseEntryOutDTO = serde_json::from_str(
            r#"{"id":"s21","idea_number":21,"title":"API REST TLPP","status":"Planned","release":"R2","track":"Protheus"}"#,
        )
        .unwrap();
        assert_eq!(
            ShowcaseEntry::from(&track_entry).track.as_deref(),
            Some("Protheus")
        );
    }

    #[test]
    fn list_params_round_trip() {
        let params = ListShowcaseParams {
            release: Some("Mvp".into()),
            status: Some("Planned".into()),
            page: Some(1),
            per_page: Some(20),
        };
        let json = serde_json::to_value(&params).unwrap();
        let decoded: ListShowcaseParams = serde_json::from_value(json).unwrap();
        assert_eq!(decoded, params);
    }
}
