//! Aplicação da feature `ml-pricing` no cliente.

pub mod ports;
pub mod use_cases;

pub use ports::IPricingApi;
pub use use_cases::{
    DeleteOfferUseCase, GetOfferUseCase, ImportOffersUseCase, ListDivergencesUseCase,
    ListOffersUseCase, SaveOfferUseCase, SimulatePricingUseCase,
};
