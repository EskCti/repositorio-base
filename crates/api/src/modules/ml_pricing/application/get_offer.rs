use std::sync::Arc;

use shared_kernel::DomainResult;

use super::dto::OfferOutDTO;
use super::offer_not_found;
use crate::modules::ml_pricing::domain::ports::OfferReadRepository;
use crate::modules::ml_pricing::domain::OfferId;

/// Query CQRS de detalhe da oferta com cálculo e divergências.
pub struct GetOfferQuery {
    repository: Arc<dyn OfferReadRepository>,
}

impl GetOfferQuery {
    pub fn new(repository: Arc<dyn OfferReadRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: OfferId) -> DomainResult<OfferOutDTO> {
        let detail = self
            .repository
            .find_detail(&id)
            .await?
            .ok_or_else(offer_not_found)?;
        Ok(OfferOutDTO::from_detail(&detail))
    }
}
