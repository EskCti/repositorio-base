use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::ProjectRepository;

use super::dto::ProjectOutDTO;
use super::project_not_found;

/// Leitura de um projeto por id (detalhe/edição).
pub struct GetProjectUseCase {
    projects: Arc<dyn ProjectRepository>,
}

impl GetProjectUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    pub async fn execute(&self, project_id: Uuid) -> DomainResult<ProjectOutDTO> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(project_not_found)?;
        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, sample_project, FakeProjectRepository,
    };

    #[tokio::test]
    async fn returns_project_or_not_found() {
        let project = sample_project();
        let id = *project.id().as_uuid();
        let repo = Arc::new(FakeProjectRepository::with_project(project));
        let use_case = GetProjectUseCase::new(project_repository(repo));

        let output = use_case.execute(id).await.unwrap();
        assert_eq!(output.name, "Sample Project");
        assert_eq!(output.description, "sample");
        assert_eq!(output.status, "Planned");
        assert!(output.start.is_some());
        assert!(output.end.is_some());

        assert_eq!(
            use_case
                .execute(Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "project not found"
        );
    }
}
