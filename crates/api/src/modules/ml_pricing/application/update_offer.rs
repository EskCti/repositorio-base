use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;

use super::dto::{OfferInDTO, OfferOutDTO};
use super::{offer_conflict, offer_not_found};
use crate::modules::ml_pricing::domain::ports::OfferRepository;
use crate::modules::ml_pricing::domain::{DivergencePolicy, MarginCalculator, OfferId};

/// Atualiza uma oferta existente garantindo unicidade de `code`.
pub struct UpdateOfferUseCase {
    repository: Arc<dyn OfferRepository>,
}

impl UpdateOfferUseCase {
    pub fn new(repository: Arc<dyn OfferRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: OfferId, input: OfferInDTO) -> DomainResult<OfferOutDTO> {
        let mut offer = self
            .repository
            .find_by_id(&id)
            .await?
            .ok_or_else(offer_not_found)?;
        let previous_code = offer.code().clone();
        offer.update(input.to_domain_input(), Utc::now())?;
        if offer.code() != &previous_code {
            if let Some(existing) = self.repository.find_by_code(offer.code()).await? {
                if existing.id() != offer.id() {
                    return Err(offer_conflict());
                }
            }
        }
        self.repository.save(&offer).await?;
        let calculation = MarginCalculator.calculate_for_offer(&offer)?;
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        crate::telemetry::metrics::record_pricing_offer_change("updated");
        for divergence in &divergences {
            crate::telemetry::metrics::record_pricing_divergence(divergence.kind.as_str());
        }
        Ok(OfferOutDTO::from_parts(&offer, &calculation, &divergences))
    }
}
