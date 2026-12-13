//! Fakes in-memory para testes de domain/application do Catalog (sem Postgres).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::NaiveDate;
use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::catalog::domain::ports::{
    HealthDashboard, HealthReadRepository, Page, ProjectFilter, ProjectReadRepository,
    ProjectRepository, ProjectSummary, TeamReadRepository, TeamRepository, TeamSummary,
    TechnologyRepository,
};
use crate::modules::catalog::domain::{
    Member, MemberEmail, MemberId, MemberName, MemberRole, OwnerId, Period, Project,
    ProjectDescription, ProjectId, ProjectName, Team, TeamId, TeamName, TechId, TechTag,
    Technology,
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

/// Repositório fake do dashboard de saúde.
#[derive(Clone, Default)]
pub struct FakeHealthReadRepository {
    dashboard: HealthDashboard,
}

impl FakeHealthReadRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_dashboard(dashboard: HealthDashboard) -> Self {
        Self { dashboard }
    }
}

#[async_trait]
impl HealthReadRepository for FakeHealthReadRepository {
    async fn dashboard(&self) -> DomainResult<HealthDashboard> {
        Ok(self.dashboard.clone())
    }
}

pub fn health_read_repository(
    repository: Arc<FakeHealthReadRepository>,
) -> Arc<dyn HealthReadRepository> {
    repository
}

/// Repositório fake de leitura de projetos (paginado, ignora filtros).
#[derive(Clone, Default)]
pub struct FakeProjectReadRepository {
    summaries: Arc<Mutex<Vec<ProjectSummary>>>,
    last_filter: Arc<Mutex<Option<ProjectFilter>>>,
}

impl FakeProjectReadRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_summaries(summaries: Vec<ProjectSummary>) -> Self {
        Self {
            summaries: Arc::new(Mutex::new(summaries)),
            last_filter: Arc::new(Mutex::new(None)),
        }
    }

    pub fn last_filter(&self) -> Option<ProjectFilter> {
        self.last_filter.lock().expect("fake filter lock").clone()
    }
}

#[async_trait]
impl ProjectReadRepository for FakeProjectReadRepository {
    async fn list(
        &self,
        filter: &ProjectFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ProjectSummary>> {
        *self.last_filter.lock().expect("fake filter lock") = Some(filter.clone());
        let all = self.summaries.lock().expect("fake read lock").clone();
        let total = all.len() as i64;
        let start = (page.saturating_sub(1) as usize) * per_page as usize;
        let items = all
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .collect();
        Ok(Page::new(items, page, per_page, total))
    }
}

pub fn project_read_repository(
    repository: Arc<FakeProjectReadRepository>,
) -> Arc<dyn ProjectReadRepository> {
    repository
}

/// Resumo de projeto de exemplo (status Planned).
pub fn sample_project_summary(name: &str) -> ProjectSummary {
    ProjectSummary {
        id: Uuid::new_v4(),
        name: name.to_string(),
        status: crate::modules::catalog::domain::ProjectStatus::Planned,
        start: None,
        end: None,
        owner_id: Uuid::new_v4(),
        team_ids: Vec::new(),
        tech_ids: Vec::new(),
    }
}

/// Repositório fake em memória de `Team`.
#[derive(Clone, Default)]
pub struct FakeTeamRepository {
    teams: Arc<Mutex<HashMap<Uuid, Team>>>,
}

impl FakeTeamRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_team(team: Team) -> Self {
        let repository = Self::new();
        repository.insert(team);
        repository
    }

    pub fn insert(&self, team: Team) {
        self.teams
            .lock()
            .expect("fake team lock")
            .insert(*team.id().as_uuid(), team);
    }

    pub fn count(&self) -> usize {
        self.teams.lock().expect("fake team lock").len()
    }

    pub fn get(&self, id: Uuid) -> Option<Team> {
        self.teams.lock().expect("fake team lock").get(&id).cloned()
    }
}

#[async_trait]
impl TeamRepository for FakeTeamRepository {
    async fn save(&self, team: &Team) -> DomainResult<()> {
        self.insert(team.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Team>> {
        Ok(self.get(id))
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.teams.lock().expect("fake team lock").remove(&id);
        Ok(())
    }

    async fn exists(&self, id: Uuid) -> DomainResult<bool> {
        Ok(self.teams.lock().expect("fake team lock").contains_key(&id))
    }
}

pub fn team_repository(repository: Arc<FakeTeamRepository>) -> Arc<dyn TeamRepository> {
    repository
}

/// Equipe de exemplo sem membros.
pub fn sample_team() -> Team {
    Team::create(
        TeamId::new_v4(),
        TeamName::try_new("Sample Team").expect("valid team name"),
    )
}

/// Equipe de exemplo com um membro; retorna também o id do membro.
pub fn sample_team_with_member() -> (Team, Uuid) {
    let mut team = sample_team();
    let member = Member::create(
        MemberId::new_v4(),
        MemberName::try_new("Ana").expect("valid member name"),
        MemberEmail::try_new("ana@example.com").expect("valid member email"),
        MemberRole::Developer,
    );
    let member_id = *member.id().as_uuid();
    team.add_member(member).expect("member added");
    (team, member_id)
}

/// Repositório fake em memória de `Technology`.
#[derive(Clone, Default)]
pub struct FakeTechnologyRepository {
    technologies: Arc<Mutex<HashMap<Uuid, Technology>>>,
}

impl FakeTechnologyRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_technology(technology: Technology) -> Self {
        let repository = Self::new();
        repository.insert(technology);
        repository
    }

    pub fn insert(&self, technology: Technology) {
        self.technologies
            .lock()
            .expect("fake technology lock")
            .insert(*technology.id().as_uuid(), technology);
    }

    pub fn count(&self) -> usize {
        self.technologies
            .lock()
            .expect("fake technology lock")
            .len()
    }
}

#[async_trait]
impl TechnologyRepository for FakeTechnologyRepository {
    async fn save(&self, technology: &Technology) -> DomainResult<()> {
        self.insert(technology.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Technology>> {
        Ok(self
            .technologies
            .lock()
            .expect("fake technology lock")
            .get(&id)
            .cloned())
    }

    async fn find_by_tag(&self, tag: &TechTag) -> DomainResult<Option<Technology>> {
        Ok(self
            .technologies
            .lock()
            .expect("fake technology lock")
            .values()
            .find(|technology| technology.tag() == tag)
            .cloned())
    }

    async fn list(&self) -> DomainResult<Vec<Technology>> {
        Ok(self
            .technologies
            .lock()
            .expect("fake technology lock")
            .values()
            .cloned()
            .collect())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.technologies
            .lock()
            .expect("fake technology lock")
            .remove(&id);
        Ok(())
    }
}

pub fn technology_repository(
    repository: Arc<FakeTechnologyRepository>,
) -> Arc<dyn TechnologyRepository> {
    repository
}

/// Tecnologia de exemplo (tag normalizada, sem categoria).
pub fn sample_technology(tag: &str) -> Technology {
    Technology::create(
        TechId::new_v4(),
        TechTag::try_new(tag).expect("valid tech tag"),
        None,
    )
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

/// Repositório fake da listagem de equipes.
#[derive(Clone, Default)]
pub struct FakeTeamReadRepository {
    summaries: Arc<Mutex<Vec<TeamSummary>>>,
}

impl FakeTeamReadRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_summaries(summaries: Vec<TeamSummary>) -> Self {
        Self {
            summaries: Arc::new(Mutex::new(summaries)),
        }
    }
}

#[async_trait]
impl TeamReadRepository for FakeTeamReadRepository {
    async fn list(&self) -> DomainResult<Vec<TeamSummary>> {
        Ok(self.summaries.lock().expect("fake team read lock").clone())
    }
}

pub fn team_read_repository(
    repository: Arc<FakeTeamReadRepository>,
) -> Arc<dyn TeamReadRepository> {
    repository
}

/// Resumo de equipe de exemplo.
pub fn sample_team_summary(name: &str, member_count: i64) -> TeamSummary {
    TeamSummary {
        id: Uuid::new_v4(),
        name: name.to_string(),
        member_count,
    }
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
