use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::catalog::domain::ports::{HealthDashboard, Page, ProjectSummary, TeamSummary};
use crate::modules::catalog::domain::{Member, Project, Team, Technology};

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

/// Contrato de entrada de um membro da equipe.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MemberInDTO {
    pub name: String,
    pub email: String,
    pub role: String,
}

/// Contrato de entrada da criação de equipe.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TeamInDTO {
    pub name: String,
    #[serde(default)]
    pub members: Vec<MemberInDTO>,
}

/// Contrato de entrada da edição de equipe (renomear).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TeamUpdateInDTO {
    pub name: String,
}

/// Contrato de entrada da troca de papel de um membro.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MemberRoleInDTO {
    pub role: String,
}

/// Membro exposto pela API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MemberOutDTO {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
}

/// Equipe exposta pela API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TeamOutDTO {
    pub id: String,
    pub name: String,
    pub members: Vec<MemberOutDTO>,
}

impl MemberOutDTO {
    pub fn from_member(member: &Member) -> Self {
        Self {
            id: member.id().to_string(),
            name: member.name().as_str().to_string(),
            email: member.email().as_str().to_string(),
            role: member.role().as_str().to_string(),
        }
    }
}

impl TeamOutDTO {
    pub fn from_team(team: &Team) -> Self {
        Self {
            id: team.id().to_string(),
            name: team.name().as_str().to_string(),
            members: team
                .members()
                .iter()
                .map(MemberOutDTO::from_member)
                .collect(),
        }
    }
}

/// Contrato de entrada de uma tecnologia (catálogo global).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct TechnologyInDTO {
    pub tag: String,
    #[serde(default)]
    pub category: Option<String>,
}

/// Tecnologia exposta pela API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TechnologyOutDTO {
    pub id: String,
    pub tag: String,
    pub category: Option<String>,
}

impl TechnologyOutDTO {
    pub fn from_technology(technology: &Technology) -> Self {
        Self {
            id: technology.id().to_string(),
            tag: technology.tag().as_str().to_string(),
            category: technology.category().map(|c| c.as_str().to_string()),
        }
    }
}

/// Contrato de entrada para vincular uma equipe ao projeto.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LinkTeamInDTO {
    pub team_id: String,
}

/// Contrato de entrada para vincular uma tecnologia ao projeto.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LinkTechnologyInDTO {
    pub technology_id: String,
}

/// Parâmetros de query da listagem de projetos (RF-007).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ListProjectsParams {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub team: Option<String>,
    #[serde(default)]
    pub tech: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Item (resumo) da listagem de projetos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProjectSummaryOutDTO {
    pub id: String,
    pub name: String,
    pub status: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub owner_id: String,
    pub team_ids: Vec<String>,
    pub tech_ids: Vec<String>,
}

impl ProjectSummaryOutDTO {
    pub fn from_summary(summary: &ProjectSummary) -> Self {
        Self {
            id: summary.id.to_string(),
            name: summary.name.clone(),
            status: summary.status.as_str().to_string(),
            start: summary.start.map(|date| date.to_string()),
            end: summary.end.map(|date| date.to_string()),
            owner_id: summary.owner_id.to_string(),
            team_ids: summary.team_ids.iter().map(ToString::to_string).collect(),
            tech_ids: summary.tech_ids.iter().map(ToString::to_string).collect(),
        }
    }
}

/// Página de projetos retornada pela listagem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ProjectPageOutDTO {
    pub items: Vec<ProjectSummaryOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl ProjectPageOutDTO {
    pub fn from_page(page: Page<ProjectSummary>) -> Self {
        Self {
            items: page
                .items
                .iter()
                .map(ProjectSummaryOutDTO::from_summary)
                .collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Total de projetos por status (saída do dashboard).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct StatusTotalOutDTO {
    pub status: String,
    pub total: i64,
}

/// Total de projetos por equipe (saída do dashboard).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TeamTotalOutDTO {
    pub team_id: String,
    pub total: i64,
}

/// Total de projetos por tecnologia (saída do dashboard).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TechnologyTotalOutDTO {
    pub tech_id: String,
    pub total: i64,
}

/// Dashboard de saúde do portfólio (RF-008).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct HealthDashboardOutDTO {
    pub total_projects: i64,
    pub by_status: Vec<StatusTotalOutDTO>,
    pub by_team: Vec<TeamTotalOutDTO>,
    pub by_technology: Vec<TechnologyTotalOutDTO>,
}

impl HealthDashboardOutDTO {
    pub fn from_dashboard(dashboard: &HealthDashboard) -> Self {
        Self {
            total_projects: dashboard.total_projects,
            by_status: dashboard
                .by_status
                .iter()
                .map(|total| StatusTotalOutDTO {
                    status: total.status.as_str().to_string(),
                    total: total.total,
                })
                .collect(),
            by_team: dashboard
                .by_team
                .iter()
                .map(|total| TeamTotalOutDTO {
                    team_id: total.team_id.to_string(),
                    total: total.total,
                })
                .collect(),
            by_technology: dashboard
                .by_technology
                .iter()
                .map(|total| TechnologyTotalOutDTO {
                    tech_id: total.tech_id.to_string(),
                    total: total.total,
                })
                .collect(),
        }
    }
}

/// Resumo de equipe para listagem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TeamSummaryOutDTO {
    pub id: String,
    pub name: String,
    pub member_count: i64,
}

impl TeamSummaryOutDTO {
    pub fn from_summary(summary: &TeamSummary) -> Self {
        Self {
            id: summary.id.to_string(),
            name: summary.name.clone(),
            member_count: summary.member_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::domain::{
        Member, MemberEmail, MemberId, MemberName, MemberRole, OwnerId, Period, ProjectDescription,
        ProjectId, ProjectName, Team, TeamId, TeamName, TechCategory, TechId, TechTag, Technology,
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

    #[test]
    fn team_out_dto_maps_members() {
        let member = Member::create(
            MemberId::new_v4(),
            MemberName::try_new("Ana").unwrap(),
            MemberEmail::try_new("ana@example.com").unwrap(),
            MemberRole::Leader,
        );
        let mut team = Team::create(TeamId::new_v4(), TeamName::try_new("Core").unwrap());
        team.add_member(member).unwrap();

        let out = TeamOutDTO::from_team(&team);
        assert_eq!(out.name, "Core");
        assert_eq!(out.members.len(), 1);
        assert_eq!(out.members[0].email, "ana@example.com");
        assert_eq!(out.members[0].role, "Leader");
    }

    #[test]
    fn team_in_dto_defaults_members() {
        let dto: TeamInDTO = serde_json::from_str(r#"{"name":"Core"}"#).unwrap();
        assert!(dto.members.is_empty());
    }

    #[test]
    fn technology_out_dto_maps_fields() {
        let technology = Technology::create(
            TechId::new_v4(),
            TechTag::try_new("  Rust  ").unwrap(),
            Some(TechCategory::Language),
        );
        let out = TechnologyOutDTO::from_technology(&technology);
        assert_eq!(out.tag, "rust");
        assert_eq!(out.category.as_deref(), Some("Language"));
    }
}
