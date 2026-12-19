//! Camada de aplicação do Bulk Process (DTOS, use cases e fakes de teste).

pub mod create_bulk_job;
pub mod dto;
pub mod get_bulk_job;
pub mod list_bulk_job_errors;
pub mod list_bulk_jobs;
pub mod process_bulk_job;

pub use create_bulk_job::{CreateBulkJobInput, CreateBulkJobUseCase};
pub use dto::{
    BulkJobCreatedOutDTO, BulkJobOutDTO, BulkJobPageOutDTO, BulkRowErrorOutDTO,
    BulkRowErrorPageOutDTO, ListBulkJobErrorsParams, ListBulkJobsParams,
};
pub use get_bulk_job::GetBulkJobUseCase;
pub use list_bulk_job_errors::ListBulkJobErrorsUseCase;
pub use list_bulk_jobs::ListBulkJobsUseCase;
pub use process_bulk_job::{BulkJobProcessor, ProcessBulkJobUseCase};

#[cfg(test)]
pub mod test_support;

use shared_kernel::{DomainErrors, DomainResult};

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

pub(crate) const JOB_NOT_FOUND: &str = "bulk job not found";
pub(crate) const DATABASE_ERROR: &str = "database error";
pub(crate) const FILE_TOO_LARGE_PREFIX: &str = "file exceeds maximum size";

pub(crate) fn job_not_found() -> DomainErrors {
    DomainErrors::single(JOB_NOT_FOUND)
}

pub(crate) fn database_error() -> DomainErrors {
    DomainErrors::single(DATABASE_ERROR)
}

pub(crate) fn file_too_large(max_file_bytes: usize) -> DomainErrors {
    DomainErrors::single(format!("{FILE_TOO_LARGE_PREFIX} of {max_file_bytes} bytes"))
}

/// Identifica o erro de job inexistente para mapear para HTTP 404.
pub fn is_job_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == JOB_NOT_FOUND)
}

/// Identifica falha de infraestrutura para mapear para HTTP 500.
pub fn is_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
}

/// Identifica arquivo acima do limite para mapear para HTTP 413.
pub fn is_file_too_large(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message().starts_with(FILE_TOO_LARGE_PREFIX))
}

/// Lista completa de mensagens de erro no envelope `{ "errors": [...] }`.
pub fn message_list(errors: &DomainErrors) -> Vec<String> {
    errors
        .as_slice()
        .iter()
        .map(|error| error.message().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_helpers_match_only_expected_messages() {
        assert!(is_job_not_found(&job_not_found()));
        assert!(is_database_error(&database_error()));

        let large = file_too_large(1024);
        assert_eq!(
            large.as_slice()[0].message(),
            "file exceeds maximum size of 1024 bytes"
        );
        assert!(is_file_too_large(&large));

        assert!(!is_job_not_found(&database_error()));
        assert!(!is_database_error(&job_not_found()));
        assert!(!is_file_too_large(&DomainErrors::single("other")));
        assert_eq!(message_list(&large), vec![large.as_slice()[0].message()]);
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
}
