//! Casos de uso de apresentação do Catalog (orquestram a porta HTTP).

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::catalog::application::ports::ICatalogApi;
use crate::features::catalog::domain::{
    HealthDashboard, Project, ProjectEditForm, ProjectFilter, ProjectForm, ProjectPage, Team,
    TeamForm, TeamSummary, Technology, TechnologyForm,
};

macro_rules! api_use_case {
    ($name:ident, $method:ident) => {
        pub struct $name {
            api: Arc<dyn ICatalogApi>,
        }

        impl $name {
            pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
                Self { api }
            }
        }
    };
}

api_use_case!(ListProjectsUseCase, list_projects);
api_use_case!(CreateProjectUseCase, create_project);

impl ListProjectsUseCase {
    pub async fn execute(&self, token: &str, filter: ProjectFilter) -> DomainResult<ProjectPage> {
        self.api.list_projects(token, filter).await
    }
}

impl CreateProjectUseCase {
    pub async fn execute(&self, token: &str, form: ProjectForm) -> DomainResult<Project> {
        self.api.create_project(token, form).await
    }
}

pub struct UpdateProjectUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl UpdateProjectUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        id: &str,
        form: ProjectEditForm,
    ) -> DomainResult<Project> {
        self.api.update_project(token, id, form).await
    }
}

pub struct ArchiveProjectUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl ArchiveProjectUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<Project> {
        self.api.archive_project(token, id).await
    }
}

pub struct ListTeamsUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl ListTeamsUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str) -> DomainResult<Vec<TeamSummary>> {
        self.api.list_teams(token).await
    }
}

pub struct GetTeamUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl GetTeamUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<Team> {
        self.api.get_team(token, id).await
    }
}

pub struct CreateTeamUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl CreateTeamUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: TeamForm) -> DomainResult<Team> {
        self.api.create_team(token, form).await
    }
}

pub struct UpdateTeamUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl UpdateTeamUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str, name: &str) -> DomainResult<Team> {
        self.api.update_team(token, id, name).await
    }
}

pub struct ListTechnologiesUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl ListTechnologiesUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str) -> DomainResult<Vec<Technology>> {
        self.api.list_technologies(token).await
    }
}

pub struct CreateTechnologyUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl CreateTechnologyUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: TechnologyForm) -> DomainResult<Technology> {
        self.api.create_technology(token, form).await
    }
}

pub struct GetHealthDashboardUseCase {
    api: Arc<dyn ICatalogApi>,
}

impl GetHealthDashboardUseCase {
    pub fn new(api: Arc<dyn ICatalogApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str) -> DomainResult<HealthDashboard> {
        self.api.dashboard(token).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::catalog::domain::{
        HealthDashboard, HealthStatusTotal, Project, ProjectStatus, TeamSummary,
    };

    fn sample_project() -> Project {
        Project {
            id: "p-1".into(),
            name: "Atlas".into(),
            status: "Completed".into(),
            owner_id: "u-1".into(),
            ..Project::default()
        }
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("nome inválido"),
            DomainError::validation("dono inválido"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|e| e.message().to_string())
            .collect()
    }

    struct FakeCatalogApi {
        ok: bool,
    }

    #[async_trait]
    impl ICatalogApi for FakeCatalogApi {
        async fn list_projects(
            &self,
            _token: &str,
            filter: ProjectFilter,
        ) -> DomainResult<ProjectPage> {
            if self.ok {
                Ok(ProjectPage {
                    items: vec![sample_project()],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn create_project(&self, _token: &str, _form: ProjectForm) -> DomainResult<Project> {
            if self.ok {
                Ok(sample_project())
            } else {
                Err(two_errors())
            }
        }

        async fn update_project(
            &self,
            _token: &str,
            _id: &str,
            _form: ProjectEditForm,
        ) -> DomainResult<Project> {
            if self.ok {
                Ok(sample_project())
            } else {
                Err(two_errors())
            }
        }

        async fn archive_project(&self, _token: &str, _id: &str) -> DomainResult<Project> {
            if self.ok {
                Ok(sample_project())
            } else {
                Err(two_errors())
            }
        }

        async fn list_teams(&self, _token: &str) -> DomainResult<Vec<TeamSummary>> {
            if self.ok {
                Ok(vec![TeamSummary {
                    id: "t-1".into(),
                    name: "Core".into(),
                    member_count: 2,
                }])
            } else {
                Err(two_errors())
            }
        }

        async fn get_team(&self, _token: &str, _id: &str) -> DomainResult<Team> {
            if self.ok {
                Ok(Team {
                    id: "t-1".into(),
                    name: "Core".into(),
                    members: Vec::new(),
                })
            } else {
                Err(two_errors())
            }
        }

        async fn create_team(&self, _token: &str, _form: TeamForm) -> DomainResult<Team> {
            if self.ok {
                Ok(Team {
                    id: "t-1".into(),
                    name: "Core".into(),
                    members: Vec::new(),
                })
            } else {
                Err(two_errors())
            }
        }

        async fn update_team(&self, _token: &str, _id: &str, name: &str) -> DomainResult<Team> {
            if self.ok {
                Ok(Team {
                    id: "t-1".into(),
                    name: name.to_string(),
                    members: Vec::new(),
                })
            } else {
                Err(two_errors())
            }
        }

        async fn list_technologies(&self, _token: &str) -> DomainResult<Vec<Technology>> {
            if self.ok {
                Ok(vec![Technology {
                    id: "x-1".into(),
                    tag: "rust".into(),
                    category: Some("Language".into()),
                }])
            } else {
                Err(two_errors())
            }
        }

        async fn create_technology(
            &self,
            _token: &str,
            form: TechnologyForm,
        ) -> DomainResult<Technology> {
            if self.ok {
                Ok(Technology {
                    id: "x-1".into(),
                    tag: form.tag.to_lowercase(),
                    category: None,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn dashboard(&self, _token: &str) -> DomainResult<HealthDashboard> {
            if self.ok {
                Ok(HealthDashboard {
                    total_projects: 1,
                    by_status: vec![HealthStatusTotal {
                        status: "Completed".into(),
                        total: 1,
                    }],
                    by_team: Vec::new(),
                    by_technology: Vec::new(),
                })
            } else {
                Err(two_errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn ICatalogApi> {
        Arc::new(FakeCatalogApi { ok })
    }

    #[tokio::test]
    async fn list_projects_success_and_error() {
        let page = ListProjectsUseCase::new(api(true))
            .execute(
                "jwt",
                ProjectFilter {
                    page: 2,
                    per_page: 10,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.items[0].status_enum(), ProjectStatus::Completed);

        let errors = ListProjectsUseCase::new(api(false))
            .execute("jwt", ProjectFilter::default())
            .await
            .unwrap_err();
        assert_eq!(messages(errors), vec!["nome inválido", "dono inválido"]);
    }

    #[tokio::test]
    async fn archive_project_success_and_error() {
        let project = ArchiveProjectUseCase::new(api(true))
            .execute("jwt", "p-1")
            .await
            .unwrap();
        assert_eq!(project.id, "p-1");

        assert_eq!(
            messages(
                ArchiveProjectUseCase::new(api(false))
                    .execute("jwt", "p-1")
                    .await
                    .unwrap_err()
            ),
            vec!["nome inválido", "dono inválido"]
        );
    }

    #[tokio::test]
    async fn dashboard_success_and_error() {
        let dashboard = GetHealthDashboardUseCase::new(api(true))
            .execute("jwt")
            .await
            .unwrap();
        assert_eq!(dashboard.total_projects, 1);
        assert_eq!(dashboard.by_status[0].total, 1);

        assert!(GetHealthDashboardUseCase::new(api(false))
            .execute("jwt")
            .await
            .is_err());
    }

    #[tokio::test]
    async fn remaining_use_cases_success_and_error() {
        assert_eq!(
            UpdateProjectUseCase::new(api(true))
                .execute("jwt", "p-1", ProjectEditForm::default())
                .await
                .unwrap()
                .id,
            "p-1"
        );
        assert_eq!(
            GetTeamUseCase::new(api(true))
                .execute("jwt", "t-1")
                .await
                .unwrap()
                .name,
            "Core"
        );
        assert_eq!(
            CreateTeamUseCase::new(api(true))
                .execute("jwt", TeamForm::default())
                .await
                .unwrap()
                .name,
            "Core"
        );
        assert_eq!(
            UpdateTeamUseCase::new(api(true))
                .execute("jwt", "t-1", "Platform")
                .await
                .unwrap()
                .name,
            "Platform"
        );
        assert_eq!(
            ListTechnologiesUseCase::new(api(true))
                .execute("jwt")
                .await
                .unwrap()
                .len(),
            1
        );

        assert!(ListTeamsUseCase::new(api(false))
            .execute("jwt")
            .await
            .is_err());
        assert!(CreateProjectUseCase::new(api(false))
            .execute("jwt", ProjectForm::default())
            .await
            .is_err());
        assert!(CreateTechnologyUseCase::new(api(false))
            .execute("jwt", TechnologyForm::default())
            .await
            .is_err());
        assert!(ListTechnologiesUseCase::new(api(false))
            .execute("jwt")
            .await
            .is_err());
    }

    #[tokio::test]
    async fn create_operations_success() {
        assert_eq!(
            CreateProjectUseCase::new(api(true))
                .execute("jwt", ProjectForm::default())
                .await
                .unwrap()
                .name,
            "Atlas"
        );
        assert_eq!(
            ListTeamsUseCase::new(api(true))
                .execute("jwt")
                .await
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            CreateTechnologyUseCase::new(api(true))
                .execute(
                    "jwt",
                    TechnologyForm {
                        tag: "Rust".into(),
                        category: String::new()
                    }
                )
                .await
                .unwrap()
                .tag,
            "rust"
        );
    }
}
