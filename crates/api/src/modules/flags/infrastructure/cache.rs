use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::modules::flags::domain::{
    flag_cache_key, FeatureFlag, FlagCachePort, FlagEnvironment, FlagKey,
};

#[derive(Debug, Clone)]
struct CacheEntry {
    flag: FeatureFlag,
    expires_at: Instant,
}

/// Cache in-memory da definição de flags, com TTL por processo e invalidação
/// por `(environment, key)`. `ttl_seconds == 0` desativa o cache.
#[derive(Clone)]
pub struct InMemoryFlagCache {
    ttl_seconds: u64,
    entries: Arc<Mutex<HashMap<String, CacheEntry>>>,
}

impl InMemoryFlagCache {
    pub fn new(ttl_seconds: u64) -> Self {
        Self {
            ttl_seconds,
            entries: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn ttl_seconds(&self) -> u64 {
        self.ttl_seconds
    }
}

#[async_trait]
impl FlagCachePort for InMemoryFlagCache {
    async fn get(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>> {
        if self.ttl_seconds == 0 {
            return Ok(None);
        }
        let cache_key = flag_cache_key(environment, key);
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        match entries.get(&cache_key) {
            Some(entry) if Instant::now() < entry.expires_at => Ok(Some(entry.flag.clone())),
            Some(_) => {
                entries.remove(&cache_key);
                Ok(None)
            }
            None => Ok(None),
        }
    }

    async fn set(&self, flag: &FeatureFlag) -> DomainResult<()> {
        if self.ttl_seconds == 0 {
            return Ok(());
        }
        let expires_at = Instant::now() + Duration::from_secs(self.ttl_seconds);
        self.entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(
                flag_cache_key(flag.environment(), flag.key()),
                CacheEntry {
                    flag: flag.clone(),
                    expires_at,
                },
            );
        Ok(())
    }

    async fn invalidate(&self, environment: FlagEnvironment, key: &FlagKey) -> DomainResult<()> {
        self.entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(&flag_cache_key(environment, key));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    use super::*;
    use crate::modules::flags::domain::{
        CreateFlagParams, FeatureFlag, FlagId, FlagKey, FlagStatus,
    };

    fn sample_flag(environment: &str, key: &str) -> FeatureFlag {
        FeatureFlag::create(
            FlagId::new_v4(),
            CreateFlagParams {
                key: key.into(),
                environment: environment.into(),
                name: "Checkout V2".into(),
                description: None,
                enabled: true,
                rollout_percentage: 100,
                target_subjects: vec![],
            },
            Uuid::new_v4(),
            Utc.with_ymd_and_hms(2026, 12, 20, 10, 0, 0).unwrap(),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn miss_set_hit_and_invalidate() {
        let cache = InMemoryFlagCache::new(30);
        let key = FlagKey::try_new("checkout-v2").unwrap();
        assert_eq!(cache.ttl_seconds(), 30);
        assert!(cache
            .get(FlagEnvironment::Production, &key)
            .await
            .unwrap()
            .is_none());

        let flag = sample_flag("production", "checkout-v2");
        cache.set(&flag).await.unwrap();
        let cached = cache
            .get(FlagEnvironment::Production, &key)
            .await
            .unwrap()
            .expect("cached flag");
        assert_eq!(cached.key().as_str(), "checkout-v2");
        assert_eq!(cached.status(), FlagStatus::Active);

        // Outro ambiente não colide na chave composta.
        assert!(cache
            .get(FlagEnvironment::Staging, &key)
            .await
            .unwrap()
            .is_none());

        cache
            .invalidate(FlagEnvironment::Production, &key)
            .await
            .unwrap();
        assert!(cache
            .get(FlagEnvironment::Production, &key)
            .await
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn ttl_zero_disables_cache() {
        let cache = InMemoryFlagCache::new(0);
        let flag = sample_flag("production", "checkout-v2");
        cache.set(&flag).await.unwrap();
        assert!(cache
            .get(FlagEnvironment::Production, flag.key())
            .await
            .unwrap()
            .is_none());
        cache
            .invalidate(FlagEnvironment::Production, flag.key())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn expired_entry_is_a_miss_and_removed() {
        let cache = InMemoryFlagCache::new(60);
        let flag = sample_flag("production", "checkout-v2");
        cache.set(&flag).await.unwrap();

        let cache_key = flag_cache_key(FlagEnvironment::Production, flag.key());
        {
            let mut entries = cache.entries.lock().unwrap();
            entries
                .get_mut(&cache_key)
                .expect("entry present")
                .expires_at = Instant::now() - Duration::from_secs(1);
        }

        assert!(cache
            .get(FlagEnvironment::Production, flag.key())
            .await
            .unwrap()
            .is_none());
        assert!(!cache.entries.lock().unwrap().contains_key(&cache_key));
    }
}
