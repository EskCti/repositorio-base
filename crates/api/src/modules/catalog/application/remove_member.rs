use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamRepository;
use crate::modules::catalog::domain::MemberId;

use super::dto::TeamOutDTO;
use super::team_not_found;

/// Remove um membro da equipe (idempotente).
pub struct RemoveMemberUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl RemoveMemberUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(&self, team_id: Uuid, member_id: Uuid) -> DomainResult<TeamOutDTO> {
        let mut team = self
            .teams
            .find_by_id(team_id)
            .await?
            .ok_or_else(team_not_found)?;

        team.remove_member(MemberId::new(member_id));
        self.teams.save(&team).await?;
        Ok(TeamOutDTO::from_team(&team))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        sample_team_with_member, team_repository, FakeTeamRepository,
    };

    #[tokio::test]
    async fn removes_member_idempotently() {
        let (team, member_id) = sample_team_with_member();
        let team_id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = RemoveMemberUseCase::new(team_repository(repo.clone()));

        let output = use_case.execute(team_id, member_id).await.unwrap();
        assert!(output.members.is_empty());

        // Remover de novo não falha.
        let output = use_case.execute(team_id, member_id).await.unwrap();
        assert!(output.members.is_empty());
    }

    #[tokio::test]
    async fn rejects_unknown_team() {
        let repo = Arc::new(FakeTeamRepository::new());
        let use_case = RemoveMemberUseCase::new(team_repository(repo));
        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "team not found"
        );
    }
}
