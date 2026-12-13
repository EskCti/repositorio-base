use std::sync::Arc;

use uuid::Uuid;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::{ProjectRepository, TechnologyRepository};
use crate::modules::catalog::domain::TechId;

use super::dto::ProjectOutDTO;
use super::{project_not_found, technology_not_found};

/// Vincula um projeto a uma tecnologia de forma idempotente (US-024).
pub struct LinkProjectTechnologyUseCase {
    projects: Arc<dyn ProjectRepository>,
    technologies: Arc<dyn TechnologyRepository>,
}

impl LinkProjectTechnologyUseCase {
    pub fn new(
        projects: Arc<dyn ProjectRepository>,
        technologies: Arc<dyn TechnologyRepository>,
    ) -> Self {
        Self {
            projects,
            technologies,
        }
    }

    pub async fn execute(&self, project_id: Uuid, tech_id: Uuid) -> DomainResult<ProjectOutDTO> {
        let mut project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(project_not_found)?;

        if self.technologies.find_by_id(tech_id).await?.is_none() {
            return Err(technology_not_found());
        }

        project.link_technology(TechId::new(tech_id))?;
        self.projects.save(&project).await?;
        Ok(ProjectOutDTO::from_project(&project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_repository, sample_project, sample_technology, technology_repository,
        FakeProjectRepository, FakeTechnologyRepository,
    };

    #[tokio::test]
    async fn links_technology_idempotently() {
        let project = sample_project();
        let project_id = *project.id().as_uuid();
        let technology = sample_technology("rust");
        let tech_id = *technology.id().as_uuid();

        let projects = Arc::new(FakeProjectRepository::with_project(project));
        let technologies = Arc::new(FakeTechnologyRepository::with_technology(technology));
        let use_case = LinkProjectTechnologyUseCase::new(
            project_repository(projects),
            technology_repository(technologies),
        );

        let first = use_case.execute(project_id, tech_id).await.unwrap();
        assert_eq!(first.tech_ids.len(), 1);
        let second = use_case.execute(project_id, tech_id).await.unwrap();
        assert_eq!(second.tech_ids.len(), 1);
    }

    #[tokio::test]
    async fn rejects_unknown_technology() {
        let project = sample_project();
        let project_id = *project.id().as_uuid();
        let projects = Arc::new(FakeProjectRepository::with_project(project));
        let technologies = Arc::new(FakeTechnologyRepository::new());
        let use_case = LinkProjectTechnologyUseCase::new(
            project_repository(projects),
            technology_repository(technologies),
        );

        assert_eq!(
            use_case
                .execute(project_id, Uuid::new_v4())
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "technology not found"
        );
    }

    #[tokio::test]
    async fn rejects_unknown_project() {
        let technology = sample_technology("rust");
        let tech_id = *technology.id().as_uuid();
        let projects = Arc::new(FakeProjectRepository::new());
        let technologies = Arc::new(FakeTechnologyRepository::with_technology(technology));
        let use_case = LinkProjectTechnologyUseCase::new(
            project_repository(projects),
            technology_repository(technologies),
        );

        assert_eq!(
            use_case
                .execute(Uuid::new_v4(), tech_id)
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "project not found"
        );
    }
}
