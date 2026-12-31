use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;

use super::dto::{OfferInDTO, OfferOutDTO};
use super::offer_conflict;
use crate::modules::ml_pricing::domain::ports::OfferRepository;
use crate::modules::ml_pricing::domain::{DivergencePolicy, MarginCalculator, Offer, OfferId};

/// Cria uma oferta validando VOs/aggregate (lista completa — RN-008/RN-014).
pub struct CreateOfferUseCase {
    repository: Arc<dyn OfferRepository>,
}

impl CreateOfferUseCase {
    pub fn new(repository: Arc<dyn OfferRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, input: OfferInDTO) -> DomainResult<OfferOutDTO> {
        let now = Utc::now();
        let offer = Offer::create(OfferId::new_v4(), input.to_domain_input(), now)?;
        if self.repository.find_by_code(offer.code()).await?.is_some() {
            return Err(offer_conflict());
        }
        self.repository.save(&offer).await?;
        let calculation = MarginCalculator.calculate_for_offer(&offer)?;
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        crate::telemetry::metrics::record_pricing_offer_change("created");
        for divergence in &divergences {
            crate::telemetry::metrics::record_pricing_divergence(divergence.kind.as_str());
        }
        Ok(OfferOutDTO::from_parts(&offer, &calculation, &divergences))
    }
}
