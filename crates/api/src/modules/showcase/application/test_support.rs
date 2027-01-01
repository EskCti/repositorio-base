//! Fakes in-memory para testes de domain/application do Showcase (sem Postgres).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::catalog::domain::ports::ProjectLookupPort;
use crate::modules::showcase::domain::ports::{
    Page, ShowcaseCard, ShowcaseDetail, ShowcaseEntryRepository, ShowcaseFilter,
    ShowcaseReadRepository,
};
use crate::modules::showcase::domain::{
    IdeaNumber, IdeaSummary, IdeaTitle, ReleaseTag, ShowcaseEntry, ShowcaseEntryId, ShowcaseStatus,
    ShowcaseTrack,
};

/// Repositório fake em memória de `ShowcaseEntry`.
#[derive(Clone, Default)]
pub struct FakeShowcaseEntryRepository {
    entries: Arc<Mutex<HashMap<Uuid, ShowcaseEntry>>>,
}

impl FakeShowcaseEntryRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_entry(entry: ShowcaseEntry) -> Self {
        let repository = Self::new();
        repository.insert(entry);
        repository
    }

    pub fn insert(&self, entry: ShowcaseEntry) {
        self.entries
            .lock()
            .expect("fake showcase lock")
            .insert(*entry.id().as_uuid(), entry);
    }

    pub fn count(&self) -> usize {
        self.entries.lock().expect("fake showcase lock").len()
    }

    pub fn get(&self, id: Uuid) -> Option<ShowcaseEntry> {
        self.entries
            .lock()
            .expect("fake showcase lock")
            .get(&id)
            .cloned()
    }
}

#[async_trait]
impl ShowcaseEntryRepository for FakeShowcaseEntryRepository {
    async fn save(&self, entry: &ShowcaseEntry) -> DomainResult<()> {
        self.insert(entry.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<ShowcaseEntry>> {
        Ok(self.get(id))
    }

    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseEntry>> {
        Ok(self
            .entries
            .lock()
            .expect("fake showcase lock")
            .values()
            .find(|entry| entry.idea_number() == idea_number)
            .cloned())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.entries.lock().expect("fake showcase lock").remove(&id);
        Ok(())
    }

    async fn bulk_upsert_seed(&self, entries: &[ShowcaseEntry]) -> DomainResult<()> {
        let mut guard = self.entries.lock().expect("fake showcase lock");
        for seed in entries {
            if let Some(existing) = guard
                .values_mut()
                .find(|entry| entry.idea_number() == seed.idea_number())
            {
                existing
                    .update_content(seed.title().clone(), seed.summary().clone(), seed.release())
                    .expect("valid seed content");
            } else {
                guard.insert(*seed.id().as_uuid(), seed.clone());
            }
        }
        Ok(())
    }
}

pub fn entry_repository(
    repository: Arc<FakeShowcaseEntryRepository>,
) -> Arc<dyn ShowcaseEntryRepository> {
    repository
}

/// Porta fake de lookup de projetos do Catalog (DEC-013).
#[derive(Clone, Default)]
pub struct FakeProjectLookupPort {
    projects: Arc<Mutex<HashSet<Uuid>>>,
}

impl FakeProjectLookupPort {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_project(id: Uuid) -> Self {
        let port = Self::new();
        port.add(id);
        port
    }

    pub fn add(&self, id: Uuid) {
        self.projects.lock().expect("fake project lock").insert(id);
    }
}

#[async_trait]
impl ProjectLookupPort for FakeProjectLookupPort {
    async fn project_exists(&self, id: Uuid) -> DomainResult<bool> {
        Ok(self
            .projects
            .lock()
            .expect("fake project lock")
            .contains(&id))
    }
}

pub fn project_lookup(port: Arc<FakeProjectLookupPort>) -> Arc<dyn ProjectLookupPort> {
    port
}

/// Repositório fake de leitura do Showcase (paginado, com filtro real).
#[derive(Clone, Default)]
pub struct FakeShowcaseReadRepository {
    cards: Arc<Mutex<Vec<ShowcaseCard>>>,
    details: Arc<Mutex<Vec<ShowcaseDetail>>>,
    last_filter: Arc<Mutex<Option<ShowcaseFilter>>>,
}

impl FakeShowcaseReadRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_cards(cards: Vec<ShowcaseCard>) -> Self {
        Self {
            cards: Arc::new(Mutex::new(cards)),
            details: Arc::new(Mutex::new(Vec::new())),
            last_filter: Arc::new(Mutex::new(None)),
        }
    }

    pub fn insert_detail(&self, detail: ShowcaseDetail) {
        self.details.lock().expect("fake detail lock").push(detail);
    }

    pub fn last_filter(&self) -> Option<ShowcaseFilter> {
        self.last_filter.lock().expect("fake filter lock").clone()
    }
}

#[async_trait]
impl ShowcaseReadRepository for FakeShowcaseReadRepository {
    async fn list(
        &self,
        filter: &ShowcaseFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ShowcaseCard>> {
        *self.last_filter.lock().expect("fake filter lock") = Some(filter.clone());
        let all: Vec<ShowcaseCard> = self
            .cards
            .lock()
            .expect("fake read lock")
            .iter()
            .filter(|card| filter.release.is_none_or(|release| card.release == release))
            .filter(|card| filter.status.is_none_or(|status| card.status == status))
            .filter(|card| filter.track.is_none_or(|track| card.track == track))
            .cloned()
            .collect();
        let total = all.len() as i64;
        let start = (page.saturating_sub(1) as usize) * per_page as usize;
        let items = all
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .collect();
        Ok(Page::new(items, page, per_page, total))
    }

    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseDetail>> {
        Ok(self
            .details
            .lock()
            .expect("fake detail lock")
            .iter()
            .find(|detail| detail.idea_number == idea_number)
            .cloned())
    }
}

pub fn read_repository(
    repository: Arc<FakeShowcaseReadRepository>,
) -> Arc<dyn ShowcaseReadRepository> {
    repository
}

fn release_for(idea: u8) -> ReleaseTag {
    match idea {
        20 => ReleaseTag::Mvp,
        1..=5 => ReleaseTag::R1,
        6..=10 | 21..=24 => ReleaseTag::R2,
        11..=16 => ReleaseTag::R3,
        _ => ReleaseTag::R4,
    }
}

fn track_for(idea: u8) -> ShowcaseTrack {
    ShowcaseTrack::for_idea_number(IdeaNumber::try_new(idea).expect("valid idea number"))
}

/// Entrada de exemplo no estado `Planned`.
pub fn sample_entry(idea: u8) -> ShowcaseEntry {
    ShowcaseEntry::create(
        ShowcaseEntryId::new_v4(),
        IdeaNumber::try_new(idea).expect("valid idea number"),
        IdeaTitle::try_new(&format!("Idea {idea}")).expect("valid title"),
        IdeaSummary::try_new(&format!("summary {idea}")).expect("valid summary"),
        release_for(idea),
        track_for(idea),
    )
    .expect("coherent showcase entry")
}

/// Card de exemplo.
pub fn sample_card(idea: u8) -> ShowcaseCard {
    ShowcaseCard {
        id: Uuid::new_v4(),
        idea_number: IdeaNumber::try_new(idea).expect("valid idea number"),
        title: format!("Idea {idea}"),
        summary: format!("summary {idea}"),
        status: ShowcaseStatus::Planned,
        release: release_for(idea),
        track: track_for(idea),
        demo_link: None,
        project_ref: None,
        details_md: String::new(),
        repo_link: None,
        demo_link_label: None,
        cover_media_url: None,
        media_count: 0,
    }
}

/// Detalhe de exemplo com README e demo link.
pub fn sample_detail(idea: u8) -> ShowcaseDetail {
    ShowcaseDetail {
        id: Uuid::new_v4(),
        idea_number: IdeaNumber::try_new(idea).expect("valid idea number"),
        title: format!("Idea {idea}"),
        summary: format!("summary {idea}"),
        status: ShowcaseStatus::InProgress,
        release: release_for(idea),
        track: track_for(idea),
        demo_link: Some("https://demo.example.com".into()),
        readme_md: "# Why this architecture".into(),
        project_ref: None,
        details_md: String::new(),
        repo_link: None,
        demo_link_label: None,
        media: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_entry_repository_supports_all_operations() {
        let repository = FakeShowcaseEntryRepository::new();
        let entry = sample_entry(3);
        let id = *entry.id().as_uuid();

        repository.save(&entry).await.unwrap();
        assert_eq!(repository.count(), 1);
        assert!(repository.find_by_id(id).await.unwrap().is_some());
        assert!(repository
            .find_by_idea_number(IdeaNumber::try_new(3).unwrap())
            .await
            .unwrap()
            .is_some());

        repository.delete(id).await.unwrap();
        assert_eq!(repository.count(), 0);
        assert!(repository.find_by_id(id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn fake_project_lookup_reports_known_projects() {
        let id = Uuid::new_v4();
        let port = FakeProjectLookupPort::with_project(id);
        assert!(port.project_exists(id).await.unwrap());
        assert!(!port.project_exists(Uuid::new_v4()).await.unwrap());
    }

    #[tokio::test]
    async fn fake_read_repository_filters_and_paginates() {
        let repository = FakeShowcaseReadRepository::with_cards(vec![
            sample_card(1),
            sample_card(6),
            sample_card(20),
        ]);
        let filter = ShowcaseFilter {
            release: Some(ReleaseTag::R1),
            status: None,
            track: Some(ShowcaseTrack::Portfolio),
        };
        let page = repository.list(&filter, 1, 10).await.unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].release, ReleaseTag::R1);
        assert_eq!(page.items[0].track, ShowcaseTrack::Portfolio);
        assert_eq!(repository.last_filter(), Some(filter));

        let detail = sample_detail(7);
        repository.insert_detail(detail.clone());
        assert_eq!(
            repository
                .find_by_idea_number(IdeaNumber::try_new(7).unwrap())
                .await
                .unwrap(),
            Some(detail)
        );
    }

    #[tokio::test]
    async fn seed_upsert_preserves_existing_and_inserts_new() {
        let repository = FakeShowcaseEntryRepository::with_entry(sample_entry(1));
        let mut updated = sample_entry(1);
        updated
            .update_content(
                IdeaTitle::try_new("Updated").unwrap(),
                IdeaSummary::try_new("updated").unwrap(),
                ReleaseTag::Mvp,
            )
            .unwrap();
        let new_entry = sample_entry(2);
        repository
            .bulk_upsert_seed(&[updated, new_entry])
            .await
            .unwrap();
        assert_eq!(repository.count(), 2);
        let stored = repository
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.title().as_str(), "Updated");
    }
}
