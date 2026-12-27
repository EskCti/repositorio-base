use serde::{Deserialize, Serialize};

use super::super::domain::value_objects::ProjectDraft;
use super::super::domain::{
    HealthDashboard, Project, ProjectPage, ProjectSummary, StatusTotal, TeamTotal, TechTotal,
};

/// Contrato de entrada da criação de projeto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectInDTO {
    pub name: String,
    pub description: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub owner_id: String,
    pub team_ids: Vec<String>,
    pub tech_ids: Vec<String>,
}

impl From<&ProjectDraft> for ProjectInDTO {
    fn from(draft: &ProjectDraft) -> Self {
        Self {
            name: draft.name().as_str().to_string(),
            description: Some(draft.description().to_string()),
            start: draft.start().map(str::to_string),
            end: draft.end().map(str::to_string),
            owner_id: draft.owner_id().as_str().to_string(),
            team_ids: Vec::new(),
            tech_ids: Vec::new(),
        }
    }
}

/// Contrato de entrada da edição de projeto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectUpdateInDTO {
    pub name: String,
    pub description: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub owner_id: Option<String>,
    pub status: Option<String>,
}

impl ProjectUpdateInDTO {
    pub fn from_draft(draft: &ProjectDraft, status_change: Option<&str>) -> Self {
        Self {
            name: draft.name().as_str().to_string(),
            description: Some(draft.description().to_string()),
            start: draft.start().map(str::to_string),
            end: draft.end().map(str::to_string),
            owner_id: Some(draft.owner_id().as_str().to_string()),
            status: status_change.map(str::to_string),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProjectOutDTO {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub status: String,
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
    pub owner_id: String,
    #[serde(default)]
    pub archived_at: Option<String>,
    #[serde(default)]
    pub team_ids: Vec<String>,
    #[serde(default)]
    pub tech_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProjectSummaryOutDTO {
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
    pub owner_id: String,
    #[serde(default)]
    pub team_ids: Vec<String>,
    #[serde(default)]
    pub tech_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProjectPageOutDTO {
    #[serde(default)]
    pub items: Vec<ProjectSummaryOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct StatusTotalOutDTO {
    pub status: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TeamTotalOutDTO {
    pub team_id: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TechnologyTotalOutDTO {
    pub tech_id: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HealthDashboardOutDTO {
    #[serde(default)]
    pub total_projects: i64,
    #[serde(default)]
    pub by_status: Vec<StatusTotalOutDTO>,
    #[serde(default)]
    pub by_team: Vec<TeamTotalOutDTO>,
    #[serde(default)]
    pub by_technology: Vec<TechnologyTotalOutDTO>,
}

impl From<&ProjectOutDTO> for Project {
    fn from(dto: &ProjectOutDTO) -> Self {
        Self {
            id: dto.id.clone(),
            name: dto.name.clone(),
            description: dto.description.clone(),
            status: dto.status.clone(),
            start: dto.start.clone(),
            end: dto.end.clone(),
            owner_id: dto.owner_id.clone(),
            archived_at: dto.archived_at.clone(),
            team_ids: dto.team_ids.clone(),
            tech_ids: dto.tech_ids.clone(),
        }
    }
}

impl From<&ProjectSummaryOutDTO> for ProjectSummary {
    fn from(dto: &ProjectSummaryOutDTO) -> Self {
        Self {
            id: dto.id.clone(),
            name: dto.name.clone(),
            status: dto.status.clone(),
            start: dto.start.clone(),
            end: dto.end.clone(),
            owner_id: dto.owner_id.clone(),
            team_ids: dto.team_ids.clone(),
            tech_ids: dto.tech_ids.clone(),
        }
    }
}

impl From<&ProjectPageOutDTO> for ProjectPage {
    fn from(dto: &ProjectPageOutDTO) -> Self {
        Self {
            items: dto
                .items
                .iter()
                .map(ProjectSummary::from)
                .collect::<Vec<_>>(),
            page: dto.page,
            per_page: dto.per_page,
            total: dto.total,
        }
    }
}

impl From<&HealthDashboardOutDTO> for HealthDashboard {
    fn from(dto: &HealthDashboardOutDTO) -> Self {
        Self {
            total_projects: dto.total_projects,
            by_status: dto
                .by_status
                .iter()
                .map(|item| StatusTotal {
                    status: item.status.clone(),
                    total: item.total,
                })
                .collect(),
            by_team: dto
                .by_team
                .iter()
                .map(|item| TeamTotal {
                    team_id: item.team_id.clone(),
                    total: item.total,
                })
                .collect(),
            by_technology: dto
                .by_technology
                .iter()
                .map(|item| TechTotal {
                    tech_id: item.tech_id.clone(),
                    total: item.total,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_detail_dto_deserializes_real_payload_and_maps() {
        let raw = r#"{
            "id": "p1",
            "name": "Atlas",
            "description": "projeto",
            "status": "Planned",
            "start": "2026-01-01",
            "end": "2026-02-01",
            "owner_id": "u1",
            "archived_at": null,
            "team_ids": ["t1"],
            "tech_ids": ["x1"]
        }"#;
        let dto: ProjectOutDTO = serde_json::from_str(raw).unwrap();
        let project = Project::from(&dto);
        assert_eq!(project.id, "p1");
        assert_eq!(project.name, "Atlas");
        assert_eq!(project.description, "projeto");
        assert_eq!(project.status, "Planned");
        assert_eq!(project.start.as_deref(), Some("2026-01-01"));
        assert_eq!(project.end.as_deref(), Some("2026-02-01"));
        assert_eq!(project.owner_id, "u1");
        assert_eq!(project.archived_at, None);
        assert_eq!(project.team_ids, vec!["t1".to_string()]);
        assert_eq!(project.tech_ids, vec!["x1".to_string()]);

        let defaults: ProjectOutDTO =
            serde_json::from_str(r#"{"id":"p2","name":"B","status":"Planned","owner_id":"u1"}"#)
                .unwrap();
        assert_eq!(defaults.description, "");
        assert!(defaults.start.is_none());
        assert!(defaults.archived_at.is_none());
        assert!(defaults.team_ids.is_empty());
    }

    #[test]
    fn page_and_dashboard_dtos_map_real_fields() {
        let page: ProjectPageOutDTO = serde_json::from_str(
            r#"{
                "items": [{"id":"p1","name":"Atlas","status":"Planned","owner_id":"u1","start":null,"end":null,"team_ids":[],"tech_ids":[]}],
                "page": 1,
                "per_page": 20,
                "total": 1
            }"#,
        )
        .unwrap();
        let mapped = ProjectPage::from(&page);
        assert_eq!(mapped.page, 1);
        assert_eq!(mapped.per_page, 20);
        assert_eq!(mapped.total, 1);
        assert_eq!(mapped.items[0].name, "Atlas");

        let dashboard: HealthDashboardOutDTO = serde_json::from_str(
            r#"{
                "total_projects": 2,
                "by_status": [{"status":"Planned","total":2}],
                "by_team": [{"team_id":"t1","total":1}],
                "by_technology": [{"tech_id":"x1","total":1}]
            }"#,
        )
        .unwrap();
        let mapped = HealthDashboard::from(&dashboard);
        assert_eq!(mapped.total_projects, 2);
        assert_eq!(mapped.by_status[0].status, "Planned");
        assert_eq!(mapped.by_team[0].team_id, "t1");
        assert_eq!(mapped.by_technology[0].tech_id, "x1");

        let empty: HealthDashboardOutDTO = serde_json::from_str("{}").unwrap();
        assert_eq!(HealthDashboard::from(&empty).total_projects, 0);
    }

    #[test]
    fn request_dtos_serialize_from_draft_with_status_only_when_changed() {
        let draft = ProjectDraft::try_new(
            "Atlas",
            "desc",
            "2026-01-01",
            "2026-02-01",
            "u1",
            Some("InProgress"),
        )
        .unwrap();

        let create = ProjectInDTO::from(&draft);
        let json = serde_json::to_value(&create).unwrap();
        assert_eq!(json["name"], "Atlas");
        assert_eq!(json["description"], "desc");
        assert_eq!(json["start"], "2026-01-01");
        assert_eq!(json["end"], "2026-02-01");
        assert_eq!(json["owner_id"], "u1");
        assert_eq!(json["team_ids"], serde_json::json!([]));
        assert_eq!(json["tech_ids"], serde_json::json!([]));

        let update = ProjectUpdateInDTO::from_draft(&draft, None);
        let json = serde_json::to_value(&update).unwrap();
        assert_eq!(json["status"], serde_json::Value::Null);
        assert_eq!(json["owner_id"], "u1");

        let update = ProjectUpdateInDTO::from_draft(&draft, Some("Completed"));
        let json = serde_json::to_value(&update).unwrap();
        assert_eq!(json["status"], "Completed");
    }
}
