use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::{ProjectRepository, TeamRepository};
use crate::modules::catalog::domain::TeamId;

use super::dto::ProjectOutDTO;
use super::{project_not_found, team_not_found};

/// Vincula um projeto a uma equipe de forma idempotente (US-024).
pub struct LinkProjectTeamUseCase {
    projects: Arc<dyn ProjectRepository>,
    teams: Arc<dyn TeamRepository>,
}

impl LinkProjectTeamUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>, teams: Arc<dyn TeamRepository>) -> Self {
        Self { projects, teams }
    }

    pub async fn execute(&self, project_id: Uuid, team_id: Uuid) -> DomainResult<ProjectOutDTO> {
        let mut project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(project_not_found)?;

        if !self.teams.exists(team_id).await? {
            return Err(team_not_found());
        }

        project.link_team(TeamId::new(team_id))?;
        self.projects.save(&project).await?;
        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, sample_project, sample_team, team_repository, FakeProjectRepository,
        FakeTeamRepository,
    };

    #[tokio::test]
    async fn links_team_idempotently() {
        let project = sample_project();
        let project_id = *project.id().as_uuid();
        let team = sample_team();
        let team_id = *team.id().as_uuid();

        let projects = Arc::new(FakeProjectRepository::with_project(project));
        let teams = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = LinkProjectTeamUseCase::new(
            project_repository(projects.clone()),
            team_repository(teams),
        );

        let first = use_case.execute(project_id, team_id).await.unwrap();
        assert_eq!(first.team_ids.len(), 1);
        let second = use_case.execute(project_id, team_id).await.unwrap();
        assert_eq!(second.team_ids.len(), 1);
    }

    #[tokio::test]
    async fn rejects_unknown_project_or_team() {
        let project = sample_project();
        let project_id = *project.id().as_uuid();
        let team = sample_team();
        let team_id = *team.id().as_uuid();

        let projects = Arc::new(FakeProjectRepository::with_project(project));
        let teams = Arc::new(FakeTeamRepository::with_team(team));
        let use_case =
            LinkProjectTeamUseCase::new(project_repository(projects), team_repository(teams));

        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), team_id)
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "project not found"
        );
        assert_eq!(
            use_case
                .execute(project_id, Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "team not found"
        );
    }
}
