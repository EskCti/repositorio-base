use super::value_objects::is_archived_status;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HealthDashboard {
    pub total_projects: i64,
    pub by_status: Vec<StatusTotal>,
    pub by_team: Vec<TeamTotal>,
    pub by_technology: Vec<TechTotal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusTotal {
    pub status: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTotal {
    pub team_id: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TechTotal {
    pub tech_id: String,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub status: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub owner_id: String,
    pub team_ids: Vec<String>,
    pub tech_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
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

impl Project {
    pub fn is_archived(&self) -> bool {
        is_archived_status(&self.status)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPage {
    pub items: Vec<ProjectSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_archived_detection() {
        let mut project = Project {
            id: "p1".into(),
            name: "Atlas".into(),
            description: "d".into(),
            status: "Planned".into(),
            start: None,
            end: None,
            owner_id: "u1".into(),
            archived_at: None,
            team_ids: vec![],
            tech_ids: vec![],
        };
        assert!(!project.is_archived());
        project.status = "archived".into();
        assert!(project.is_archived());
    }
}
