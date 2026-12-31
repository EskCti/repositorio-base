use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use super::dto::{ListOffersParams, OfferPageOutDTO};
use super::{normalize_optional_text, parse_optional_severity, parse_optional_status, parse_page};
use crate::modules::ml_pricing::domain::ports::{OfferFilter, OfferReadRepository};

/// Query CQRS do painel de margens (listagem/filtros/paginação).
pub struct ListOffersQuery {
    repository: Arc<dyn OfferReadRepository>,
}

impl ListOffersQuery {
    pub fn new(repository: Arc<dyn OfferReadRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, params: ListOffersParams) -> DomainResult<OfferPageOutDTO> {
        let mut errors = DomainErrors::new();
        let page = parse_page(params.page, params.per_page, &mut errors);
        let status = parse_optional_status(params.status.as_deref(), &mut errors);
        let severity = parse_optional_severity(params.severity.as_deref(), &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        let filter = OfferFilter {
            code: normalize_optional_text(params.code.as_deref()),
            title: normalize_optional_text(params.title.as_deref()),
            status,
            severity,
        };
        let result = self.repository.list(&filter, &page).await?;
        Ok(OfferPageOutDTO::from_page(result))
    }
}
