use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamRepository;

use super::dto::{MemberInDTO, TeamOutDTO};
use super::{parse_member, team_not_found};

/// Adiciona um membro a uma equipe (dedupe por e-mail — RN-004/DEC-012).
pub struct AddMemberUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl AddMemberUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(&self, team_id: Uuid, input: MemberInDTO) -> DomainResult<TeamOutDTO> {
        let member = parse_member(&input)?;
        let mut team = self
            .teams
            .find_by_id(team_id)
            .await?
            .ok_or_else(team_not_found)?;

        team.add_member(member)?;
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

    fn member(email: &str) -> MemberInDTO {
        MemberInDTO {
            name: "Ana".into(),
            email: email.into(),
            role: "Developer".into(),
        }
    }

    #[tokio::test]
    async fn adds_member() {
        let team = sample_team();
        let id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = AddMemberUseCase::new(team_repository(repo.clone()));

        let output = use_case
            .execute(id, member("ana@example.com"))
            .await
            .unwrap();
        assert_eq!(output.members.len(), 1);
        assert_eq!(repo.get(id).unwrap().members().len(), 1);
    }

    #[tokio::test]
    async fn rejects_duplicate_and_missing_team() {
        let team = sample_team();
        let id = *team.id().as_uuid();
        let repo = Arc::new(FakeTeamRepository::with_team(team));
        let use_case = AddMemberUseCase::new(team_repository(repo));

        use_case
            .execute(id, member("ana@example.com"))
            .await
            .unwrap();
        assert!(use_case
            .execute(id, member("ANA@example.com"))
            .await
            .is_err());

        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), member("bob@example.com"))
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "team not found"
        );
    }
}
