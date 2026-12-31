use shared_kernel::{DomainErrors, DomainResult};

use super::entities::Offer;

/// Dados numéricos necessários ao cálculo de precificação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricingInput {
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: u32,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: u32,
}

impl PricingInput {
    pub fn from_offer(offer: &Offer) -> Self {
        Self {
            supplier_cost_cents: offer.supplier_cost().cents(),
            fee_percent_bps: offer.fee().percent_bps(),
            fee_fixed_cents: offer.fee().fixed_cents(),
            shipping_cost_cents: offer.shipping_cost().cents(),
            current_price_cents: offer.current_price().cents(),
            target_margin_bps: offer.target_margin().as_u32(),
        }
    }
}

/// Resultado determinístico do cálculo de uma oferta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricingCalculation {
    pub you_receive_cents: i64,
    pub profit_cents: i64,
    pub margin_bps: i64,
    pub suggested_price_cents: i64,
}

/// Arredondamento half-up inteiro (meio para cima; negativo meio para longe do zero).
pub fn round_half_up(numerator: i128, denominator: i128) -> i128 {
    debug_assert!(denominator > 0);
    if numerator == 0 {
        return 0;
    }
    let sign = if numerator < 0 { -1 } else { 1 };
    let absolute = if numerator < 0 { -numerator } else { numerator };
    let quotient = absolute / denominator;
    let remainder = absolute % denominator;
    let rounded = if remainder * 2 >= denominator {
        quotient + 1
    } else {
        quotient
    };
    sign * rounded
}

fn checked_i64(value: i128) -> DomainResult<i64> {
    i64::try_from(value).map_err(|_| DomainErrors::single("pricing calculation overflow"))
}

/// Domain service puro de precificação (RN-010/RN-011/RN-012/RN-013).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MarginCalculator;

impl MarginCalculator {
    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&self, input: &PricingInput) -> DomainResult<PricingCalculation> {
        if input.current_price_cents <= 0 {
            return Err(DomainErrors::single(
                "current_price must be greater than zero",
            ));
        }
        let price = i128::from(input.current_price_cents);
        let fee_percent = round_half_up(
            price * i128::from(input.fee_percent_bps),
            i128::from(10000_u32),
        );
        let you_receive = price
            - fee_percent
            - i128::from(input.fee_fixed_cents)
            - i128::from(input.shipping_cost_cents);
        let profit = you_receive - i128::from(input.supplier_cost_cents);
        let margin_bps = round_half_up(profit * i128::from(10000_u32), price);
        let denominator = i128::from(10000_u32)
            - i128::from(input.fee_percent_bps)
            - i128::from(input.target_margin_bps);
        if denominator <= 0 {
            return Err(DomainErrors::single(
                "suggested_price is unviable: fee plus target margin must be below 100%",
            ));
        }
        let suggested_numerator = (i128::from(input.supplier_cost_cents)
            + i128::from(input.shipping_cost_cents)
            + i128::from(input.fee_fixed_cents))
            * i128::from(10000_u32);
        let suggested_price = round_half_up(suggested_numerator, denominator);
        Ok(PricingCalculation {
            you_receive_cents: checked_i64(you_receive)?,
            profit_cents: checked_i64(profit)?,
            margin_bps: checked_i64(margin_bps)?,
            suggested_price_cents: checked_i64(suggested_price)?,
        })
    }

    pub fn calculate_for_offer(&self, offer: &Offer) -> DomainResult<PricingCalculation> {
        self.calculate(&PricingInput::from_offer(offer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ml_pricing::domain::entities::{OfferInput, TaxDataInput};
    use crate::modules::ml_pricing::domain::value_objects::{OfferId, OfferStatus};
    use chrono::Utc;

    fn input(
        supplier_cost_cents: i64,
        fee_percent_bps: u32,
        fee_fixed_cents: i64,
        shipping_cost_cents: i64,
        current_price_cents: i64,
        target_margin_bps: u32,
    ) -> PricingInput {
        PricingInput {
            supplier_cost_cents,
            fee_percent_bps,
            fee_fixed_cents,
            shipping_cost_cents,
            current_price_cents,
            target_margin_bps,
        }
    }

    #[test]
    fn round_half_up_handles_positive_negative_and_exact_half() {
        assert_eq!(round_half_up(5, 2), 3);
        assert_eq!(round_half_up(-5, 2), -3);
        assert_eq!(round_half_up(4, 2), 2);
        assert_eq!(round_half_up(0, 7), 0);
    }

    #[test]
    fn scenario_a_without_fee_and_shipping() {
        let calc = MarginCalculator
            .calculate(&input(10_000, 0, 0, 0, 12_500, 2_000))
            .unwrap();
        assert_eq!(calc.you_receive_cents, 12_500);
        assert_eq!(calc.profit_cents, 2_500);
        assert_eq!(calc.margin_bps, 2_000);
        assert_eq!(calc.suggested_price_cents, 12_500);
    }

    #[test]
    fn scenario_b_with_percent_fee_and_shipping() {
        let calc = MarginCalculator
            .calculate(&input(10_000, 1_200, 0, 2_000, 20_000, 2_000))
            .unwrap();
        assert_eq!(calc.you_receive_cents, 15_600);
        assert_eq!(calc.profit_cents, 5_600);
        assert_eq!(calc.margin_bps, 2_800);
        assert_eq!(calc.suggested_price_cents, 17_647);
    }

    #[test]
    fn scenario_c_with_fixed_fee() {
        let calc = MarginCalculator
            .calculate(&input(5_000, 0, 400, 1_000, 7_111, 1_000))
            .unwrap();
        assert_eq!(calc.you_receive_cents, 5_711);
        assert_eq!(calc.profit_cents, 711);
        assert_eq!(calc.margin_bps, 1_000);
        assert_eq!(calc.suggested_price_cents, 7_111);
    }

    #[test]
    fn scenario_d_rejects_unviable_suggested_price() {
        let errors = MarginCalculator
            .calculate(&input(10_000, 6_000, 0, 0, 13_000, 4_000))
            .unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("unviable")));
    }

    #[test]
    fn scenario_e_with_loss_keeps_negative_margin() {
        let calc = MarginCalculator
            .calculate(&input(10_000, 1_000, 0, 2_000, 13_000, 2_000))
            .unwrap();
        assert_eq!(calc.you_receive_cents, 9_700);
        assert_eq!(calc.profit_cents, -300);
        assert_eq!(calc.margin_bps, -231);
        assert_eq!(calc.suggested_price_cents, 17_143);
    }

    #[test]
    fn scenario_f_below_target_rounds_margin_half_up() {
        let calc = MarginCalculator
            .calculate(&input(10_000, 1_000, 0, 0, 14_000, 2_000))
            .unwrap();
        assert_eq!(calc.you_receive_cents, 12_600);
        assert_eq!(calc.profit_cents, 2_600);
        assert_eq!(calc.margin_bps, 1_857);
        assert_eq!(calc.suggested_price_cents, 14_286);
    }

    #[test]
    fn calculate_for_offer_uses_offer_values() {
        let offer = Offer::create(
            OfferId::new_v4(),
            OfferInput {
                code: "SKU-001".into(),
                title: "Organizador".into(),
                supplier_cost_cents: 10_000,
                fee_percent_bps: 0,
                fee_fixed_cents: 0,
                shipping_cost_cents: 0,
                current_price_cents: 12_500,
                target_margin_bps: 2_000,
                tax_data: TaxDataInput::default(),
                status: None,
            },
            Utc::now(),
        )
        .unwrap();
        let calc = MarginCalculator.calculate_for_offer(&offer).unwrap();
        assert_eq!(calc.profit_cents, 2_500);
        assert_eq!(offer.status(), OfferStatus::Active);
    }

    #[test]
    fn rejects_non_positive_price_defensively() {
        assert!(MarginCalculator
            .calculate(&input(10_000, 0, 0, 0, 0, 2_000))
            .is_err());
    }
}
