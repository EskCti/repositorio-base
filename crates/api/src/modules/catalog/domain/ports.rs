use async_trait::async_trait;
use chrono::NaiveDate;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::project::Project;
use super::team::Team;
use super::technology::Technology;
use super::value_objects::{ProjectStatus, TeamId, TechId, TechTag};

/// Porta de persistência do aggregate `Project`.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn save(&self, project: &Project) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
    async fn exists(&self, id: Uuid) -> DomainResult<bool>;
}

/// Porta de persistência do aggregate `Team` (com membros internos).
#[async_trait]
pub trait TeamRepository: Send + Sync {
    async fn save(&self, team: &Team) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Team>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
    async fn exists(&self, id: Uuid) -> DomainResult<bool>;
}

/// Porta de persistência do catálogo global de tecnologias (DEC-016).
#[async_trait]
pub trait TechnologyRepository: Send + Sync {
    async fn save(&self, technology: &Technology) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Technology>>;
    async fn find_by_tag(&self, tag: &TechTag) -> DomainResult<Option<Technology>>;
    async fn list(&self) -> DomainResult<Vec<Technology>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}

/// Porta publicada pelo Catalog para validação de referências por ID
/// (DEC-013). Outros BCs consultam existência sem acessar o aggregate `Project`.
#[async_trait]
pub trait ProjectLookupPort: Send + Sync {
    async fn project_exists(&self, id: Uuid) -> DomainResult<bool>;
}

/// Página genérica de leitura (CQRS) do Catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: u32, per_page: u32, total: i64) -> Self {
        Self {
            items,
            page,
            per_page,
            total,
        }
    }
}

/// Filtros da listagem de projetos (RF-007).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectFilter {
    pub status: Option<ProjectStatus>,
    pub team_id: Option<TeamId>,
    pub tech_id: Option<TechId>,
}

/// Projeção de leitura de projeto (não expõe o aggregate completo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSummary {
    pub id: Uuid,
    pub name: String,
    pub status: ProjectStatus,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub owner_id: Uuid,
    pub team_ids: Vec<Uuid>,
    pub tech_ids: Vec<Uuid>,
}

/// Porta de leitura (CQRS) da listagem de projetos.
#[async_trait]
pub trait ProjectReadRepository: Send + Sync {
    async fn list(
        &self,
        filter: &ProjectFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ProjectSummary>>;
}

/// Total de projetos por status (RF-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusTotal {
    pub status: ProjectStatus,
    pub total: i64,
}

/// Total de projetos por equipe (RF-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTotal {
    pub team_id: Uuid,
    pub total: i64,
}

/// Total de projetos por tecnologia (RF-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TechnologyTotal {
    pub tech_id: Uuid,
    pub total: i64,
}

/// Agregações do dashboard de saúde do portfólio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HealthDashboard {
    pub total_projects: i64,
    pub by_status: Vec<StatusTotal>,
    pub by_team: Vec<TeamTotal>,
    pub by_technology: Vec<TechnologyTotal>,
}

/// Porta de leitura das agregações do dashboard (RF-008).
#[async_trait]
pub trait HealthReadRepository: Send + Sync {
    async fn dashboard(&self) -> DomainResult<HealthDashboard>;
}

/// Resumo de equipe para listagem (RF-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSummary {
    pub id: Uuid,
    pub name: String,
    pub member_count: i64,
}

/// Porta de leitura da listagem de equipes.
#[async_trait]
pub trait TeamReadRepository: Send + Sync {
    async fn list(&self) -> DomainResult<Vec<TeamSummary>>;
}
