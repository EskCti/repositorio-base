use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::entities::{FeatureFlag, FlagAuditEntry};
use super::value_objects::{FlagEnvironment, FlagId, FlagKey, FlagStatus};

/// Página de resultados com metadados de paginação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Filtros da listagem de feature flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlagFilter {
    pub environment: Option<FlagEnvironment>,
    pub status: Option<FlagStatus>,
    pub q: Option<String>,
}

/// Chave canônica de cache/consulta de uma flag: `"{environment}:{key}"`.
pub fn flag_cache_key(environment: FlagEnvironment, key: &FlagKey) -> String {
    format!("{}:{}", environment.as_str(), key.as_str())
}

#[async_trait]
pub trait FeatureFlagRepository: Send + Sync {
    async fn insert(&self, flag: &FeatureFlag) -> DomainResult<()>;
    async fn update(&self, flag: &FeatureFlag) -> DomainResult<()>;
    async fn find_by_id(&self, id: &FlagId) -> DomainResult<Option<FeatureFlag>>;
    async fn find_by_key(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>>;
    async fn list(
        &self,
        filter: &FlagFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FeatureFlag>>;
}

#[async_trait]
pub trait FlagAuditRepository: Send + Sync {
    async fn append(&self, entry: &FlagAuditEntry) -> DomainResult<()>;
    async fn list_by_flag(
        &self,
        flag_id: &FlagId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FlagAuditEntry>>;
}

#[async_trait]
pub trait FlagCachePort: Send + Sync {
    async fn get(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>>;
    async fn set(&self, flag: &FeatureFlag) -> DomainResult<()>;
    async fn invalidate(&self, environment: FlagEnvironment, key: &FlagKey) -> DomainResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_combines_environment_and_key() {
        let key = FlagKey::try_new("checkout-v2").unwrap();
        assert_eq!(
            flag_cache_key(FlagEnvironment::Production, &key),
            "production:checkout-v2"
        );
        assert_eq!(
            flag_cache_key(FlagEnvironment::Staging, &key),
            "staging:checkout-v2"
        );
    }
}
