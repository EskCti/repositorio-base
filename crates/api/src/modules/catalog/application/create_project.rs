use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::{
    OwnerId, Project, ProjectDescription, ProjectId, ProjectName,
};
use crate::modules::identity::domain::ports::UserDirectoryPort;

use super::dto::{ProjectInDTO, ProjectOutDTO};
use super::{accumulate, owner_not_found, parse_period, parse_team_ids, parse_tech_ids};

/// Criação de projeto com validação síncrona do owner (RN-002/DEC-013).
pub struct CreateProjectUseCase {
    projects: Arc<dyn ProjectRepository>,
    users: Arc<dyn UserDirectoryPort>,
}

impl CreateProjectUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>, users: Arc<dyn UserDirectoryPort>) -> Self {
        Self { projects, users }
    }

    pub async fn execute(&self, input: ProjectInDTO) -> DomainResult<ProjectOutDTO> {
        let mut errors = DomainErrors::new();

        let name = accumulate(ProjectName::try_new(&input.name), &mut errors);
        let description = accumulate(
            ProjectDescription::try_new(input.description.as_deref().unwrap_or("")),
            &mut errors,
        );
        let period = match parse_period(input.start.as_deref(), input.end.as_deref()) {
            Ok(period) => period,
            Err(found) => {
                errors.extend(found);
                None
            }
        };
        let owner = accumulate(OwnerId::parse(&input.owner_id), &mut errors);
        let team_ids = match parse_team_ids(&input.team_ids) {
            Ok(ids) => Some(ids),
            Err(found) => {
                errors.extend(found);
                None
            }
        };
        let tech_ids = match parse_tech_ids(&input.tech_ids) {
            Ok(ids) => Some(ids),
            Err(found) => {
                errors.extend(found);
                None
            }
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let name = name.expect("validated name");
        let description = description.expect("validated description");
        let owner = owner.expect("validated owner");

        if !self.users.user_exists(*owner.as_uuid()).await? {
            return Err(owner_not_found());
        }

        let mut project = Project::create(ProjectId::new_v4(), name, description, period, owner);
        for team_id in team_ids.unwrap_or_default() {
            project.link_team(team_id)?;
        }
        for tech_id in tech_ids.unwrap_or_default() {
            project.link_technology(tech_id)?;
        }

        self.projects.save(&project).await?;
        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, user_directory, FakeProjectRepository, FakeUserDirectory,
    };
    use uuid::Uuid;

    fn input(owner_id: &str) -> ProjectInDTO {
        ProjectInDTO {
            name: "Atlas".into(),
            description: Some("desc".into()),
            start: Some("2026-01-01".into()),
            end: Some("2026-02-01".into()),
            owner_id: owner_id.into(),
            team_ids: Vec::new(),
            tech_ids: Vec::new(),
        }
    }

    #[tokio::test]
    async fn creates_project_when_owner_exists() {
        let owner = Uuid::new_v4();
        let repo = Arc::new(FakeProjectRepository::new());
        let users = Arc::new(FakeUserDirectory::with_user(owner));
        let use_case =
            CreateProjectUseCase::new(project_repository(repo.clone()), user_directory(users));

        let output = use_case.execute(input(&owner.to_string())).await.unwrap();
        assert_eq!(output.status, "Planned");
        assert_eq!(repo.count(), 1);
    }

    #[tokio::test]
    async fn rejects_unknown_owner() {
        let repo = Arc::new(FakeProjectRepository::new());
        let users = Arc::new(FakeUserDirectory::new());
        let use_case =
            CreateProjectUseCase::new(project_repository(repo.clone()), user_directory(users));

        let errors = use_case
            .execute(input(&Uuid::new_v4().to_string()))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "owner not found");
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn accumulates_validation_errors_before_hitting_identity() {
        let repo = Arc::new(FakeProjectRepository::new());
        let users = Arc::new(FakeUserDirectory::new());
        let use_case = CreateProjectUseCase::new(project_repository(repo), user_directory(users));

        let mut invalid = input(&Uuid::new_v4().to_string());
        invalid.name = "   ".into();
        invalid.start = Some("bad".into());
        invalid.end = Some("also-bad".into());

        let errors = use_case.execute(invalid).await.unwrap_err();
        // name: blank + min len (2) + two invalid dates (2)
        assert_eq!(errors.as_slice().len(), 4);
    }

    #[tokio::test]
    async fn links_are_deduplicated_on_creation() {
        let owner = Uuid::new_v4();
        let repo = Arc::new(FakeProjectRepository::new());
        let users = Arc::new(FakeUserDirectory::with_user(owner));
        let use_case =
            CreateProjectUseCase::new(project_repository(repo.clone()), user_directory(users));

        let team = Uuid::new_v4().to_string();
        let tech = Uuid::new_v4().to_string();
        let mut payload = input(&owner.to_string());
        payload.team_ids = vec![team.clone(), team];
        payload.tech_ids = vec![tech.clone(), tech];

        let output = use_case.execute(payload).await.unwrap();
        assert_eq!(output.team_ids.len(), 1);
        assert_eq!(output.tech_ids.len(), 1);
    }
}
