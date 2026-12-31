//! BC-04 `ml-pricing` (EP-107): precificador/auditor Mercado Livre.
//!
//! Camadas: `domain` (VOs, `Offer`, domain services, eventos e portas),
//! `application` (DTOs, use cases e queries), `infrastructure` (sqlx e ACL CSV)
//! e `interfaces::http` (handlers Axum/utoipa).

use crate::config::PricingSettings;

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

/// Dependências compartilhadas do módulo `ml-pricing` no `AppState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PricingRuntime {
    pub settings: PricingSettings,
}

impl PricingRuntime {
    pub fn new(settings: PricingSettings) -> Self {
        Self { settings }
    }
}
