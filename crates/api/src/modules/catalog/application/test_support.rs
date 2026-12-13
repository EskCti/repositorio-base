//! Fakes in-memory para testes de domain/application do Catalog (sem Postgres).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::NaiveDate;
use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::{
    OwnerId, Period, Project, ProjectDescription, ProjectId, ProjectName,
};
use crate::modules::identity::domain::ports::{UserDirectoryPort, UserSummary};
use crate::modules::identity::domain::{Role, UserStatus};

/// Repositório fake em memória de `Project`.
#[derive(Clone, Default)]
pub struct FakeProjectRepository {
    projects: Arc<Mutex<HashMap<Uuid, Project>>>,
}

impl FakeProjectRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_project(project: Project) -> Self {
        let repository = Self::new();
        repository.insert(project);
        repository
    }

    pub fn insert(&self, project: Project) {
        self.projects
            .lock()
            .expect("fake project lock")
            .insert(*project.id().as_uuid(), project);
    }

    pub fn count(&self) -> usize {
        self.projects.lock().expect("fake project lock").len()
    }

    pub fn get(&self, id: Uuid) -> Option<Project> {
        self.projects
            .lock()
            .expect("fake project lock")
            .get(&id)
            .cloned()
    }
}

#[async_trait]
impl ProjectRepository for FakeProjectRepository {
    async fn save(&self, project: &Project) -> DomainResult<()> {
        self.insert(project.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
        Ok(self.get(id))
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.projects.lock().expect("fake project lock").remove(&id);
        Ok(())
    }

    async fn exists(&self, id: Uuid) -> DomainResult<bool> {
        Ok(self
            .projects
            .lock()
            .expect("fake project lock")
            .contains_key(&id))
    }
}

/// Diretório fake de usuários (RN-002/DEC-013).
#[derive(Clone, Default)]
pub struct FakeUserDirectory {
    users: Arc<Mutex<HashSet<Uuid>>>,
}

impl FakeUserDirectory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_user(id: Uuid) -> Self {
        let directory = Self::new();
        directory.add(id);
        directory
    }

    pub fn add(&self, id: Uuid) {
        self.users.lock().expect("fake user lock").insert(id);
    }
}

#[async_trait]
impl UserDirectoryPort for FakeUserDirectory {
    async fn user_exists(&self, id: Uuid) -> DomainResult<bool> {
        Ok(self.users.lock().expect("fake user lock").contains(&id))
    }

    async fn get_summary(&self, id: Uuid) -> DomainResult<Option<UserSummary>> {
        if !self.users.lock().expect("fake user lock").contains(&id) {
            return Ok(None);
        }
        Ok(Some(UserSummary {
            id,
            name: "Fake User".into(),
            email: "fake@example.com".into(),
            role: Role::Member,
            status: UserStatus::Active,
        }))
    }
}

pub fn project_repository(repository: Arc<FakeProjectRepository>) -> Arc<dyn ProjectRepository> {
    repository
}

pub fn user_directory(directory: Arc<FakeUserDirectory>) -> Arc<dyn UserDirectoryPort> {
    directory
}

/// Projeto de exemplo no estado `Planned`.
pub fn sample_project() -> Project {
    let start = NaiveDate::parse_from_str("2026-01-01", "%Y-%m-%d").unwrap();
    let end = NaiveDate::parse_from_str("2026-02-01", "%Y-%m-%d").unwrap();
    Project::create(
        ProjectId::new_v4(),
        ProjectName::try_new("Sample Project").expect("valid name"),
        ProjectDescription::try_new("sample").expect("valid description"),
        Some(Period::try_new(start, end).expect("valid period")),
        OwnerId::new_v4(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_project_repository_supports_all_operations() {
        let repository = FakeProjectRepository::new();
        let project = sample_project();
        let id = *project.id().as_uuid();

        repository.save(&project).await.unwrap();
        assert_eq!(repository.count(), 1);
        assert!(repository.exists(id).await.unwrap());
        assert!(repository.find_by_id(id).await.unwrap().is_some());

        repository.delete(id).await.unwrap();
        assert_eq!(repository.count(), 0);
        assert!(repository.find_by_id(id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn fake_user_directory_reports_known_users() {
        let id = Uuid::new_v4();
        let directory = FakeUserDirectory::with_user(id);
        assert!(directory.user_exists(id).await.unwrap());
        assert!(directory.get_summary(id).await.unwrap().is_some());

        let unknown = Uuid::new_v4();
        assert!(!directory.user_exists(unknown).await.unwrap());
        assert!(directory.get_summary(unknown).await.unwrap().is_none());
    }
}
