//! Adapters de infraestrutura do módulo Feature Flags (cache in-memory e
//! repositórios sqlx).

pub mod cache;
pub mod sqlx_feature_flag_repository;
pub mod sqlx_flag_audit_repository;

pub use cache::InMemoryFlagCache;
pub use sqlx_feature_flag_repository::SqlxFeatureFlagRepository;
pub use sqlx_flag_audit_repository::SqlxFlagAuditRepository;
