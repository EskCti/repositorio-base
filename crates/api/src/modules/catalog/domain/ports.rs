use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::project::Project;
use super::team::Team;
use super::technology::Technology;
use super::value_objects::TechTag;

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
