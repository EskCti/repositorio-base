use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::project::Project;
use super::team::Team;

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
