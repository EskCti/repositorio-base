//! Porta que isola a aplicação do transporte HTTP do Catalog.
//!
//! Implementação real em `infrastructure::http_api` (server fns + reqwest);
//! testes injetam fakes. Todos os métodos preservam a lista completa de erros
//! (RN-008) via `DomainResult`.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::catalog::domain::{
    HealthDashboard, Project, ProjectEditForm, ProjectFilter, ProjectForm, ProjectPage, Team,
    TeamForm, TeamSummary, Technology, TechnologyForm,
};

#[async_trait]
pub trait ICatalogApi: Send + Sync {
    // Projetos
    async fn list_projects(&self, token: &str, filter: ProjectFilter) -> DomainResult<ProjectPage>;
    async fn create_project(&self, token: &str, form: ProjectForm) -> DomainResult<Project>;
    async fn update_project(
        &self,
        token: &str,
        id: &str,
        form: ProjectEditForm,
    ) -> DomainResult<Project>;
    async fn archive_project(&self, token: &str, id: &str) -> DomainResult<Project>;

    // Equipes
    async fn list_teams(&self, token: &str) -> DomainResult<Vec<TeamSummary>>;
    async fn get_team(&self, token: &str, id: &str) -> DomainResult<Team>;
    async fn create_team(&self, token: &str, form: TeamForm) -> DomainResult<Team>;
    async fn update_team(&self, token: &str, id: &str, name: &str) -> DomainResult<Team>;

    // Tecnologias
    async fn list_technologies(&self, token: &str) -> DomainResult<Vec<Technology>>;
    async fn create_technology(
        &self,
        token: &str,
        form: TechnologyForm,
    ) -> DomainResult<Technology>;

    // Dashboard
    async fn dashboard(&self, token: &str) -> DomainResult<HealthDashboard>;
}
