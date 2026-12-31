use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use super::dto::{DivergenceReportDTO, ListDivergencesParams};
use super::{parse_optional_kind, parse_optional_severity, parse_page};
use crate::modules::ml_pricing::domain::ports::{DivergenceFilter, OfferReadRepository};

/// Query CQRS do relatório de divergências (severidade/kind/paginação).
pub struct ListDivergencesQuery {
    repository: Arc<dyn OfferReadRepository>,
}

impl ListDivergencesQuery {
    pub fn new(repository: Arc<dyn OfferReadRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        params: ListDivergencesParams,
    ) -> DomainResult<DivergenceReportDTO> {
        let mut errors = DomainErrors::new();
        let page = parse_page(params.page, params.per_page, &mut errors);
        let severity = parse_optional_severity(params.severity.as_deref(), &mut errors);
        let kind = parse_optional_kind(params.kind.as_deref(), &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        let filter = DivergenceFilter { severity, kind };
        let result = self.repository.list_divergences(&filter, &page).await?;
        Ok(DivergenceReportDTO::from_page(result))
    }
}
