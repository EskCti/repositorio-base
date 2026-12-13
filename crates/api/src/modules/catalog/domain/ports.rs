use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::project::Project;

/// Porta de persistência do aggregate `Project`.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn save(&self, project: &Project) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
    async fn exists(&self, id: Uuid) -> DomainResult<bool>;
}
