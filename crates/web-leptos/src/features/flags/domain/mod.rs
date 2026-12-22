//! Domínio (DTO espelho + filtros/formulários) de Feature Flags no cliente.

mod forms;
mod models;

pub use forms::{
    optional_filter, parse_subjects, subjects_to_text, CreateFlagForm, FlagFilter, UpdateFlagForm,
};
pub use models::{
    FeatureFlag, FeatureFlagPage, FlagAuditEntry, FlagAuditPage, FlagEnvironment, FlagEvaluation,
    FlagStatus,
};
