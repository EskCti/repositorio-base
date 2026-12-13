use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::ProjectArchived;

use super::dto::ProjectOutDTO;
use super::project_not_found;

/// Arquivamento de projeto (RN-001), publicando (sem bus) o evento de domínio.
pub struct ArchiveProjectUseCase {
    projects: Arc<dyn ProjectRepository>,
}

impl ArchiveProjectUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    pub async fn execute(&self, id: Uuid) -> DomainResult<ProjectOutDTO> {
        let mut project = self
            .projects
            .find_by_id(id)
            .await?
            .ok_or_else(project_not_found)?;

        project.archive()?;
        self.projects.save(&project).await?;

        let archived_at = project
            .archived_at()
            .expect("archive always sets a timestamp");
        let event = ProjectArchived::new(*project.id(), archived_at);
        tracing::info!(project_id = %event.project_id, "project archived");

        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, sample_project, FakeProjectRepository,
    };
    use crate::modules::catalog::domain::ProjectStatus;

    fn completed_project() -> crate::modules::catalog::domain::Project {
        let mut project = sample_project();
        project.change_status(ProjectStatus::InProgress).unwrap();
        project.change_status(ProjectStatus::Completed).unwrap();
        project
    }

    #[tokio::test]
    async fn archives_completed_project() {
        let project = completed_project();
        let id = *project.id().as_uuid();
        let repo = Arc::new(FakeProjectRepository::with_project(project));
        let use_case = ArchiveProjectUseCase::new(project_repository(repo.clone()));

        let output = use_case.execute(id).await.unwrap();
        assert_eq!(output.status, "Archived");
        assert!(output.archived_at.is_some());
        assert!(repo.get(id).unwrap().is_archived());
    }

    #[tokio::test]
    async fn rejects_archiving_non_terminal_project() {
        let project = sample_project();
        let id = *project.id().as_uuid();
        let repo = Arc::new(FakeProjectRepository::with_project(project));
        let use_case = ArchiveProjectUseCase::new(project_repository(repo));

        let errors = use_case.execute(id).await.unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "only completed or cancelled projects can be archived"
        );
    }

    #[tokio::test]
    async fn rejects_missing_project() {
        let repo = Arc::new(FakeProjectRepository::new());
        let use_case = ArchiveProjectUseCase::new(project_repository(repo));

        let errors = use_case.execute(Uuid::new_v4()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "project not found");
    }
}
