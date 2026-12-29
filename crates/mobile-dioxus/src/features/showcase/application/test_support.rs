use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use super::super::domain::ports::ShowcaseGateway;
use super::super::domain::{IdeaNumber, ShowcaseCard, ShowcaseEntry, ShowcasePage, ShowcaseQuery};

pub fn errors(messages: &[&str]) -> DomainErrors {
    DomainErrors::from(
        messages
            .iter()
            .map(|message| DomainError::new(*message))
            .collect::<Vec<_>>(),
    )
}

pub fn sample_card() -> ShowcaseCard {
    ShowcaseCard {
        id: "s1".into(),
        idea_number: 1,
        title: "Gateway".into(),
        summary: "resumo".into(),
        status: "Planned".into(),
        release: "Mvp".into(),
        track: Some("Portfolio".into()),
        demo_link: None,
        project_ref: None,
    }
}

pub fn sample_entry() -> ShowcaseEntry {
    ShowcaseEntry {
        id: "s1".into(),
        idea_number: 1,
        title: "Gateway".into(),
        summary: "resumo".into(),
        status: "Planned".into(),
        release: "Mvp".into(),
        track: Some("Portfolio".into()),
        demo_link: Some("https://demo.example.com".into()),
        readme_md: "# Why".into(),
        project_ref: Some("p1".into()),
    }
}

pub fn sample_page() -> ShowcasePage {
    ShowcasePage {
        items: vec![sample_card()],
        page: 1,
        per_page: 20,
        total: 1,
    }
}

pub struct FakeShowcaseGateway {
    list_result: Mutex<DomainResult<ShowcasePage>>,
    entry_result: Mutex<DomainResult<ShowcaseEntry>>,
    last_query: Mutex<Option<ShowcaseQuery>>,
    last_idea: Mutex<Option<IdeaNumber>>,
    list_calls: AtomicUsize,
    entry_calls: AtomicUsize,
}

impl FakeShowcaseGateway {
    pub fn new() -> Self {
        Self {
            list_result: Mutex::new(Ok(sample_page())),
            entry_result: Mutex::new(Ok(sample_entry())),
            last_query: Mutex::new(None),
            last_idea: Mutex::new(None),
            list_calls: AtomicUsize::new(0),
            entry_calls: AtomicUsize::new(0),
        }
    }

    pub fn set_list_result(&self, result: DomainResult<ShowcasePage>) {
        *self.list_result.lock().expect("list result") = result;
    }

    pub fn set_entry_result(&self, result: DomainResult<ShowcaseEntry>) {
        *self.entry_result.lock().expect("entry result") = result;
    }

    pub fn last_query(&self) -> Option<ShowcaseQuery> {
        self.last_query.lock().expect("last query").clone()
    }

    pub fn last_idea(&self) -> Option<IdeaNumber> {
        *self.last_idea.lock().expect("last idea")
    }

    pub fn list_calls(&self) -> usize {
        self.list_calls.load(Ordering::SeqCst)
    }

    pub fn entry_calls(&self) -> usize {
        self.entry_calls.load(Ordering::SeqCst)
    }
}

impl Default for FakeShowcaseGateway {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ShowcaseGateway for FakeShowcaseGateway {
    async fn list_showcase(&self, query: &ShowcaseQuery) -> DomainResult<ShowcasePage> {
        self.list_calls.fetch_add(1, Ordering::SeqCst);
        *self.last_query.lock().expect("last query") = Some(query.clone());
        self.list_result.lock().expect("list result").clone()
    }

    async fn get_showcase_entry(&self, idea: IdeaNumber) -> DomainResult<ShowcaseEntry> {
        self.entry_calls.fetch_add(1, Ordering::SeqCst);
        *self.last_idea.lock().expect("last idea") = Some(idea);
        self.entry_result.lock().expect("entry result").clone()
    }
}

pub fn arc_showcase(gateway: Arc<FakeShowcaseGateway>) -> Arc<dyn ShowcaseGateway> {
    gateway
}
