use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamRepository;

use super::dto::TeamOutDTO;
use super::team_not_found;

/// Leitura de uma equipe por id.
pub struct GetTeamUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl GetTeamUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(&self, team_id: Uuid) -> DomainResult<TeamOutDTO> {
        let team = self
            .teams
            .find_by_id(team_id)
            .await?
            .ok_or_else(team_not_found)?;
        Ok(TeamOutDTO::from_team(&team))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        sample_team, team_repository, FakeTeamRepository,
    };

    #[tokio::test]
    async fn returns_team_or_not_found() {
        let team = sample_team();
        let id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = GetTeamUseCase::new(team_repository(repo));

        let output = use_case.execute(id).await.unwrap();
        assert_eq!(output.name, "Sample Team");

        assert_eq!(
            use_case
                .execute(Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "team not found"
        );
    }
}
