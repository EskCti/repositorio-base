use std::sync::Arc;
use std::time::Duration;

use shared_kernel::DomainResult;

use super::super::domain::value_objects::{
    normalize_release_filter, normalize_status_filter, IdeaNumber,
};
use super::super::domain::{ShowcaseEntry, ShowcaseGateway, ShowcasePage, ShowcaseQuery};
use super::cache::TtlCache;

const DEFAULT_TTL: Duration = Duration::from_secs(30);
const DEFAULT_MAX_ENTRIES: usize = 64;

/// Lista a vitrine pública com normalização de filtros, paginação e cache.
pub struct ListShowcaseUseCase {
    gateway: Arc<dyn ShowcaseGateway>,
    cache: Arc<TtlCache<String, ShowcasePage>>,
}

impl ListShowcaseUseCase {
    pub fn new(
        gateway: Arc<dyn ShowcaseGateway>,
        cache: Arc<TtlCache<String, ShowcasePage>>,
    ) -> Self {
        Self { gateway, cache }
    }

    pub fn with_default_cache(gateway: Arc<dyn ShowcaseGateway>) -> Self {
        Self::new(
            gateway,
            Arc::new(TtlCache::new(DEFAULT_TTL, DEFAULT_MAX_ENTRIES)),
        )
    }

    pub async fn execute(
        &self,
        release: Option<&str>,
        status: Option<&str>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<ShowcasePage> {
        let release = normalize_release_filter(release);
        let status = normalize_status_filter(status);
        let page = page.max(1);
        let per_page = per_page.clamp(1, 100);
        let key = format!("{release:?}|{status:?}|{page}|{per_page}");

        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached);
        }

        let query = ShowcaseQuery {
            release,
            status,
            page,
            per_page,
        };
        let result = self.gateway.list_showcase(&query).await?;
        self.cache.insert(key, result.clone());
        Ok(result)
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }
}

/// Detalhe público de uma ideia com validação local de `IdeaNumber` e cache.
pub struct GetShowcaseEntryUseCase {
    gateway: Arc<dyn ShowcaseGateway>,
    cache: Arc<TtlCache<u8, ShowcaseEntry>>,
}

impl GetShowcaseEntryUseCase {
    pub fn new(gateway: Arc<dyn ShowcaseGateway>, cache: Arc<TtlCache<u8, ShowcaseEntry>>) -> Self {
        Self { gateway, cache }
    }

    pub fn with_default_cache(gateway: Arc<dyn ShowcaseGateway>) -> Self {
        Self::new(
            gateway,
            Arc::new(TtlCache::new(DEFAULT_TTL, DEFAULT_MAX_ENTRIES)),
        )
    }

    pub async fn execute(&self, raw_idea: &str) -> DomainResult<ShowcaseEntry> {
        let idea = IdeaNumber::try_parse(raw_idea)?;
        if let Some(cached) = self.cache.get(&idea.as_u8()) {
            return Ok(cached);
        }
        let entry = self.gateway.get_showcase_entry(idea).await?;
        self.cache.insert(idea.as_u8(), entry.clone());
        Ok(entry)
    }

    pub fn clear_cache(&self) {
        self.cache.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::showcase::application::test_support::{
        arc_showcase, errors, sample_entry, sample_page, FakeShowcaseGateway,
    };

    #[tokio::test]
    async fn list_normalizes_filters_clamps_pagination_and_caches() {
        let gateway = Arc::new(FakeShowcaseGateway::new());
        let cache = Arc::new(TtlCache::new(Duration::from_secs(60), 8));
        let use_case = ListShowcaseUseCase::new(arc_showcase(gateway.clone()), cache);

        let page = use_case
            .execute(Some("MVP"), Some("in_progress"), 0, 1000)
            .await
            .unwrap();
        assert_eq!(page, sample_page());
        assert_eq!(gateway.list_calls(), 1);
        let query = gateway.last_query().expect("query");
        assert_eq!(query.release.as_deref(), Some("Mvp"));
        assert_eq!(query.status.as_deref(), Some("InProgress"));
        assert_eq!(query.page, 1);
        assert_eq!(query.per_page, 100);

        let cached = use_case
            .execute(Some("Mvp"), Some("InProgress"), 1, 100)
            .await
            .unwrap();
        assert_eq!(cached, sample_page());
        assert_eq!(gateway.list_calls(), 1);

        use_case.clear_cache();
        use_case
            .execute(Some("Mvp"), Some("InProgress"), 1, 100)
            .await
            .unwrap();
        assert_eq!(gateway.list_calls(), 2);
    }

    #[tokio::test]
    async fn list_propagates_errors_and_supports_default_cache() {
        let gateway = Arc::new(FakeShowcaseGateway::new());
        gateway.set_list_result(Err(errors(&["invalid release tag"])));
        let use_case = ListShowcaseUseCase::with_default_cache(arc_showcase(gateway));
        let err = use_case
            .execute(Some("nope"), None, 1, 20)
            .await
            .unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "invalid release tag");
    }

    #[tokio::test]
    async fn detail_validates_locally_and_caches_by_number() {
        let gateway = Arc::new(FakeShowcaseGateway::new());
        let cache = Arc::new(TtlCache::new(Duration::from_secs(60), 8));
        let use_case = GetShowcaseEntryUseCase::new(arc_showcase(gateway.clone()), cache);

        let entry = use_case.execute(" 1 ").await.unwrap();
        assert_eq!(entry, sample_entry());
        assert_eq!(gateway.entry_calls(), 1);
        assert_eq!(gateway.last_idea().map(|idea| idea.as_u8()), Some(1));

        use_case.execute("1").await.unwrap();
        assert_eq!(gateway.entry_calls(), 1);

        let err = use_case.execute("99").await.unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "Número de ideia inválido: use um valor entre 1 e 20."
        );
        assert_eq!(gateway.entry_calls(), 1);

        use_case.clear_cache();
        use_case.execute("1").await.unwrap();
        assert_eq!(gateway.entry_calls(), 2);
    }

    #[tokio::test]
    async fn detail_default_cache_and_gateway_error() {
        let gateway = Arc::new(FakeShowcaseGateway::new());
        gateway.set_entry_result(Err(errors(&["showcase entry not found"])));
        let use_case = GetShowcaseEntryUseCase::with_default_cache(arc_showcase(gateway));
        let err = use_case.execute("1").await.unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "showcase entry not found");
    }
}
