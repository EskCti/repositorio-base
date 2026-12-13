use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::TeamId;

use super::dto::ProjectOutDTO;
use super::project_not_found;

/// Desvincula uma equipe do projeto (idempotente).
pub struct UnlinkProjectTeamUseCase {
    projects: Arc<dyn ProjectRepository>,
}

impl UnlinkProjectTeamUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    pub async fn execute(&self, project_id: Uuid, team_id: Uuid) -> DomainResult<ProjectOutDTO> {
        let mut project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(project_not_found)?;

        project.unlink_team(TeamId::new(team_id))?;
        self.projects.save(&project).await?;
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
    async fn unlinks_idempotently() {
        let project = sample_project();
        let project_id = *project.id().as_uuid();
        let team_id = Uuid::new_v4();
        let projects = Arc::new(FakeProjectRepository::with_project(project));
        let use_case = UnlinkProjectTeamUseCase::new(project_repository(projects));

        let output = use_case.execute(project_id, team_id).await.unwrap();
        assert!(output.team_ids.is_empty());
        // Desvincular algo não vinculado não falha.
        let output = use_case.execute(project_id, team_id).await.unwrap();
        assert!(output.team_ids.is_empty());
    }

    #[tokio::test]
    async fn rejects_unknown_project() {
        let projects = Arc::new(FakeProjectRepository::new());
        let use_case = UnlinkProjectTeamUseCase::new(project_repository(projects));
        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "project not found"
        );
    }
}
