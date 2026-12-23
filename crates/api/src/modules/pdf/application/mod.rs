//! Camada de aplicação do módulo PDF (DTOs, use cases e helpers de erro).

pub mod custom_report;
pub mod dto;
pub mod portfolio_report;

pub use custom_report::{build_custom_report, GenerateCustomReportUseCase};
pub use dto::{CustomReportInDTO, PortfolioReportParams, SectionInDTO, TableInDTO};
pub use portfolio_report::{build_portfolio_report, GeneratePortfolioReportUseCase};

use shared_kernel::DomainErrors;

use crate::modules::pdf::domain::DATABASE_ERROR;

/// Identifica falha de infraestrutura para mapear para HTTP 500.
pub fn is_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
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
    use shared_kernel::DomainError;

    #[test]
    fn error_helpers_classify_database_and_messages() {
        let db = DomainErrors::single(DATABASE_ERROR);
        assert!(is_database_error(&db));
        assert_eq!(message_list(&db), vec!["database error"]);

        let validation = DomainErrors::from(vec![
            DomainError::validation("first"),
            DomainError::validation("second"),
        ]);
        assert!(!is_database_error(&validation));
        assert_eq!(message_list(&validation), vec!["first", "second"]);
    }
}
