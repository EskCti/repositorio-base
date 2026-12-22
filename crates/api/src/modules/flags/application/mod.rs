//! Camada de aplicação do módulo Feature Flags (DTOs, use cases e fakes).

pub mod archive_flag;
pub mod create_flag;
pub mod dto;
pub mod evaluate_flag;
pub mod get_flag;
pub mod list_flag_history;
pub mod list_flags;
pub mod update_flag;

pub use archive_flag::ArchiveFlagUseCase;
pub use create_flag::CreateFlagUseCase;
pub use dto::{
    CreateFlagInDTO, EvaluateFlagOutDTO, EvaluateFlagParams, FeatureFlagOutDTO,
    FeatureFlagPageOutDTO, FlagAuditOutDTO, FlagAuditPageOutDTO, ListFlagHistoryParams,
    ListFlagsParams, UpdateFlagInDTO,
};
pub use evaluate_flag::{EvaluateFlagUseCase, EvaluationOutcome};
pub use get_flag::GetFlagUseCase;
pub use list_flag_history::ListFlagHistoryUseCase;
pub use list_flags::ListFlagsUseCase;
pub use update_flag::UpdateFlagUseCase;

#[cfg(test)]
pub mod test_support;

use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::flags::domain::ports::FlagCachePort;
use crate::modules::flags::domain::{FeatureFlag, FLAG_ARCHIVED, FLAG_KEY_CONFLICT};

/// Acumula erros de VOs/validações preservando a lista completa (RN-008).
pub(crate) fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) const FLAG_NOT_FOUND: &str = "flag not found";
pub(crate) const DATABASE_ERROR: &str = "database error";
pub(crate) const FORBIDDEN: &str = "forbidden";

pub(crate) fn flag_not_found() -> DomainErrors {
    DomainErrors::single(FLAG_NOT_FOUND)
}

#[cfg(test)]
pub(crate) fn database_error() -> DomainErrors {
    DomainErrors::single(DATABASE_ERROR)
}

pub(crate) fn forbidden() -> DomainErrors {
    DomainErrors::single(FORBIDDEN)
}

/// Identifica o erro de flag inexistente para mapear para HTTP 404.
pub fn is_flag_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == FLAG_NOT_FOUND)
}

/// Identifica falha de infraestrutura para mapear para HTTP 500.
pub fn is_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
}

/// Identifica violação de RBAC para mapear para HTTP 403.
pub fn is_forbidden(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == FORBIDDEN)
}

/// Identifica conflitos de unicidade/estado para mapear para HTTP 409.
pub fn is_conflict(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == FLAG_KEY_CONFLICT || error.message() == FLAG_ARCHIVED)
}

/// Lista completa de mensagens de erro no envelope `{ "errors": [...] }`.
pub fn message_list(errors: &DomainErrors) -> Vec<String> {
    errors
        .as_slice()
        .iter()
        .map(|error| error.message().to_string())
        .collect()
}

/// Invalida o cache da flag; falhas são logadas e nunca bloqueiam a mutação.
pub(crate) async fn invalidate_flag_cache(cache: &Arc<dyn FlagCachePort>, flag: &FeatureFlag) {
    if let Err(errors) = cache.invalidate(flag.environment(), flag.key()).await {
        tracing::warn!(
            ?errors,
            key = %flag.key().as_str(),
            environment = %flag.environment().as_str(),
            "flag cache invalidation error"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::flags::domain::{FlagEnvironment, FlagKey};

    #[test]
    fn error_helpers_match_only_expected_messages() {
        assert!(is_flag_not_found(&flag_not_found()));
        assert!(is_database_error(&database_error()));
        assert!(is_forbidden(&forbidden()));
        assert!(is_conflict(&DomainErrors::single(FLAG_KEY_CONFLICT)));
        assert!(is_conflict(&DomainErrors::single(FLAG_ARCHIVED)));

        assert!(!is_flag_not_found(&database_error()));
        assert!(!is_database_error(&flag_not_found()));
        assert!(!is_forbidden(&DomainErrors::single("other")));
        assert!(!is_conflict(&forbidden()));
        assert!(!is_conflict(&DomainErrors::single(
            crate::modules::flags::domain::FLAG_KEY_IMMUTABLE
        )));

        let errors = DomainErrors::from(vec![
            shared_kernel::DomainError::validation("first"),
            shared_kernel::DomainError::validation("second"),
        ]);
        assert_eq!(message_list(&errors), vec!["first", "second"]);
    }

    #[test]
    fn accumulate_merges_all_errors() {
        let mut errors = DomainErrors::new();
        assert_eq!(accumulate(Ok::<_, DomainErrors>(7), &mut errors), Some(7));
        assert!(errors.is_empty());

        let found = DomainErrors::single("first");
        let mut multiple = found.clone();
        multiple.extend(DomainErrors::single("second"));
        assert_eq!(accumulate::<u8>(Err(multiple), &mut errors), None);
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[tokio::test]
    async fn cache_invalidation_errors_are_swallowed() {
        use super::test_support::{cache_port, sample_flag, FakeFlagCache};
        let flag = sample_flag("production", "checkout-v2");
        let cache = Arc::new(FakeFlagCache::new());
        cache.fail_invalidate();
        invalidate_flag_cache(&cache_port(cache.clone()), &flag).await;
        assert_eq!(cache.invalidate_calls(), 1);

        let key = FlagKey::try_new("checkout-v2").unwrap();
        assert!(!cache.contains(FlagEnvironment::Production, &key));
    }
}
