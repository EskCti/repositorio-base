//! Enumerações e DTOs espelho do contrato HTTP do Catalog.
//!
//! Nenhuma regra de negócio (RN-001..RN-009) é decidida aqui; o backend é a
//! fonte de verdade. Apenas normalização leve de enums e rótulos de UI.

use serde::{Deserialize, Serialize};

/// Status do projeto (DEC-011). Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectStatus {
    #[default]
    Planned,
    InProgress,
    Completed,
    Cancelled,
    Archived,
}

impl ProjectStatus {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "inprogress" => Self::InProgress,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            "archived" => Self::Archived,
            _ => Self::Planned,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::InProgress => "InProgress",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
            Self::Archived => "Archived",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Planned => "Planejado",
            Self::InProgress => "Em andamento",
            Self::Completed => "Concluído",
            Self::Cancelled => "Cancelado",
            Self::Archived => "Arquivado",
        }
    }

    /// Botão "Arquivar" só para Completed/Cancelled (RN-001).
    pub fn can_archive(&self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled)
    }

    pub fn all() -> [ProjectStatus; 5] {
        [
            Self::Planned,
            Self::InProgress,
            Self::Completed,
            Self::Cancelled,
            Self::Archived,
        ]
    }
}

/// Papel do membro. Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemberRole {
    Leader,
    Developer,
    Qa,
    ProductOwner,
    Designer,
    #[default]
    Other,
}

impl MemberRole {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "leader" => Self::Leader,
            "developer" => Self::Developer,
            "qa" => Self::Qa,
            "productowner" => Self::ProductOwner,
            "designer" => Self::Designer,
            _ => Self::Other,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Leader => "Leader",
            Self::Developer => "Developer",
            Self::Qa => "QA",
            Self::ProductOwner => "ProductOwner",
            Self::Designer => "Designer",
            Self::Other => "Other",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Leader => "Líder",
            Self::Developer => "Desenvolvedor",
            Self::Qa => "QA",
            Self::ProductOwner => "Product Owner",
            Self::Designer => "Designer",
            Self::Other => "Outro",
        }
    }

    pub fn all() -> [MemberRole; 6] {
        [
            Self::Leader,
            Self::Developer,
            Self::Qa,
            Self::ProductOwner,
            Self::Designer,
            Self::Other,
        ]
    }
}

/// Categoria de tecnologia. Espelha o backend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechCategory {
    Language,
    Framework,
    Database,
    Cloud,
    Tool,
    #[default]
    Other,
}

impl TechCategory {
    pub fn parse(raw: &str) -> Self {
        match raw
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-', ' '], "")
            .as_str()
        {
            "language" => Self::Language,
            "framework" => Self::Framework,
            "database" => Self::Database,
            "cloud" => Self::Cloud,
            "tool" => Self::Tool,
            _ => Self::Other,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Language => "Language",
            Self::Framework => "Framework",
            Self::Database => "Database",
            Self::Cloud => "Cloud",
            Self::Tool => "Tool",
            Self::Other => "Other",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Language => "Linguagem",
            Self::Framework => "Framework",
            Self::Database => "Banco de dados",
            Self::Cloud => "Cloud",
            Self::Tool => "Ferramenta",
            Self::Other => "Outra",
        }
    }

    pub fn all() -> [TechCategory; 6] {
        [
            Self::Language,
            Self::Framework,
            Self::Database,
            Self::Cloud,
            Self::Tool,
            Self::Other,
        ]
    }
}

/// Projeto retornado pela API (`ProjectOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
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

impl Project {
    pub fn status_enum(&self) -> ProjectStatus {
        ProjectStatus::parse(&self.status)
    }
}

/// Página de projetos (`GET /api/projects`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPage {
    pub items: Vec<Project>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Membro de equipe (`MemberOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
}

impl TeamMember {
    pub fn role_enum(&self) -> MemberRole {
        MemberRole::parse(&self.role)
    }
}

/// Equipe (`TeamOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub members: Vec<TeamMember>,
}

/// Resumo de equipe (`GET /api/teams`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamSummary {
    pub id: String,
    pub name: String,
    pub member_count: i64,
}

/// Tecnologia (`TechnologyOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Technology {
    pub id: String,
    pub tag: String,
    #[serde(default)]
    pub category: Option<String>,
}

impl Technology {
    pub fn category_enum(&self) -> Option<TechCategory> {
        self.category.as_deref().map(TechCategory::parse)
    }
}

/// Total por status no dashboard.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthStatusTotal {
    pub status: String,
    pub total: i64,
}

/// Total por equipe no dashboard.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthTeamTotal {
    pub team_id: String,
    pub total: i64,
}

/// Total por tecnologia no dashboard.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthTechTotal {
    pub tech_id: String,
    pub total: i64,
}

/// Dashboard de saúde (`GET /api/health-dashboard`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthDashboard {
    pub total_projects: i64,
    #[serde(default)]
    pub by_status: Vec<HealthStatusTotal>,
    #[serde(default)]
    pub by_team: Vec<HealthTeamTotal>,
    #[serde(default)]
    pub by_technology: Vec<HealthTechTotal>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_status_parse_labels_and_archive_rule() {
        assert_eq!(
            ProjectStatus::parse("in_progress"),
            ProjectStatus::InProgress
        );
        assert_eq!(ProjectStatus::parse("Cancelled"), ProjectStatus::Cancelled);
        assert_eq!(ProjectStatus::parse("unknown"), ProjectStatus::Planned);
        assert_eq!(ProjectStatus::Completed.label(), "Concluído");
        assert!(ProjectStatus::Completed.can_archive());
        assert!(ProjectStatus::Cancelled.can_archive());
        assert!(!ProjectStatus::InProgress.can_archive());
    }

    #[test]
    fn member_role_and_category_parse() {
        assert_eq!(MemberRole::parse("product owner"), MemberRole::ProductOwner);
        assert_eq!(MemberRole::parse("qa"), MemberRole::Qa);
        assert_eq!(MemberRole::Qa.as_str(), "QA");
        assert_eq!(TechCategory::parse("database"), TechCategory::Database);
        assert_eq!(TechCategory::Other.label(), "Outra");
    }

    #[test]
    fn deserializes_project_page_and_dashboard() {
        let page: ProjectPage = serde_json::from_str(
            r#"{"items":[{"id":"1","name":"A","description":"","status":"Planned","start":null,"end":null,"owner_id":"o","archived_at":null,"team_ids":[],"tech_ids":[]}],"page":1,"per_page":20,"total":1}"#,
        )
        .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].status_enum(), ProjectStatus::Planned);

        let dashboard: HealthDashboard = serde_json::from_str(
            r#"{"total_projects":2,"by_status":[{"status":"Planned","total":2}],"by_team":[],"by_technology":[]}"#,
        )
        .unwrap();
        assert_eq!(dashboard.total_projects, 2);
        assert_eq!(dashboard.by_status[0].total, 2);
    }
}
