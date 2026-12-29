//! Camada de aplicação do BC-02 Showcase (use cases, DTOs e queries).

pub mod dto;
pub mod list_showcase;
pub mod protheus_track;
pub mod seed_showcase;
pub mod update_showcase_entry;

#[cfg(test)]
pub mod test_support;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::IdeaNumber;

/// Acumula um resultado de VO, estendendo a lista completa de erros (RN-008).
pub(crate) fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) const ENTRY_NOT_FOUND: &str = "showcase entry not found";

pub(crate) fn entry_not_found() -> DomainErrors {
    DomainErrors::single(ENTRY_NOT_FOUND)
}

/// Identifica o erro de "entrada não encontrada" para mapear para HTTP 404.
pub(crate) fn is_entry_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == ENTRY_NOT_FOUND)
}

pub(crate) fn project_ref_not_found() -> DomainErrors {
    DomainErrors::single("project ref not found")
}

pub(crate) const DATABASE_ERROR: &str = "database error";

/// Indica falha de infraestrutura (deve mapear para HTTP 500, não 400).
pub(crate) fn is_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
}

/// Parseia o path `{idea}` para `IdeaNumber` (1..=24).
pub fn parse_idea_number(raw: &str) -> DomainResult<IdeaNumber> {
    IdeaNumber::parse(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_helpers_and_accumulate() {
        assert_eq!(
            entry_not_found().as_slice()[0].message(),
            "showcase entry not found"
        );
        assert!(is_entry_not_found(&entry_not_found()));
        assert!(!is_entry_not_found(&project_ref_not_found()));
        assert_eq!(
            project_ref_not_found().as_slice()[0].message(),
            "project ref not found"
        );

        let mut errors = DomainErrors::new();
        let value: Option<u32> = accumulate(Ok(1), &mut errors);
        assert_eq!(value, Some(1));
        assert!(errors.is_empty());

        let value: Option<u32> = accumulate(Err(DomainErrors::single("boom")), &mut errors);
        assert!(value.is_none());
        assert_eq!(errors.as_slice().len(), 1);
    }

    #[test]
    fn database_error_helper_matches_only_database_message() {
        let errors = DomainErrors::single(DATABASE_ERROR);
        assert!(is_database_error(&errors));
        assert!(!is_database_error(&entry_not_found()));
    }

    #[test]
    fn parse_idea_number_validates_range() {
        assert_eq!(parse_idea_number("20").unwrap().as_u8(), 20);
        assert_eq!(parse_idea_number("24").unwrap().as_u8(), 24);
        assert!(parse_idea_number("25").is_err());
        assert!(parse_idea_number("0").is_err());
        assert!(parse_idea_number("abc").is_err());
    }
}
