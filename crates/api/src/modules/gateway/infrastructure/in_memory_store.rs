use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::modules::gateway::domain::ports::{GatewayCachePort, GatewayRateLimitPort};

#[derive(Debug, Clone)]
struct CacheEntry {
    value: String,
    expires_at: Instant,
}

/// Store in-memory para cache (TTL) e rate limit (janela fixa), usado em
/// dev/testes quando `REDIS_URL` não está configurado.
#[derive(Clone, Default)]
pub struct InMemoryGatewayStore {
    cache: Arc<Mutex<HashMap<String, CacheEntry>>>,
    counters: Arc<Mutex<HashMap<String, u32>>>,
}

impl InMemoryGatewayStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl GatewayCachePort for InMemoryGatewayStore {
    async fn get(&self, key: &str) -> DomainResult<Option<String>> {
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        match cache.get(key) {
            Some(entry) if Instant::now() < entry.expires_at => Ok(Some(entry.value.clone())),
            Some(_) => {
                cache.remove(key);
                Ok(None)
            }
            None => Ok(None),
        }
    }

    async fn set(&self, key: &str, value: &str, ttl_seconds: u64) -> DomainResult<()> {
        let expires_at = Instant::now() + Duration::from_secs(ttl_seconds);
        self.cache
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(
                key.to_string(),
                CacheEntry {
                    value: value.to_string(),
                    expires_at,
                },
            );
        Ok(())
    }
}

#[async_trait]
impl GatewayRateLimitPort for InMemoryGatewayStore {
    async fn increment(&self, key: &str, _window_seconds: u64) -> DomainResult<u32> {
        let mut counters = self
            .counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let counter = counters.entry(key.to_string()).or_insert(0);
        *counter = counter.saturating_add(1);
        Ok(*counter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cache_respects_ttl_and_returns_values() {
        let store = InMemoryGatewayStore::new();
        assert!(store.get("missing").await.unwrap().is_none());

        store.set("k", "v", 60).await.unwrap();
        assert_eq!(store.get("k").await.unwrap().as_deref(), Some("v"));

        store.set("expired", "v", 0).await.unwrap();
        assert!(store.get("expired").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn rate_limit_counts_by_key() {
        let store = InMemoryGatewayStore::new();
        assert_eq!(store.increment("a", 60).await.unwrap(), 1);
        assert_eq!(store.increment("a", 60).await.unwrap(), 2);
        assert_eq!(store.increment("b", 60).await.unwrap(), 1);
    }
}
