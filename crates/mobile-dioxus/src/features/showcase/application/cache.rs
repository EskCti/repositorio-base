use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Cache em memória com TTL e limite de entradas para leituras públicas.
pub struct TtlCache<K, V> {
    entries: Mutex<BTreeMap<K, (V, Instant)>>,
    ttl: Duration,
    max_entries: usize,
}

impl<K: Ord + Clone, V: Clone> TtlCache<K, V> {
    pub fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            entries: Mutex::new(BTreeMap::new()),
            ttl,
            max_entries,
        }
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let mut entries = self.entries.lock().expect("ttl cache lock");
        let (value, inserted_at) = entries.get(key)?;
        if inserted_at.elapsed() >= self.ttl {
            entries.remove(key);
            return None;
        }
        Some(value.clone())
    }

    pub fn insert(&self, key: K, value: V) {
        if self.max_entries == 0 || self.ttl.is_zero() {
            return;
        }
        let mut entries = self.entries.lock().expect("ttl cache lock");
        if !entries.contains_key(&key) && entries.len() >= self.max_entries {
            if let Some(oldest) = entries.keys().next().cloned() {
                entries.remove(&oldest);
            }
        }
        entries.insert(key, (value, Instant::now()));
    }

    pub fn clear(&self) {
        self.entries.lock().expect("ttl cache lock").clear();
    }

    pub fn len(&self) -> usize {
        self.entries.lock().expect("ttl cache lock").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_gets_and_clears() {
        let cache = TtlCache::new(Duration::from_secs(60), 2);
        assert!(cache.is_empty());
        cache.insert("a".to_string(), 1);
        assert_eq!(cache.get(&"a".to_string()), Some(1));
        assert_eq!(cache.len(), 1);
        cache.clear();
        assert!(cache.get(&"a".to_string()).is_none());
        assert!(cache.is_empty());
    }

    #[test]
    fn expires_entries_after_ttl() {
        let cache = TtlCache::new(Duration::ZERO, 2);
        cache.insert("a".to_string(), 1);
        assert_eq!(cache.get(&"a".to_string()), None);
        assert!(cache.is_empty());

        let cache = TtlCache::new(Duration::from_secs(60), 2);
        cache.insert("a".to_string(), 1);
        assert_eq!(cache.get(&"a".to_string()), Some(1));
    }

    #[test]
    fn evicts_oldest_entry_when_limit_is_reached() {
        let cache = TtlCache::new(Duration::from_secs(60), 2);
        cache.insert("a".to_string(), 1);
        cache.insert("b".to_string(), 2);
        cache.insert("c".to_string(), 3);
        assert_eq!(cache.len(), 2);
        assert!(cache.get(&"a".to_string()).is_none());
        assert_eq!(cache.get(&"b".to_string()), Some(2));
        assert_eq!(cache.get(&"c".to_string()), Some(3));
    }

    #[test]
    fn zero_capacity_ignores_inserts_and_reinsert_does_not_evict() {
        let cache = TtlCache::<String, i32>::new(Duration::from_secs(60), 0);
        cache.insert("a".to_string(), 1);
        assert!(cache.is_empty());

        let cache = TtlCache::new(Duration::from_secs(60), 1);
        cache.insert("a".to_string(), 1);
        cache.insert("a".to_string(), 2);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(&"a".to_string()), Some(2));
    }
}
