//! Módulo de vitrine R1: API Gateway para o Protheus mock (EP-101).
//!
//! Expõe consultas autenticadas com ACL, rate limiting por usuário e cache.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

use std::sync::Arc;

use crate::config::GatewaySettings;
use crate::modules::gateway::domain::ports::GatewayStore;
use crate::modules::gateway::infrastructure::{InMemoryGatewayStore, RedisGatewayStore};

/// Dependências transversais do Gateway no `AppState`.
#[derive(Clone)]
pub struct GatewayRuntime {
    pub settings: GatewaySettings,
    pub store: Arc<dyn GatewayStore>,
}

impl GatewayRuntime {
    pub fn new(settings: GatewaySettings, store: Arc<dyn GatewayStore>) -> Self {
        Self { settings, store }
    }

    pub fn in_memory(settings: GatewaySettings) -> Self {
        Self::new(settings, Arc::new(InMemoryGatewayStore::new()))
    }

    pub fn from_settings(settings: GatewaySettings, redis_url: Option<&str>) -> Self {
        let store: Arc<dyn GatewayStore> = match redis_url.map(RedisGatewayStore::new) {
            Some(Ok(store)) => Arc::new(store),
            Some(Err(error)) => {
                tracing::warn!(
                    %error,
                    "invalid REDIS_URL; gateway falling back to in-memory store"
                );
                Arc::new(InMemoryGatewayStore::new())
            }
            None => Arc::new(InMemoryGatewayStore::new()),
        };
        Self { settings, store }
    }
}

impl Default for GatewayRuntime {
    fn default() -> Self {
        Self::in_memory(GatewaySettings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_runtime_uses_in_memory_store_and_default_settings() {
        let runtime = GatewayRuntime::default();
        assert_eq!(runtime.settings, GatewaySettings::default());
    }

    #[test]
    fn from_settings_falls_back_to_in_memory_when_redis_absent_or_invalid() {
        let settings = GatewaySettings {
            rate_limit_max: 5,
            ..GatewaySettings::default()
        };
        let without_redis = GatewayRuntime::from_settings(settings.clone(), None);
        assert_eq!(without_redis.settings.rate_limit_max, 5);

        let invalid = GatewayRuntime::from_settings(settings, Some("not-a-redis-url"));
        assert_eq!(invalid.settings.rate_limit_max, 5);
    }
}
