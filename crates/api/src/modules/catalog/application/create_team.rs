use std::collections::HashSet;
use std::sync::Arc;

use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::TeamRepository;
use crate::modules::catalog::domain::{Team, TeamId, TeamName};

use super::dto::{TeamInDTO, TeamOutDTO};
use super::{accumulate, parse_member};

/// Criação de equipe, opcionalmente com membros iniciais.
pub struct CreateTeamUseCase {
    teams: Arc<dyn TeamRepository>,
}

impl CreateTeamUseCase {
    pub fn new(teams: Arc<dyn TeamRepository>) -> Self {
        Self { teams }
    }

    pub async fn execute(&self, input: TeamInDTO) -> DomainResult<TeamOutDTO> {
        let mut errors = DomainErrors::new();

        let name = accumulate(TeamName::try_new(&input.name), &mut errors);
        let mut members = Vec::new();
        for member_input in &input.members {
            match parse_member(member_input) {
                Ok(member) => members.push(member),
                Err(found) => errors.extend(found),
            }
        }

        // Acumula todas as duplicatas do payload (RN-008), não só a primeira.
        let mut seen = HashSet::new();
        for member in &members {
            if !seen.insert(member.email().as_str()) {
                errors.add(DomainError::validation(
                    "member email already exists in team",
                ));
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        let name = name.ok_or_else(|| DomainErrors::single("unexpected validation gap"))?;
        let mut team = Team::create(TeamId::new_v4(), name);
        for member in members {
            team.add_member(member)?;
        }

        self.teams.save(&team).await?;
        Ok(TeamOutDTO::from_team(&team))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{team_repository, FakeTeamRepository};

    fn member(email: &str, role: &str) -> super::super::dto::MemberInDTO {
        super::super::dto::MemberInDTO {
            name: "Ana".into(),
            email: email.into(),
            role: role.into(),
        }
    }

    #[tokio::test]
    async fn creates_team_with_members() {
        let repo = Arc::new(FakeTeamRepository::new());
        let use_case = CreateTeamUseCase::new(team_repository(repo.clone()));

        let output = use_case
            .execute(TeamInDTO {
                name: "Core".into(),
                members: vec![member("ana@example.com", "Developer")],
            })
            .await
            .unwrap();
        assert_eq!(output.name, "Core");
        assert_eq!(output.members.len(), 1);
        assert_eq!(repo.count(), 1);
    }

    #[tokio::test]
    async fn rejects_duplicate_member_email() {
        let repo = Arc::new(FakeTeamRepository::new());
        let use_case = CreateTeamUseCase::new(team_repository(repo));

        let errors = use_case
            .execute(TeamInDTO {
                name: "Core".into(),
                members: vec![
                    member("ana@example.com", "Developer"),
                    member("ANA@example.com", "Leader"),
                ],
            })
            .await
            .unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "member email already exists in team"
        );
    }

    #[tokio::test]
    async fn accumulates_member_and_name_errors() {
        let repo = Arc::new(FakeTeamRepository::new());
        let use_case = CreateTeamUseCase::new(team_repository(repo));

        let errors = use_case
            .execute(TeamInDTO {
                name: " ".into(),
                members: vec![member("bad", "manager")],
            })
            .await
            .unwrap_err();
        // name: blank + min (2) · email invalid (1) · role invalid (1)
        assert_eq!(errors.as_slice().len(), 4);
    }
}
