//! Domínio da feature `ml-pricing` no cliente (DTO espelho, filtros e helpers).

mod forms;
mod models;

pub use forms::{
    bps_to_input, cents_to_input, format_bps, format_cents, optional_filter, parse_brl_to_cents,
    parse_percent_to_bps, DivergenceFilter, ImportForm, OfferFilter, OfferForm, OfferPayload,
    PricingSimulationPayload,
};
pub use models::{
    DivergenceItem, DivergenceKind, DivergenceReport, DivergenceReportItem, DivergenceSeverity,
    ImportReport, ImportRowError, OfferDetail, OfferPage, OfferStatus, OfferSummary,
    PricingCalculation, PricingSimulationOut, TaxData,
};
