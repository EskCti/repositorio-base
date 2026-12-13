use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamRepository;
use crate::modules::catalog::domain::TeamName;

use super::dto::{TeamOutDTO, TeamUpdateInDTO};
use super::team_not_found;

/// Edita o nome da equipe.
pub struct UpdateTeamUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl UpdateTeamUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(&self, team_id: Uuid, input: TeamUpdateInDTO) -> DomainResult<TeamOutDTO> {
        let name = TeamName::try_new(&input.name)?;
        let mut team = self
            .teams
            .find_by_id(team_id)
            .await?
            .ok_or_else(team_not_found)?;

        team.rename(name);
        self.teams.save(&team).await?;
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
    async fn renames_team() {
        let team = sample_team();
        let id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = UpdateTeamUseCase::new(team_repository(repo.clone()));

        let output = use_case
            .execute(
                id,
                TeamUpdateInDTO {
                    name: "Platform".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(output.name, "Platform");
        assert_eq!(repo.get(id).unwrap().name().as_str(), "Platform");
    }

    #[tokio::test]
    async fn rejects_invalid_name_and_missing_team() {
        let team = sample_team();
        let id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = UpdateTeamUseCase::new(team_repository(repo));

        assert!(use_case
            .execute(id, TeamUpdateInDTO { name: " ".into() })
            .await
            .is_err());

        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), TeamUpdateInDTO { name: "Ok".into() })
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "team not found"
        );
    }
}
