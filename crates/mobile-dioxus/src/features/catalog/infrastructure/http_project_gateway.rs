use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::application::dto::{
    ProjectInDTO, ProjectOutDTO, ProjectPageOutDTO, ProjectUpdateInDTO,
};
use super::super::domain::{Project, ProjectDraft, ProjectGateway, ProjectPage};
use crate::services::api_client::ApiClient;

/// Adapter HTTP do catálogo de projetos (todos os endpoints com Bearer).
pub struct HttpProjectGateway {
    client: ApiClient,
}

impl HttpProjectGateway {
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl ProjectGateway for HttpProjectGateway {
    async fn list_projects(
        &self,
        status: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<ProjectPage> {
        let mut query = vec![
            ("page", page.to_string()),
            ("per_page", per_page.to_string()),
        ];
        if let Some(status) = status {
            query.push(("status", status.to_string()));
        }
        let response: ProjectPageOutDTO = self
            .client
            .get_authenticated_query("/api/projects", &query)
            .await
            .map_err(DomainErrors::from)?;
        Ok(ProjectPage::from(&response))
    }

    async fn load_project(&self, id: &str) -> DomainResult<Project> {
        let path = format!("/api/projects/{}", id.trim());
        let response: ProjectOutDTO = self
            .client
            .get_authenticated(&path)
            .await
            .map_err(DomainErrors::from)?;
        Ok(Project::from(&response))
    }

    async fn create_project(&self, draft: &ProjectDraft) -> DomainResult<Project> {
        let body = ProjectInDTO::from(draft);
        let response: ProjectOutDTO = self
            .client
            .post_authenticated("/api/projects", &body)
            .await
            .map_err(DomainErrors::from)?;
        Ok(Project::from(&response))
    }

    async fn update_project(
        &self,
        id: &str,
        draft: &ProjectDraft,
        status_change: Option<&str>,
    ) -> DomainResult<Project> {
        let path = format!("/api/projects/{}", id.trim());
        let body = ProjectUpdateInDTO::from_draft(draft, status_change);
        let response: ProjectOutDTO = self
            .client
            .put_authenticated(&path, &body)
            .await
            .map_err(DomainErrors::from)?;
        Ok(Project::from(&response))
    }
}
