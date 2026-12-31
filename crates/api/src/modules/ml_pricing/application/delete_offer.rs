use std::sync::Arc;

use shared_kernel::DomainResult;

use super::offer_not_found;
use crate::modules::ml_pricing::domain::ports::OfferRepository;
use crate::modules::ml_pricing::domain::OfferId;

/// Exclui uma oferta existente (404 quando ausente).
pub struct DeleteOfferUseCase {
    repository: Arc<dyn OfferRepository>,
}

impl DeleteOfferUseCase {
    pub fn new(repository: Arc<dyn OfferRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: OfferId) -> DomainResult<()> {
        if self.repository.find_by_id(&id).await?.is_none() {
            return Err(offer_not_found());
        }
        self.repository.delete(&id).await?;
        crate::telemetry::metrics::record_pricing_offer_change("deleted");
        Ok(())
    }
}
