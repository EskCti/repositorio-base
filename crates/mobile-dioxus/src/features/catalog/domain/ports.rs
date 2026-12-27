use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::entities::{HealthDashboard, Project, ProjectPage};
use super::value_objects::ProjectDraft;

#[async_trait]
pub trait HealthGateway: Send + Sync {
    async fn health_dashboard(&self) -> DomainResult<HealthDashboard>;
}

#[async_trait]
pub trait ProjectGateway: Send + Sync {
    async fn list_projects(
        &self,
        status: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<ProjectPage>;

    async fn load_project(&self, id: &str) -> DomainResult<Project>;

    async fn create_project(&self, draft: &ProjectDraft) -> DomainResult<Project>;

    async fn update_project(
        &self,
        id: &str,
        draft: &ProjectDraft,
        status_change: Option<&str>,
    ) -> DomainResult<Project>;
}
