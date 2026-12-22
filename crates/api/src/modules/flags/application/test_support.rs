//! Fakes in-memory para testes de domain/application de Feature Flags (sem Postgres).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::flags::domain::ports::{
    flag_cache_key, FeatureFlagRepository, FlagAuditRepository, FlagCachePort, FlagFilter, Page,
};
use crate::modules::flags::domain::{
    CreateFlagParams, FeatureFlag, FlagAction, FlagAuditEntry, FlagEnvironment, FlagId, FlagKey,
    FLAG_KEY_CONFLICT,
};

use super::{database_error, FLAG_NOT_FOUND};

const SAMPLE_ACTOR: &str = "11111111-1111-1111-1111-111111111111";

pub fn sample_actor() -> Uuid {
    Uuid::parse_str(SAMPLE_ACTOR).expect("sample actor")
}

pub fn sample_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 20, 10, 0, 0).unwrap()
}

pub fn sample_flag(environment: &str, key: &str) -> FeatureFlag {
    FeatureFlag::create(
        FlagId::new_v4(),
        CreateFlagParams {
            key: key.into(),
            environment: environment.into(),
            name: format!("Flag {key}"),
            description: Some("Nova experiência".into()),
            enabled: true,
            rollout_percentage: 50,
            target_subjects: vec!["Alice".into(), "Bob".into()],
        },
        sample_actor(),
        sample_now(),
    )
    .expect("sample flag")
}

pub fn sample_audit_entry(flag: &FeatureFlag) -> FlagAuditEntry {
    FlagAuditEntry::restore(
        1,
        *flag.id(),
        FlagAction::Created,
        flag.created_by(),
        flag.created_at(),
        flag.snapshot(),
    )
}

#[derive(Debug, Default)]
struct FakeFlagState {
    flags: Vec<FeatureFlag>,
    fail_insert: bool,
    fail_update: bool,
    fail_find: bool,
    fail_list: bool,
    find_by_key_calls: usize,
}

/// Repositório fake em memória de `FeatureFlag` com filtro/paginação e falhas injetáveis.
#[derive(Clone, Default)]
pub struct FakeFeatureFlagRepository {
    state: Arc<Mutex<FakeFlagState>>,
}

impl FakeFeatureFlagRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, flag: FeatureFlag) {
        self.state.lock().expect("fake flag lock").flags.push(flag);
    }

    pub fn count(&self) -> usize {
        self.state.lock().expect("fake flag lock").flags.len()
    }

    pub fn get(&self, id: &FlagId) -> Option<FeatureFlag> {
        self.state
            .lock()
            .expect("fake flag lock")
            .flags
            .iter()
            .find(|flag| flag.id() == id)
            .cloned()
    }

    pub fn all(&self) -> Vec<FeatureFlag> {
        self.state.lock().expect("fake flag lock").flags.clone()
    }

    pub fn find_by_key_calls(&self) -> usize {
        self.state.lock().expect("fake flag lock").find_by_key_calls
    }

    pub fn fail_insert(&self) {
        self.state.lock().expect("fake flag lock").fail_insert = true;
    }

    pub fn fail_update(&self) {
        self.state.lock().expect("fake flag lock").fail_update = true;
    }

    pub fn fail_find(&self) {
        self.state.lock().expect("fake flag lock").fail_find = true;
    }

    pub fn allow_find(&self) {
        self.state.lock().expect("fake flag lock").fail_find = false;
    }

    pub fn fail_list(&self) {
        self.state.lock().expect("fake flag lock").fail_list = true;
    }
}

#[async_trait]
impl FeatureFlagRepository for FakeFeatureFlagRepository {
    async fn insert(&self, flag: &FeatureFlag) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake flag lock");
        if state.fail_insert {
            return Err(database_error());
        }
        let duplicate = state.flags.iter().any(|existing| {
            existing.environment() == flag.environment() && existing.key() == flag.key()
        });
        if duplicate {
            return Err(DomainErrors::single(FLAG_KEY_CONFLICT));
        }
        state.flags.push(flag.clone());
        Ok(())
    }

    async fn update(&self, flag: &FeatureFlag) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake flag lock");
        if state.fail_update {
            return Err(database_error());
        }
        let existing = state
            .flags
            .iter_mut()
            .find(|existing| existing.id() == flag.id())
            .ok_or_else(|| DomainErrors::single(FLAG_NOT_FOUND))?;
        *existing = flag.clone();
        Ok(())
    }

    async fn find_by_id(&self, id: &FlagId) -> DomainResult<Option<FeatureFlag>> {
        let state = self.state.lock().expect("fake flag lock");
        if state.fail_find {
            return Err(database_error());
        }
        Ok(state.flags.iter().find(|flag| flag.id() == id).cloned())
    }

    async fn find_by_key(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>> {
        let mut state = self.state.lock().expect("fake flag lock");
        if state.fail_find {
            return Err(database_error());
        }
        state.find_by_key_calls += 1;
        Ok(state
            .flags
            .iter()
            .find(|flag| flag.environment() == environment && flag.key() == key)
            .cloned())
    }

    async fn list(
        &self,
        filter: &FlagFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FeatureFlag>> {
        let state = self.state.lock().expect("fake flag lock");
        if state.fail_list {
            return Err(database_error());
        }
        let query = filter
            .q
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
            .map(str::to_lowercase);
        let mut items: Vec<FeatureFlag> = state
            .flags
            .iter()
            .filter(|flag| {
                filter
                    .environment
                    .is_none_or(|environment| flag.environment() == environment)
            })
            .filter(|flag| filter.status.is_none_or(|status| flag.status() == status))
            .filter(|flag| {
                query.as_deref().is_none_or(|query| {
                    flag.key().as_str().to_lowercase().contains(query)
                        || flag.name().as_str().to_lowercase().contains(query)
                })
            })
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .updated_at()
                .cmp(&left.updated_at())
                .then_with(|| left.id().as_uuid().cmp(right.id().as_uuid()))
        });
        let total = items.len() as i64;
        let limit = usize::try_from(per_page).unwrap_or(usize::MAX);
        let offset = usize::try_from(page.saturating_sub(1))
            .unwrap_or(usize::MAX)
            .saturating_mul(limit);
        let items = items.into_iter().skip(offset).take(limit).collect();
        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }
}

#[derive(Debug, Default)]
struct FakeAuditState {
    entries: Vec<FlagAuditEntry>,
    fail_append: bool,
    fail_list: bool,
}

/// Repositório fake em memória da trilha de auditoria.
#[derive(Clone, Default)]
pub struct FakeFlagAuditRepository {
    state: Arc<Mutex<FakeAuditState>>,
}

impl FakeFlagAuditRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed(&self, entry: FlagAuditEntry) {
        self.state
            .lock()
            .expect("fake audit lock")
            .entries
            .push(entry);
    }

    pub fn entries(&self) -> Vec<FlagAuditEntry> {
        self.state.lock().expect("fake audit lock").entries.clone()
    }

    pub fn count(&self) -> usize {
        self.state.lock().expect("fake audit lock").entries.len()
    }

    pub fn fail_append(&self) {
        self.state.lock().expect("fake audit lock").fail_append = true;
    }

    pub fn fail_list(&self) {
        self.state.lock().expect("fake audit lock").fail_list = true;
    }
}

#[async_trait]
impl FlagAuditRepository for FakeFlagAuditRepository {
    async fn append(&self, entry: &FlagAuditEntry) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake audit lock");
        if state.fail_append {
            return Err(database_error());
        }
        let next_id = state.entries.len() as i64 + 1;
        state.entries.push(FlagAuditEntry::restore(
            next_id,
            *entry.flag_id(),
            entry.action(),
            entry.actor_id(),
            entry.changed_at(),
            entry.snapshot().clone(),
        ));
        Ok(())
    }

    async fn list_by_flag(
        &self,
        flag_id: &FlagId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FlagAuditEntry>> {
        let state = self.state.lock().expect("fake audit lock");
        if state.fail_list {
            return Err(database_error());
        }
        let mut items: Vec<FlagAuditEntry> = state
            .entries
            .iter()
            .filter(|entry| entry.flag_id() == flag_id)
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .changed_at()
                .cmp(&left.changed_at())
                .then_with(|| right.id().cmp(&left.id()))
        });
        let total = items.len() as i64;
        let limit = usize::try_from(per_page).unwrap_or(usize::MAX);
        let offset = usize::try_from(page.saturating_sub(1))
            .unwrap_or(usize::MAX)
            .saturating_mul(limit);
        let items = items.into_iter().skip(offset).take(limit).collect();
        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }
}

#[derive(Debug, Default)]
struct FakeCacheState {
    entries: HashMap<String, FeatureFlag>,
    fail_get: bool,
    fail_set: bool,
    fail_invalidate: bool,
    get_calls: usize,
    set_calls: usize,
    invalidate_calls: usize,
}

/// Cache fake em memória com contadores e falhas injetáveis.
#[derive(Clone, Default)]
pub struct FakeFlagCache {
    state: Arc<Mutex<FakeCacheState>>,
}

impl FakeFlagCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed(&self, flag: FeatureFlag) {
        let key = flag_cache_key(flag.environment(), flag.key());
        self.state
            .lock()
            .expect("fake cache lock")
            .entries
            .insert(key, flag);
    }

    pub fn contains(&self, environment: FlagEnvironment, key: &FlagKey) -> bool {
        self.state
            .lock()
            .expect("fake cache lock")
            .entries
            .contains_key(&flag_cache_key(environment, key))
    }

    pub fn get_calls(&self) -> usize {
        self.state.lock().expect("fake cache lock").get_calls
    }

    pub fn set_calls(&self) -> usize {
        self.state.lock().expect("fake cache lock").set_calls
    }

    pub fn invalidate_calls(&self) -> usize {
        self.state.lock().expect("fake cache lock").invalidate_calls
    }

    pub fn fail_get(&self) {
        self.state.lock().expect("fake cache lock").fail_get = true;
    }

    pub fn fail_set(&self) {
        self.state.lock().expect("fake cache lock").fail_set = true;
    }

    pub fn fail_invalidate(&self) {
        self.state.lock().expect("fake cache lock").fail_invalidate = true;
    }
}

#[async_trait]
impl FlagCachePort for FakeFlagCache {
    async fn get(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>> {
        let mut state = self.state.lock().expect("fake cache lock");
        state.get_calls += 1;
        if state.fail_get {
            return Err(database_error());
        }
        Ok(state
            .entries
            .get(&flag_cache_key(environment, key))
            .cloned())
    }

    async fn set(&self, flag: &FeatureFlag) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake cache lock");
        state.set_calls += 1;
        if state.fail_set {
            return Err(database_error());
        }
        state
            .entries
            .insert(flag_cache_key(flag.environment(), flag.key()), flag.clone());
        Ok(())
    }

    async fn invalidate(&self, environment: FlagEnvironment, key: &FlagKey) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake cache lock");
        state.invalidate_calls += 1;
        if state.fail_invalidate {
            return Err(database_error());
        }
        state.entries.remove(&flag_cache_key(environment, key));
        Ok(())
    }
}

pub fn flags_repository(repo: Arc<FakeFeatureFlagRepository>) -> Arc<dyn FeatureFlagRepository> {
    repo
}

pub fn audit_repository(repo: Arc<FakeFlagAuditRepository>) -> Arc<dyn FlagAuditRepository> {
    repo
}

pub fn cache_port(cache: Arc<FakeFlagCache>) -> Arc<dyn FlagCachePort> {
    cache
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::flags::domain::FlagStatus;

    #[tokio::test]
    async fn fakes_filter_paginate_and_report_failures() {
        let repo = FakeFeatureFlagRepository::new();
        let first = sample_flag("production", "checkout-v2");
        let second = sample_flag("staging", "dark-mode");
        repo.insert(first.clone());
        repo.insert(second.clone());
        assert_eq!(repo.count(), 2);

        let page = repo.list(&FlagFilter::default(), 1, 1).await.expect("list");
        assert_eq!(page.total, 2);
        assert_eq!(page.items.len(), 1);

        let filtered = repo
            .list(
                &FlagFilter {
                    environment: Some(FlagEnvironment::Staging),
                    status: Some(FlagStatus::Active),
                    q: Some("DARK".into()),
                },
                1,
                20,
            )
            .await
            .expect("filtered");
        assert_eq!(filtered.total, 1);
        assert_eq!(filtered.items[0].key().as_str(), "dark-mode");

        repo.fail_list();
        assert!(repo.list(&FlagFilter::default(), 1, 20).await.is_err());
        repo.fail_update();
        assert!(repo.update(&first).await.is_err());
        repo.fail_find();
        assert!(repo.find_by_id(first.id()).await.is_err());

        let audit = FakeFlagAuditRepository::new();
        audit.seed(sample_audit_entry(&first));
        audit.seed(sample_audit_entry(&second));
        let history = audit
            .list_by_flag(first.id(), 1, 20)
            .await
            .expect("history");
        assert_eq!(history.total, 1);
        audit.fail_list();
        assert!(audit.list_by_flag(first.id(), 1, 20).await.is_err());
        audit.fail_append();
        assert!(audit.append(&sample_audit_entry(&first)).await.is_err());

        let cache = FakeFlagCache::new();
        cache.seed(first.clone());
        assert!(cache.contains(FlagEnvironment::Production, first.key()));
        cache.fail_get();
        assert!(cache
            .get(FlagEnvironment::Production, first.key())
            .await
            .is_err());
        cache.fail_set();
        assert!(cache.set(&first).await.is_err());
        cache.fail_invalidate();
        assert!(cache
            .invalidate(FlagEnvironment::Production, first.key())
            .await
            .is_err());
    }
}
