use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::catalog::domain::Project;

/// Contrato de entrada da criação de projeto.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ProjectInDTO {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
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

/// Contrato de entrada da edição de projeto.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ProjectUpdateInDTO {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub start: Option<String>,
    #[serde(default)]
    pub end: Option<String>,
    #[serde(default)]
    pub owner_id: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

/// Projeto exposto pela API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProjectOutDTO {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub owner_id: String,
    pub archived_at: Option<String>,
    pub team_ids: Vec<String>,
    pub tech_ids: Vec<String>,
}

impl ProjectOutDTO {
    pub fn from_project(project: &Project) -> Self {
        let period = project.period();
        Self {
            id: project.id().to_string(),
            name: project.name().as_str().to_string(),
            description: project.description().as_str().to_string(),
            status: project.status().as_str().to_string(),
            start: period.map(|period| period.start().to_string()),
            end: period.map(|period| period.end().to_string()),
            owner_id: project.owner_id().to_string(),
            archived_at: project.archived_at().map(|at| at.to_rfc3339()),
            team_ids: project.team_ids().iter().map(ToString::to_string).collect(),
            tech_ids: project.tech_ids().iter().map(ToString::to_string).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::domain::{
        OwnerId, Period, ProjectDescription, ProjectId, ProjectName,
    };
    use chrono::NaiveDate;

    fn date(raw: &str) -> NaiveDate {
        NaiveDate::parse_from_str(raw, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn out_dto_maps_project_fields() {
        let project = Project::create(
            ProjectId::new_v4(),
            ProjectName::try_new("Atlas").unwrap(),
            ProjectDescription::try_new("desc").unwrap(),
            Some(Period::try_new(date("2026-01-01"), date("2026-02-01")).unwrap()),
            OwnerId::new_v4(),
        );
        let out = ProjectOutDTO::from_project(&project);
        assert_eq!(out.id, project.id().to_string());
        assert_eq!(out.name, "Atlas");
        assert_eq!(out.description, "desc");
        assert_eq!(out.status, "Planned");
        assert_eq!(out.start.as_deref(), Some("2026-01-01"));
        assert_eq!(out.end.as_deref(), Some("2026-02-01"));
        assert_eq!(out.owner_id, project.owner_id().to_string());
        assert!(out.archived_at.is_none());
        assert!(out.team_ids.is_empty());
        assert!(out.tech_ids.is_empty());
    }

    #[test]
    fn in_dtos_deserialize_with_defaults() {
        let create: ProjectInDTO = serde_json::from_str(
            r#"{"name":"Atlas","owner_id":"00000000-0000-0000-0000-000000000000"}"#,
        )
        .unwrap();
        assert!(create.team_ids.is_empty());
        assert!(create.tech_ids.is_empty());
        assert!(create.description.is_none());

        let update: ProjectUpdateInDTO = serde_json::from_str(r#"{"name":"Atlas"}"#).unwrap();
        assert!(update.status.is_none());
        assert!(update.owner_id.is_none());
    }
}
