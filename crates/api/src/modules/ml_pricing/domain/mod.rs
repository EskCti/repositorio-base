//! Camada de domínio do BC-04 `ml-pricing` (EP-107).
//!
//! VOs, aggregate `Offer`, domain services puros, eventos internos e portas.
//! Sem Axum, sqlx ou reqwest: validação acumula todos os erros (RN-008/RN-014).

pub mod divergence;
pub mod entities;
pub mod events;
pub mod ports;
pub mod services;
pub mod value_objects;

/// Mensagens estáveis usadas na classificação de erros da aplicação/HTTP.
pub const OFFER_NOT_FOUND: &str = "offer not found";
pub const OFFER_CODE_CONFLICT: &str = "offer code already exists";
pub const DATABASE_ERROR: &str = "database error";

pub use divergence::{Divergence, DivergenceInput, DivergencePolicy};
pub use entities::{Offer, OfferInput, TaxDataInput};
pub use events::{OfferDivergenceDetected, OfferUpdated};
pub use ports::{
    DivergenceFilter, DivergenceView, ImportRow, ImportRowError, MarketplaceCatalogPort,
    OfferDetail, OfferDraft, OfferFilter, OfferImportPort, OfferReadRepository, OfferRepository,
    OfferSummary, Page, PageQuery,
};
pub use services::{round_half_up, MarginCalculator, PricingCalculation, PricingInput};
pub use value_objects::{
    BasisPoints, Csosn, DivergenceKind, DivergenceSeverity, Ean, MarketplaceFee, Money, Ncm,
    OfferCode, OfferId, OfferStatus, ProductTitle, SalePrice, ShippingCost, SupplierCost,
    TargetMargin, TaxData,
};
