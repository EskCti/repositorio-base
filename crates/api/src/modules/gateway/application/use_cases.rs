//! Use cases do Gateway: rate limit → cache → ACL upstream.

use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde::Serialize;
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::config::GatewaySettings;
use crate::modules::gateway::domain::ports::{GatewayStore, ProtheusGatewayPort};

use super::dto::{CustomersPageOutDTO, OrdersPageOutDTO};
use super::policy::{cache_key, current_unix_seconds, rate_limit_key, window_start};

pub const RATE_LIMIT_EXCEEDED: &str = "rate limit exceeded";
pub const UPSTREAM_UNAVAILABLE: &str = "upstream unavailable";
pub const RATE_LIMITER_UNAVAILABLE: &str = "rate limiter unavailable";

pub fn rate_limit_exceeded() -> DomainErrors {
    DomainErrors::single(RATE_LIMIT_EXCEEDED)
}

pub fn upstream_unavailable() -> DomainErrors {
    DomainErrors::single(UPSTREAM_UNAVAILABLE)
}

pub fn rate_limiter_unavailable() -> DomainErrors {
    DomainErrors::single(RATE_LIMITER_UNAVAILABLE)
}

pub fn is_rate_limit_exceeded(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == RATE_LIMIT_EXCEEDED)
}

pub fn is_upstream_unavailable(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == UPSTREAM_UNAVAILABLE)
}

pub fn is_rate_limiter_unavailable(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == RATE_LIMITER_UNAVAILABLE)
}

pub fn message_list(errors: &DomainErrors) -> Vec<String> {
    errors
        .as_slice()
        .iter()
        .map(|error| error.message().to_string())
        .collect()
}

/// Resultado de consulta com indicador de cache para o header `X-Cache`.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryOutcome<T> {
    pub data: T,
    pub cache_hit: bool,
}

async fn enforce_rate_limit(
    store: &Arc<dyn GatewayStore>,
    settings: &GatewaySettings,
    sub: Uuid,
) -> DomainResult<()> {
    let now = current_unix_seconds();
    let window = settings.rate_limit_window_seconds.max(1);
    let key = rate_limit_key(sub, window_start(now, window));
    let count = store.increment(&key, window).await.map_err(|errors| {
        tracing::error!(?errors, "gateway rate limit store error");
        rate_limiter_unavailable()
    })?;
    if count > settings.rate_limit_max {
        return Err(rate_limit_exceeded());
    }
    Ok(())
}

async fn read_cache<T: DeserializeOwned>(store: &Arc<dyn GatewayStore>, key: &str) -> Option<T> {
    match store.get(key).await {
        Ok(Some(raw)) => match serde_json::from_str::<T>(&raw) {
            Ok(value) => Some(value),
            Err(error) => {
                tracing::warn!(%error, "gateway cache decode error; treating as miss");
                None
            }
        },
        Ok(None) => None,
        Err(errors) => {
            tracing::warn!(?errors, "gateway cache read error; treating as miss");
            None
        }
    }
}

async fn write_cache<T: Serialize>(
    store: &Arc<dyn GatewayStore>,
    key: &str,
    value: &T,
    ttl_seconds: u64,
) {
    if ttl_seconds == 0 {
        return;
    }
    match serde_json::to_string(value) {
        Ok(serialized) => {
            if let Err(errors) = store.set(key, &serialized, ttl_seconds).await {
                tracing::warn!(
                    ?errors,
                    "gateway cache write error; continuing without cache"
                );
            }
        }
        Err(error) => {
            tracing::warn!(%error, "gateway cache encode error; continuing without cache")
        }
    }
}

/// Consulta autenticada de pedidos do Protheus mock.
pub struct GetProtheusOrdersUseCase {
    protheus: Arc<dyn ProtheusGatewayPort>,
    store: Arc<dyn GatewayStore>,
    settings: GatewaySettings,
}

impl GetProtheusOrdersUseCase {
    pub fn new(
        protheus: Arc<dyn ProtheusGatewayPort>,
        store: Arc<dyn GatewayStore>,
        settings: GatewaySettings,
    ) -> Self {
        Self {
            protheus,
            store,
            settings,
        }
    }

    pub async fn execute(
        &self,
        sub: Uuid,
        query: &str,
    ) -> DomainResult<QueryOutcome<OrdersPageOutDTO>> {
        enforce_rate_limit(&self.store, &self.settings, sub).await?;
        let key = cache_key("protheus/pedidos", query);
        if let Some(cached) = read_cache::<OrdersPageOutDTO>(&self.store, &key).await {
            return Ok(QueryOutcome {
                data: cached,
                cache_hit: true,
            });
        }
        let page = self.protheus.fetch_orders().await.map_err(|errors| {
            tracing::error!(?errors, "protheus orders upstream error");
            upstream_unavailable()
        })?;
        let dto = OrdersPageOutDTO::from_domain(page);
        write_cache(&self.store, &key, &dto, self.settings.cache_ttl_seconds).await;
        Ok(QueryOutcome {
            data: dto,
            cache_hit: false,
        })
    }
}

/// Consulta autenticada de clientes do Protheus mock.
pub struct GetProtheusCustomersUseCase {
    protheus: Arc<dyn ProtheusGatewayPort>,
    store: Arc<dyn GatewayStore>,
    settings: GatewaySettings,
}

impl GetProtheusCustomersUseCase {
    pub fn new(
        protheus: Arc<dyn ProtheusGatewayPort>,
        store: Arc<dyn GatewayStore>,
        settings: GatewaySettings,
    ) -> Self {
        Self {
            protheus,
            store,
            settings,
        }
    }

    pub async fn execute(
        &self,
        sub: Uuid,
        query: &str,
    ) -> DomainResult<QueryOutcome<CustomersPageOutDTO>> {
        enforce_rate_limit(&self.store, &self.settings, sub).await?;
        let key = cache_key("protheus/clientes", query);
        if let Some(cached) = read_cache::<CustomersPageOutDTO>(&self.store, &key).await {
            return Ok(QueryOutcome {
                data: cached,
                cache_hit: true,
            });
        }
        let page = self.protheus.fetch_customers().await.map_err(|errors| {
            tracing::error!(?errors, "protheus customers upstream error");
            upstream_unavailable()
        })?;
        let dto = CustomersPageOutDTO::from_domain(page);
        write_cache(&self.store, &key, &dto, self.settings.cache_ttl_seconds).await;
        Ok(QueryOutcome {
            data: dto,
            cache_hit: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::collections::HashMap;
    use std::sync::Mutex;

    use crate::modules::gateway::domain::ports::{GatewayCachePort, GatewayRateLimitPort};
    use crate::modules::gateway::domain::{Customer, CustomersPage, Order, OrdersPage};

    #[derive(Default)]
    struct FakeStore {
        cache: Mutex<HashMap<String, String>>,
        counters: Mutex<HashMap<String, u32>>,
        fail_get: bool,
        fail_set: bool,
        fail_increment: bool,
    }

    #[async_trait]
    impl GatewayCachePort for FakeStore {
        async fn get(&self, key: &str) -> DomainResult<Option<String>> {
            if self.fail_get {
                return Err(DomainErrors::single("cache down"));
            }
            Ok(self.cache.lock().expect("cache lock").get(key).cloned())
        }

        async fn set(&self, key: &str, value: &str, _ttl: u64) -> DomainResult<()> {
            if self.fail_set {
                return Err(DomainErrors::single("cache down"));
            }
            self.cache
                .lock()
                .expect("cache lock")
                .insert(key.to_string(), value.to_string());
            Ok(())
        }
    }

    #[async_trait]
    impl GatewayRateLimitPort for FakeStore {
        async fn increment(&self, key: &str, _window: u64) -> DomainResult<u32> {
            if self.fail_increment {
                return Err(DomainErrors::single("redis down"));
            }
            let mut counters = self.counters.lock().expect("counter lock");
            let counter = counters.entry(key.to_string()).or_default();
            *counter += 1;
            Ok(*counter)
        }
    }

    struct FakeProtheus {
        fail: bool,
        calls: Mutex<u32>,
    }

    impl FakeProtheus {
        fn ok() -> Self {
            Self {
                fail: false,
                calls: Mutex::new(0),
            }
        }

        fn failing() -> Self {
            Self {
                fail: true,
                calls: Mutex::new(0),
            }
        }

        fn calls(&self) -> u32 {
            *self.calls.lock().expect("calls lock")
        }
    }

    #[async_trait]
    impl ProtheusGatewayPort for FakeProtheus {
        async fn fetch_orders(&self) -> DomainResult<OrdersPage> {
            *self.calls.lock().expect("calls lock") += 1;
            if self.fail {
                return Err(DomainErrors::single("upstream down"));
            }
            Ok(OrdersPage {
                page: 1,
                total_pages: 1,
                orders: vec![Order {
                    number: "C000001".into(),
                    branch: "01".into(),
                    customer_code: "000001".into(),
                    store: "01".into(),
                    issue_date: "2026-12-01".into(),
                    total_value: 10.0,
                    status: "Aprovado".into(),
                    items: Vec::new(),
                }],
            })
        }

        async fn fetch_customers(&self) -> DomainResult<CustomersPage> {
            *self.calls.lock().expect("calls lock") += 1;
            if self.fail {
                return Err(DomainErrors::single("upstream down"));
            }
            Ok(CustomersPage {
                page: 1,
                total_pages: 1,
                customers: vec![Customer {
                    code: "000001".into(),
                    store: "01".into(),
                    name: "ACME".into(),
                    tax_id: "123".into(),
                    city: "Sao Paulo".into(),
                    state: "SP".into(),
                    status: "Ativo".into(),
                }],
            })
        }
    }

    fn settings() -> GatewaySettings {
        GatewaySettings {
            rate_limit_max: 10,
            rate_limit_window_seconds: 60,
            cache_ttl_seconds: 30,
            ..GatewaySettings::default()
        }
    }

    #[tokio::test]
    async fn orders_uses_cache_on_second_call() {
        let protheus = Arc::new(FakeProtheus::ok());
        let store = Arc::new(FakeStore::default());
        let use_case = GetProtheusOrdersUseCase::new(protheus.clone(), store, settings());
        let sub = Uuid::new_v4();

        let first = use_case.execute(sub, "").await.unwrap();
        assert!(!first.cache_hit);
        assert_eq!(first.data.orders[0].number, "C000001");
        assert_eq!(protheus.calls(), 1);

        let second = use_case.execute(sub, "").await.unwrap();
        assert!(second.cache_hit);
        assert_eq!(second.data, first.data);
        assert_eq!(protheus.calls(), 1);
    }

    #[tokio::test]
    async fn customers_uses_cache_and_respects_query_in_key() {
        let protheus = Arc::new(FakeProtheus::ok());
        let store = Arc::new(FakeStore::default());
        let use_case = GetProtheusCustomersUseCase::new(protheus.clone(), store, settings());
        let sub = Uuid::new_v4();

        let first = use_case.execute(sub, "b=2&a=1").await.unwrap();
        assert!(!first.cache_hit);
        assert_eq!(first.data.customers[0].name, "ACME");
        let second = use_case.execute(sub, "a=1&b=2").await.unwrap();
        assert!(second.cache_hit);
        let other_query = use_case.execute(sub, "a=2").await.unwrap();
        assert!(!other_query.cache_hit);
        assert_eq!(protheus.calls(), 2);
    }

    #[tokio::test]
    async fn rate_limit_blocks_after_max_and_isolates_users() {
        let protheus = Arc::new(FakeProtheus::ok());
        let store = Arc::new(FakeStore::default());
        let limited = GatewaySettings {
            rate_limit_max: 1,
            ..settings()
        };
        let use_case = GetProtheusOrdersUseCase::new(protheus.clone(), store, limited);
        let first_user = Uuid::new_v4();
        let second_user = Uuid::new_v4();

        use_case.execute(first_user, "").await.unwrap();
        let errors = use_case.execute(first_user, "").await.unwrap_err();
        assert!(is_rate_limit_exceeded(&errors));
        assert_eq!(errors.as_slice()[0].message(), "rate limit exceeded");

        use_case.execute(second_user, "").await.unwrap();
        assert_eq!(protheus.calls(), 1);
    }

    #[tokio::test]
    async fn upstream_failure_returns_upstream_error() {
        let protheus = Arc::new(FakeProtheus::failing());
        let store = Arc::new(FakeStore::default());
        let orders = GetProtheusOrdersUseCase::new(protheus.clone(), store.clone(), settings());
        let errors = orders.execute(Uuid::new_v4(), "").await.unwrap_err();
        assert!(is_upstream_unavailable(&errors));

        let customers = GetProtheusCustomersUseCase::new(protheus, store, settings());
        let errors = customers.execute(Uuid::new_v4(), "").await.unwrap_err();
        assert!(is_upstream_unavailable(&errors));
    }

    #[tokio::test]
    async fn cache_and_rate_limit_store_errors_are_handled() {
        let protheus = Arc::new(FakeProtheus::ok());
        let failing_rate = Arc::new(FakeStore {
            fail_increment: true,
            ..FakeStore::default()
        });
        let orders = GetProtheusOrdersUseCase::new(protheus.clone(), failing_rate, settings());
        let errors = orders.execute(Uuid::new_v4(), "").await.unwrap_err();
        assert!(is_rate_limiter_unavailable(&errors));

        let degraded = Arc::new(FakeStore {
            fail_get: true,
            fail_set: true,
            ..FakeStore::default()
        });
        let orders = GetProtheusOrdersUseCase::new(protheus.clone(), degraded.clone(), settings());
        let result = orders.execute(Uuid::new_v4(), "").await.unwrap();
        assert!(!result.cache_hit);
        assert_eq!(protheus.calls(), 1);

        let customers = GetProtheusCustomersUseCase::new(protheus, degraded, settings());
        assert!(
            !customers
                .execute(Uuid::new_v4(), "")
                .await
                .unwrap()
                .cache_hit
        );
    }

    #[tokio::test]
    async fn cache_ttl_zero_skips_writes_and_corrupt_cache_is_miss() {
        let protheus = Arc::new(FakeProtheus::ok());
        let store = Arc::new(FakeStore::default());
        store
            .cache
            .lock()
            .unwrap()
            .insert("gateway:cache:protheus/pedidos".into(), "{bad".into());
        let no_ttl = GatewaySettings {
            cache_ttl_seconds: 0,
            ..settings()
        };
        let use_case = GetProtheusOrdersUseCase::new(protheus.clone(), store.clone(), no_ttl);
        let outcome = use_case.execute(Uuid::new_v4(), "").await.unwrap();
        assert!(!outcome.cache_hit);
        assert_eq!(
            store
                .cache
                .lock()
                .unwrap()
                .get("gateway:cache:protheus/pedidos")
                .map(String::as_str),
            Some("{bad")
        );
    }

    #[test]
    fn error_helpers_and_messages() {
        let errors = rate_limit_exceeded();
        assert!(is_rate_limit_exceeded(&errors));
        assert!(!is_upstream_unavailable(&errors));
        assert_eq!(message_list(&errors), vec!["rate limit exceeded"]);
        assert!(is_upstream_unavailable(&upstream_unavailable()));
        assert!(is_rate_limiter_unavailable(&rate_limiter_unavailable()));
    }
}
