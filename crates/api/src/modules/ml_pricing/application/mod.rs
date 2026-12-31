//! Camada de aplicação do BC-04 `ml-pricing` (DTOs, use cases, queries e fakes).

pub mod create_offer;
pub mod delete_offer;
pub mod dto;
pub mod get_offer;
pub mod import_offers;
pub mod list_divergences;
pub mod list_offers;
pub mod simulate_pricing;
pub mod update_offer;

pub use create_offer::CreateOfferUseCase;
pub use delete_offer::DeleteOfferUseCase;
pub use dto::{
    DivergenceItemDTO, DivergenceOutDTO, DivergenceReportDTO, ImportRowErrorDTO,
    ListDivergencesParams, ListOffersParams, OfferImportReportDTO, OfferInDTO, OfferOutDTO,
    OfferPageOutDTO, OfferSummaryDTO, PricingImportForm, PricingOutDTO, PricingSimulationInDTO,
    PricingSimulationOutDTO, TaxDataInDTO, TaxDataOutDTO,
};
pub use get_offer::GetOfferQuery;
pub use import_offers::ImportOffersUseCase;
pub use list_divergences::ListDivergencesQuery;
pub use list_offers::ListOffersQuery;
pub use simulate_pricing::SimulatePricingUseCase;
pub use update_offer::UpdateOfferUseCase;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::ml_pricing::domain::ports::PageQuery;
use crate::modules::ml_pricing::domain::{
    DivergenceKind, DivergenceSeverity, OfferStatus, DATABASE_ERROR, OFFER_CODE_CONFLICT,
    OFFER_NOT_FOUND,
};

/// Acumula erros de VOs/validações preservando a lista completa (RN-008/RN-014).
pub(crate) fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) fn offer_not_found() -> DomainErrors {
    DomainErrors::single(OFFER_NOT_FOUND)
}

pub(crate) fn offer_conflict() -> DomainErrors {
    DomainErrors::single(OFFER_CODE_CONFLICT)
}

#[cfg(test)]
pub(crate) fn database_error() -> DomainErrors {
    DomainErrors::single(DATABASE_ERROR)
}

/// Identifica oferta inexistente para mapear HTTP 404.
pub fn is_offer_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == OFFER_NOT_FOUND)
}

/// Identifica conflito de `code` para mapear HTTP 409.
pub fn is_offer_conflict(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == OFFER_CODE_CONFLICT)
}

/// Identifica falha de infraestrutura para mapear HTTP 500.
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

pub(crate) fn parse_page(
    page: Option<u32>,
    per_page: Option<u32>,
    errors: &mut DomainErrors,
) -> PageQuery {
    let page = page.unwrap_or(1);
    let per_page = per_page.unwrap_or(20);
    if page == 0 {
        errors.extend(DomainErrors::single(
            "page must be greater than or equal to 1",
        ));
    }
    if !(1..=100).contains(&per_page) {
        errors.extend(DomainErrors::single("per_page must be between 1 and 100"));
    }
    PageQuery { page, per_page }
}

pub(crate) fn parse_optional_status(
    raw: Option<&str>,
    errors: &mut DomainErrors,
) -> Option<OfferStatus> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty())?;
    match OfferStatus::parse(raw) {
        Ok(status) => Some(status),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) fn parse_optional_severity(
    raw: Option<&str>,
    errors: &mut DomainErrors,
) -> Option<DivergenceSeverity> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty())?;
    match DivergenceSeverity::parse(raw) {
        Ok(severity) => Some(severity),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) fn parse_optional_kind(
    raw: Option<&str>,
    errors: &mut DomainErrors,
) -> Option<DivergenceKind> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty())?;
    match DivergenceKind::parse(raw) {
        Ok(kind) => Some(kind),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) fn normalize_optional_text(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
pub mod test_support;

#[cfg(test)]
mod use_case_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_helpers_match_only_expected_messages() {
        assert!(is_offer_not_found(&offer_not_found()));
        assert!(is_offer_conflict(&offer_conflict()));
        assert!(is_database_error(&database_error()));
        assert!(!is_offer_not_found(&offer_conflict()));
        assert!(!is_offer_conflict(&offer_not_found()));
        assert!(!is_database_error(&DomainErrors::single("other")));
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
        let mut multiple = DomainErrors::single("first");
        multiple.extend(DomainErrors::single("second"));
        assert_eq!(accumulate::<u8>(Err(multiple), &mut errors), None);
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[test]
    fn parse_page_validates_boundaries() {
        let mut errors = DomainErrors::new();
        let page = parse_page(None, None, &mut errors);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert!(errors.is_empty());

        let mut errors = DomainErrors::new();
        let _ = parse_page(Some(0), Some(101), &mut errors);
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[test]
    fn parse_optional_enum_helpers_accumulate_errors() {
        let mut errors = DomainErrors::new();
        assert!(parse_optional_status(Some("unknown"), &mut errors).is_none());
        assert!(parse_optional_severity(Some("unknown"), &mut errors).is_none());
        assert!(parse_optional_kind(Some("unknown"), &mut errors).is_none());
        assert_eq!(errors.as_slice().len(), 3);
        assert_eq!(normalize_optional_text(Some("  x ")), Some("x".into()));
        assert_eq!(normalize_optional_text(Some("   ")), None);
    }
}
