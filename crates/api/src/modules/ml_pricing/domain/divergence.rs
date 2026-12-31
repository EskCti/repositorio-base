use super::entities::Offer;
use super::services::PricingCalculation;
use super::value_objects::{DivergenceKind, DivergenceSeverity};

/// Divergência de anúncio detectada pela política de domínio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Divergence {
    pub kind: DivergenceKind,
    pub severity: DivergenceSeverity,
    pub message: String,
}

/// Dados mínimos da oferta necessários à política de divergências.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivergenceInput {
    pub supplier_cost_cents: i64,
    pub target_margin_bps: u32,
    pub tax_complete: bool,
}

impl DivergenceInput {
    pub fn from_offer(offer: &Offer) -> Self {
        Self {
            supplier_cost_cents: offer.supplier_cost().cents(),
            target_margin_bps: offer.target_margin().as_u32(),
            tax_complete: !offer.tax_data().has_missing(),
        }
    }
}

/// Domain service puro de auditoria de divergências (RN-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DivergencePolicy;

impl DivergencePolicy {
    pub fn new() -> Self {
        Self
    }

    pub fn evaluate(&self, offer: &Offer, calculation: &PricingCalculation) -> Vec<Divergence> {
        self.evaluate_with_invalid_fields(offer, calculation, &[])
    }

    pub fn evaluate_with_invalid_fields(
        &self,
        offer: &Offer,
        calculation: &PricingCalculation,
        invalid_tax_fields: &[&str],
    ) -> Vec<Divergence> {
        self.evaluate_values(
            DivergenceInput::from_offer(offer),
            calculation,
            invalid_tax_fields,
        )
    }

    pub fn evaluate_values(
        &self,
        input: DivergenceInput,
        calculation: &PricingCalculation,
        invalid_tax_fields: &[&str],
    ) -> Vec<Divergence> {
        let mut divergences = Vec::new();
        if calculation.profit_cents < 0 {
            divergences.push(Divergence {
                kind: DivergenceKind::Loss,
                severity: DivergenceSeverity::Critical,
                message: "offer is selling at a loss".to_string(),
            });
        } else if calculation.margin_bps < i64::from(input.target_margin_bps) {
            let gap = i64::from(input.target_margin_bps) - calculation.margin_bps;
            let severity = if gap >= 500 {
                DivergenceSeverity::High
            } else {
                DivergenceSeverity::Medium
            };
            divergences.push(Divergence {
                kind: DivergenceKind::MarginBelowTarget,
                severity,
                message: format!(
                    "margin is {} bps below the target of {} bps",
                    gap, input.target_margin_bps
                ),
            });
        }
        if input.supplier_cost_cents == 0 {
            divergences.push(Divergence {
                kind: DivergenceKind::MissingCost,
                severity: DivergenceSeverity::Medium,
                message: "supplier cost is missing".to_string(),
            });
        }
        if !input.tax_complete {
            divergences.push(Divergence {
                kind: DivergenceKind::MissingTaxData,
                severity: DivergenceSeverity::Low,
                message: "tax data is missing".to_string(),
            });
        }
        if !invalid_tax_fields.is_empty() {
            divergences.push(Divergence {
                kind: DivergenceKind::InvalidTaxData,
                severity: DivergenceSeverity::Low,
                message: format!("tax data is invalid: {}", invalid_tax_fields.join(", ")),
            });
        }
        divergences
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ml_pricing::domain::entities::{OfferInput, TaxDataInput};
    use crate::modules::ml_pricing::domain::services::{MarginCalculator, PricingInput};
    use crate::modules::ml_pricing::domain::value_objects::{DivergenceKind, OfferId};
    use chrono::Utc;

    fn offer(supplier_cost_cents: i64, tax_data: TaxDataInput) -> Offer {
        Offer::create(
            OfferId::new_v4(),
            OfferInput {
                code: "SKU-001".into(),
                title: "Organizador".into(),
                supplier_cost_cents,
                fee_percent_bps: 1_000,
                fee_fixed_cents: 0,
                shipping_cost_cents: 2_000,
                current_price_cents: 13_000,
                target_margin_bps: 2_000,
                tax_data,
                status: None,
            },
            Utc::now(),
        )
        .unwrap()
    }

    fn calc(
        supplier_cost_cents: i64,
        current_price_cents: i64,
        shipping_cost_cents: i64,
    ) -> PricingCalculation {
        MarginCalculator
            .calculate(&PricingInput {
                supplier_cost_cents,
                fee_percent_bps: 1_000,
                fee_fixed_cents: 0,
                shipping_cost_cents,
                current_price_cents,
                target_margin_bps: 2_000,
            })
            .unwrap()
    }

    fn complete_tax() -> TaxDataInput {
        TaxDataInput {
            ncm: Some("39249000".into()),
            ean: Some("7891234567895".into()),
            csosn: Some("102".into()),
        }
    }

    #[test]
    fn scenario_e_loss_is_critical() {
        let offer = offer(10_000, complete_tax());
        let calculation = calc(10_000, 13_000, 2_000);
        assert_eq!(calculation.profit_cents, -300);
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        assert_eq!(divergences.len(), 1);
        assert_eq!(divergences[0].kind, DivergenceKind::Loss);
        assert_eq!(divergences[0].severity, DivergenceSeverity::Critical);
    }

    #[test]
    fn scenario_f_below_target_is_medium_when_gap_below_500() {
        let offer = offer(10_000, complete_tax());
        let calculation = calc(10_000, 14_000, 0);
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        assert_eq!(divergences.len(), 1);
        assert_eq!(divergences[0].kind, DivergenceKind::MarginBelowTarget);
        assert_eq!(divergences[0].severity, DivergenceSeverity::Medium);
    }

    #[test]
    fn below_target_is_high_when_gap_reaches_500_bps() {
        let offer = offer(10_000, complete_tax());
        // lucro 500 => margem 500 bps; alvo 1000 bps => gap 500 bps
        let calculation = MarginCalculator
            .calculate(&PricingInput {
                supplier_cost_cents: 9_500,
                fee_percent_bps: 0,
                fee_fixed_cents: 0,
                shipping_cost_cents: 0,
                current_price_cents: 10_000,
                target_margin_bps: 1_000,
            })
            .unwrap();
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        assert_eq!(divergences.len(), 1);
        assert_eq!(divergences[0].kind, DivergenceKind::MarginBelowTarget);
        assert_eq!(divergences[0].severity, DivergenceSeverity::High);
    }

    #[test]
    fn scenario_g_missing_cost_and_tax_data() {
        let offer = offer(0, TaxDataInput::default());
        let calculation = calc(0, 10_000, 0);
        let divergences = DivergencePolicy.evaluate(&offer, &calculation);
        assert!(divergences.iter().any(|divergence| {
            divergence.kind == DivergenceKind::MissingCost
                && divergence.severity == DivergenceSeverity::Medium
        }));
        assert!(divergences.iter().any(|divergence| {
            divergence.kind == DivergenceKind::MissingTaxData
                && divergence.severity == DivergenceSeverity::Low
        }));
    }

    #[test]
    fn healthy_offer_has_no_divergences() {
        let offer = offer(10_000, complete_tax());
        let calculation = MarginCalculator
            .calculate(&PricingInput {
                supplier_cost_cents: 10_000,
                fee_percent_bps: 0,
                fee_fixed_cents: 0,
                shipping_cost_cents: 0,
                current_price_cents: 12_500,
                target_margin_bps: 2_000,
            })
            .unwrap();
        assert!(DivergencePolicy.evaluate(&offer, &calculation).is_empty());
    }

    #[test]
    fn invalid_tax_fields_are_reported_as_diagnostic_low() {
        let offer = offer(10_000, complete_tax());
        let calculation = calc(10_000, 16_667, 0);
        let divergences =
            DivergencePolicy.evaluate_with_invalid_fields(&offer, &calculation, &["ncm", "ean"]);
        assert_eq!(divergences.len(), 1);
        assert_eq!(divergences[0].kind, DivergenceKind::InvalidTaxData);
        assert_eq!(divergences[0].severity, DivergenceSeverity::Low);
        assert!(divergences[0].message.contains("ncm, ean"));
    }
}
