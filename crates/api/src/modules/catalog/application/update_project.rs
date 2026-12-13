use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::{
    OwnerId, ProjectDescription, ProjectName, ProjectStatus, ProjectStatusChanged,
};
use crate::modules::identity::domain::ports::UserDirectoryPort;

use super::dto::{ProjectOutDTO, ProjectUpdateInDTO};
use super::{accumulate, owner_not_found, parse_period, project_not_found};

/// Edição de projeto (nome, descrição, período, owner e status).
pub struct UpdateProjectUseCase {
    projects: Arc<dyn ProjectRepository>,
    users: Arc<dyn UserDirectoryPort>,
}

impl UpdateProjectUseCase {
    pub fn new(projects: Arc<dyn ProjectRepository>, users: Arc<dyn UserDirectoryPort>) -> Self {
        Self { projects, users }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        input: ProjectUpdateInDTO,
    ) -> DomainResult<ProjectOutDTO> {
        let project = self
            .projects
            .find_by_id(id)
            .await?
            .ok_or_else(project_not_found)?;
        let mut project = project;

        let mut errors = DomainErrors::new();

        let name = accumulate(ProjectName::try_new(&input.name), &mut errors);
        let description = match input.description.as_deref() {
            Some(raw) => accumulate(ProjectDescription::try_new(raw), &mut errors),
            None => None,
        };

        let period_provided = input.start.is_some() || input.end.is_some();
        let period = if period_provided {
            match parse_period(input.start.as_deref(), input.end.as_deref()) {
                Ok(period) => Some(period),
                Err(found) => {
                    errors.extend(found);
                    None
                }
            }
        } else {
            None
        };

        let owner = match input.owner_id.as_deref() {
            Some(raw) => accumulate(OwnerId::parse(raw), &mut errors),
            None => None,
        };
        let status = match input.status.as_deref() {
            Some(raw) => accumulate(ProjectStatus::parse(raw), &mut errors),
            None => None,
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let name = name.ok_or_else(|| DomainErrors::single("unexpected validation gap"))?;
        project.rename(name)?;
        if let Some(description) = description {
            project.change_description(description)?;
        }
        if let Some(period) = period {
            project.change_period(period)?;
        }
        if let Some(owner) = owner {
            if !self.users.user_exists(*owner.as_uuid()).await? {
                return Err(owner_not_found());
            }
            project.assign_owner(owner)?;
        }
        if let Some(status) = status {
            let previous = project.status();
            project.change_status(status)?;
            if project.status() != previous {
                let event = ProjectStatusChanged::new(*project.id(), previous, project.status());
                tracing::info!(
                    project_id = %event.project_id,
                    from = event.from.as_str(),
                    to = event.to.as_str(),
                    "project status changed"
                );
            }
        }

        self.projects.save(&project).await?;
        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, sample_project, user_directory, FakeProjectRepository,
        FakeUserDirectory,
    };

    fn update_input() -> ProjectUpdateInDTO {
        ProjectUpdateInDTO {
            name: "Atlas v2".into(),
            description: Some("nova".into()),
            start: Some("2026-03-01".into()),
            end: Some("2026-04-01".into()),
            owner_id: None,
            status: None,
        }
    }

    fn setup() -> (Arc<FakeProjectRepository>, Uuid) {
        let project = sample_project();
        let id = *project.id().as_uuid();
        let repo = Arc::new(FakeProjectRepository::with_project(project));
        (repo, id)
    }

    #[tokio::test]
    async fn updates_fields() {
        let (repo, id) = setup();
        let users = Arc::new(FakeUserDirectory::new());
        let use_case =
            UpdateProjectUseCase::new(project_repository(repo.clone()), user_directory(users));

        let output = use_case.execute(id, update_input()).await.unwrap();
        assert_eq!(output.name, "Atlas v2");
        assert_eq!(output.description, "nova");
        assert_eq!(output.start.as_deref(), Some("2026-03-01"));
        assert_eq!(repo.count(), 1);
    }

    #[tokio::test]
    async fn omitting_optional_fields_preserves_them() {
        let (repo, id) = setup();
        let users = Arc::new(FakeUserDirectory::new());
        let use_case = UpdateProjectUseCase::new(project_repository(repo), user_directory(users));

        let payload = ProjectUpdateInDTO {
            name: "Renamed".into(),
            description: None,
            start: None,
            end: None,
            owner_id: None,
            status: None,
        };
        let output = use_case.execute(id, payload).await.unwrap();
        assert_eq!(output.name, "Renamed");
        assert_eq!(output.description, "sample");
        assert_eq!(output.start.as_deref(), Some("2026-01-01"));
    }

    #[tokio::test]
    async fn rejects_missing_project() {
        let repo = Arc::new(FakeProjectRepository::new());
        let users = Arc::new(FakeUserDirectory::new());

        let use_case = UpdateProjectUseCase::new(project_repository(repo), user_directory(users));
        let errors = use_case
            .execute(Uuid::new_v4(), update_input())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "project not found");
    }

    #[tokio::test]
    async fn validates_new_owner() {
        let (repo, id) = setup();
        let users = Arc::new(FakeUserDirectory::new());
        let use_case = UpdateProjectUseCase::new(project_repository(repo), user_directory(users));

        let mut payload = update_input();
        payload.owner_id = Some(Uuid::new_v4().to_string());
        let errors = use_case.execute(id, payload).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "owner not found");
    }

    #[tokio::test]
    async fn rejects_archive_and_invalid_status() {
        let (repo, id) = setup();
        let users = Arc::new(FakeUserDirectory::new());
        let use_case = UpdateProjectUseCase::new(project_repository(repo), user_directory(users));

        let mut payload = update_input();
        payload.status = Some("archived".into());
        let errors = use_case.execute(id, payload).await.unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "use archive() to archive a project"
        );

        let mut payload = update_input();
        payload.status = Some("unknown".into());
        assert!(use_case.execute(id, payload).await.is_err());
    }

    #[tokio::test]
    async fn accumulates_name_and_date_errors() {
        let (repo, id) = setup();
        let users = Arc::new(FakeUserDirectory::new());
        let use_case = UpdateProjectUseCase::new(project_repository(repo), user_directory(users));

        let mut payload = update_input();
        payload.name = "  ".into();
        payload.start = Some("bad".into());
        payload.end = Some("bad".into());
        let errors = use_case.execute(id, payload).await.unwrap_err();
        assert_eq!(errors.as_slice().len(), 4);
    }
}
