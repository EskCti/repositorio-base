//! Camada de domínio do módulo Feature Flags (EP-103).
//!
//! VOs, aggregate `FeatureFlag`, avaliação determinística, política RBAC local
//! e portas. Sem Axum, sqlx ou reqwest: a validação acumula todos os erros
//! (RN-008).

pub mod entities;
pub mod evaluation;
pub mod policy;
pub mod ports;
pub mod value_objects;

/// Erros de domínio compartilhados com a camada de aplicação/infraestrutura.
pub const FLAG_ARCHIVED: &str = "flag is archived";
pub const FLAG_KEY_CONFLICT: &str = "flag key already exists";
pub const FLAG_KEY_IMMUTABLE: &str = "flag key is immutable";
pub const FLAG_ENVIRONMENT_IMMUTABLE: &str = "flag environment is immutable";

pub use entities::{CreateFlagParams, FeatureFlag, FlagAction, FlagAuditEntry, UpdateFlagParams};
pub use evaluation::{
    evaluate_flag, normalize_subject, rollout_bucket, Evaluation, EvaluationReason,
};
pub use policy::FlagsPolicy;
pub use ports::{
    flag_cache_key, FeatureFlagRepository, FlagAuditRepository, FlagCachePort, FlagFilter, Page,
};
pub use value_objects::{
    FlagDescription, FlagEnvironment, FlagId, FlagKey, FlagName, FlagStatus, RolloutPercentage,
    TargetSubject, TargetSubjects,
};
