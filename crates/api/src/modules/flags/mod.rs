//! Módulo Feature Flags (EP-103): gestão, avaliação com cache e auditoria.
//!
//! Camadas: `domain` (VOs, aggregate, avaliação, portas), `application`
//! (use cases/DTOs), `infrastructure` (cache, repositórios sqlx) e
//! `interfaces::http`.

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::FlagsSettings;
use crate::modules::flags::domain::FlagCachePort;
use crate::modules::flags::infrastructure::InMemoryFlagCache;

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

/// Dependências compartilhadas do módulo Feature Flags mantidas no `AppState`.
#[derive(Clone)]
pub struct FlagsRuntime {
    pub settings: FlagsSettings,
    pub cache: Arc<dyn FlagCachePort>,
}

impl std::fmt::Debug for FlagsRuntime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FlagsRuntime")
            .field("settings", &self.settings)
            .finish()
    }
}

impl FlagsRuntime {
    /// Cria o runtime com um cache in-memory novo conforme o TTL configurado.
    pub fn new(settings: FlagsSettings) -> Self {
        let cache = Arc::new(InMemoryFlagCache::new(settings.cache_ttl_seconds));
        Self { settings, cache }
    }

    pub fn with_cache(settings: FlagsSettings, cache: Arc<dyn FlagCachePort>) -> Self {
        Self { settings, cache }
    }

    /// Cria o runtime completo (repositórios são montados sob demanda a partir
    /// do pool, seguindo o padrão do `BulkRuntime`).
    pub fn from_pool(settings: FlagsSettings, _pool: PgPool) -> Self {
        Self::new(settings)
    }
}

impl Default for FlagsRuntime {
    fn default() -> Self {
        Self::new(FlagsSettings::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn runtime_builds_cache_with_settings_ttl() {
        let runtime = FlagsRuntime::new(FlagsSettings {
            cache_ttl_seconds: 0,
        });
        assert_eq!(runtime.settings.cache_ttl_seconds, 0);
        assert_eq!(FlagsRuntime::default().settings, FlagsSettings::default());

        let db = PgPool::connect_lazy("postgres://postgres:postgres@localhost:5432/portfolio_base")
            .expect("lazy pool");
        let from_pool = FlagsRuntime::from_pool(
            FlagsSettings {
                cache_ttl_seconds: 15,
            },
            db,
        );
        assert_eq!(from_pool.settings.cache_ttl_seconds, 15);
    }
}
