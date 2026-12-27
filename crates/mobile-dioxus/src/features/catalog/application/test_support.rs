use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use super::super::domain::ports::{HealthGateway, ProjectGateway};
use super::super::domain::{
    HealthDashboard, Project, ProjectDraft, ProjectPage, ProjectSummary, StatusTotal, TeamTotal,
    TechTotal,
};

pub fn errors(messages: &[&str]) -> DomainErrors {
    DomainErrors::from(
        messages
            .iter()
            .map(|message| DomainError::new(*message))
            .collect::<Vec<_>>(),
    )
}

pub fn sample_project() -> Project {
    Project {
        id: "p1".into(),
        name: "Atlas".into(),
        description: "desc".into(),
        status: "Planned".into(),
        start: Some("2026-01-01".into()),
        end: Some("2026-02-01".into()),
        owner_id: "u1".into(),
        archived_at: None,
        team_ids: vec!["t1".into()],
        tech_ids: vec!["x1".into()],
    }
}

pub fn sample_project_summary() -> ProjectSummary {
    ProjectSummary {
        id: "p1".into(),
        name: "Atlas".into(),
        status: "Planned".into(),
        start: None,
        end: None,
        owner_id: "u1".into(),
        team_ids: vec![],
        tech_ids: vec![],
    }
}

pub fn sample_project_page() -> ProjectPage {
    ProjectPage {
        items: vec![sample_project_summary()],
        page: 1,
        per_page: 20,
        total: 1,
    }
}

pub fn sample_dashboard() -> HealthDashboard {
    HealthDashboard {
        total_projects: 3,
        by_status: vec![StatusTotal {
            status: "Planned".into(),
            total: 3,
        }],
        by_team: vec![TeamTotal {
            team_id: "t1".into(),
            total: 1,
        }],
        by_technology: vec![TechTotal {
            tech_id: "x1".into(),
            total: 2,
        }],
    }
}

pub fn sample_draft() -> ProjectDraft {
    ProjectDraft::try_new(
        "Atlas",
        "desc",
        "2026-01-01",
        "2026-02-01",
        "u1",
        Some("Planned"),
    )
    .expect("sample draft")
}

pub struct FakeHealthGateway {
    result: Mutex<DomainResult<HealthDashboard>>,
    calls: AtomicUsize,
}

impl FakeHealthGateway {
    pub fn new() -> Self {
        Self {
            result: Mutex::new(Ok(sample_dashboard())),
            calls: AtomicUsize::new(0),
        }
    }

    pub fn with_result(result: DomainResult<HealthDashboard>) -> Self {
        let gateway = Self::new();
        *gateway.result.lock().expect("health result") = result;
        gateway
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Default for FakeHealthGateway {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl HealthGateway for FakeHealthGateway {
    async fn health_dashboard(&self) -> DomainResult<HealthDashboard> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.result.lock().expect("health result").clone()
    }
}

pub struct FakeProjectGateway {
    load_result: Mutex<DomainResult<Project>>,
    list_result: Mutex<DomainResult<ProjectPage>>,
    create_result: Mutex<DomainResult<Project>>,
    update_result: Mutex<DomainResult<Project>>,
    last_list: Mutex<Option<(Option<String>, u32, u32)>>,
    created: Mutex<Vec<ProjectDraft>>,
    updates: Mutex<Vec<(String, ProjectDraft, Option<String>)>>,
    load_calls: AtomicUsize,
}

impl FakeProjectGateway {
    pub fn new() -> Self {
        Self {
            load_result: Mutex::new(Ok(sample_project())),
            list_result: Mutex::new(Ok(sample_project_page())),
            create_result: Mutex::new(Ok(sample_project())),
            update_result: Mutex::new(Ok(sample_project())),
            last_list: Mutex::new(None),
            created: Mutex::new(Vec::new()),
            updates: Mutex::new(Vec::new()),
            load_calls: AtomicUsize::new(0),
        }
    }

    pub fn set_load_result(&self, result: DomainResult<Project>) {
        *self.load_result.lock().expect("load result") = result;
    }

    pub fn set_list_result(&self, result: DomainResult<ProjectPage>) {
        *self.list_result.lock().expect("list result") = result;
    }

    pub fn set_create_result(&self, result: DomainResult<Project>) {
        *self.create_result.lock().expect("create result") = result;
    }

    pub fn set_update_result(&self, result: DomainResult<Project>) {
        *self.update_result.lock().expect("update result") = result;
    }

    pub fn last_list(&self) -> Option<(Option<String>, u32, u32)> {
        self.last_list.lock().expect("last list").clone()
    }

    pub fn created_drafts(&self) -> Vec<ProjectDraft> {
        self.created.lock().expect("created").clone()
    }

    pub fn updates(&self) -> Vec<(String, ProjectDraft, Option<String>)> {
        self.updates.lock().expect("updates").clone()
    }

    pub fn load_calls(&self) -> usize {
        self.load_calls.load(Ordering::SeqCst)
    }
}

impl Default for FakeProjectGateway {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProjectGateway for FakeProjectGateway {
    async fn list_projects(
        &self,
        status: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<ProjectPage> {
        *self.last_list.lock().expect("last list") =
            Some((status.map(str::to_string), page, per_page));
        self.list_result.lock().expect("list result").clone()
    }

    async fn load_project(&self, _id: &str) -> DomainResult<Project> {
        self.load_calls.fetch_add(1, Ordering::SeqCst);
        self.load_result.lock().expect("load result").clone()
    }

    async fn create_project(&self, draft: &ProjectDraft) -> DomainResult<Project> {
        self.created.lock().expect("created").push(draft.clone());
        self.create_result.lock().expect("create result").clone()
    }

    async fn update_project(
        &self,
        id: &str,
        draft: &ProjectDraft,
        status_change: Option<&str>,
    ) -> DomainResult<Project> {
        self.updates.lock().expect("updates").push((
            id.to_string(),
            draft.clone(),
            status_change.map(str::to_string),
        ));
        self.update_result.lock().expect("update result").clone()
    }
}

pub fn arc_health(gateway: Arc<FakeHealthGateway>) -> Arc<dyn HealthGateway> {
    gateway
}

pub fn arc_projects(gateway: Arc<FakeProjectGateway>) -> Arc<dyn ProjectGateway> {
    gateway
}
