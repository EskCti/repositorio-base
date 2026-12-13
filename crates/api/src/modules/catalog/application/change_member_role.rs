use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamRepository;
use crate::modules::catalog::domain::{MemberId, MemberRole};

use super::dto::{MemberRoleInDTO, TeamOutDTO};
use super::team_not_found;

/// Altera o papel de um membro da equipe.
pub struct ChangeMemberRoleUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl ChangeMemberRoleUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(
        &self,
        team_id: Uuid,
        member_id: Uuid,
        input: MemberRoleInDTO,
    ) -> DomainResult<TeamOutDTO> {
        let role = MemberRole::parse(&input.role)?;
        let mut team = self
            .teams
            .find_by_id(team_id)
            .await?
            .ok_or_else(team_not_found)?;

        team.change_member_role(MemberId::new(member_id), role)?;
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
    async fn changes_member_role() {
        let (team, member_id) = sample_team_with_member();
        let team_id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = ChangeMemberRoleUseCase::new(team_repository(repo.clone()));

        let output = use_case
            .execute(
                team_id,
                member_id,
                MemberRoleInDTO {
                    role: "Leader".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(output.members[0].role, "Leader");
        assert_eq!(
            repo.get(team_id).unwrap().members()[0].role(),
            MemberRole::Leader
        );
    }

    #[tokio::test]
    async fn rejects_invalid_role_and_unknown_member() {
        let (team, _member_id) = sample_team_with_member();
        let team_id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = ChangeMemberRoleUseCase::new(team_repository(repo));

        assert!(use_case
            .execute(
                team_id,
                Uuid::new_v4(),
                MemberRoleInDTO {
                    role: "boss".into()
                }
            )
            .await
            .is_err());

        let errors = use_case
            .execute(
                team_id,
                Uuid::new_v4(),
                MemberRoleInDTO {
                    role: "Leader".into(),
                },
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "member not found");
    }
}
