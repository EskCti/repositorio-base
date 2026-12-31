use shared_kernel::{DomainErrors, DomainResult};

use super::accumulate;
use super::dto::{PricingSimulationInDTO, PricingSimulationOutDTO};
use crate::modules::ml_pricing::domain::{
    DivergenceInput, DivergencePolicy, MarginCalculator, MarketplaceFee, PricingInput, SalePrice,
    ShippingCost, SupplierCost, TargetMargin, TaxData,
};

/// Simula o cálculo de preço sem persistir oferta (RF-016/RF-017).
#[derive(Debug, Clone, Copy, Default)]
pub struct SimulatePricingUseCase;

impl SimulatePricingUseCase {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: PricingSimulationInDTO) -> DomainResult<PricingSimulationOutDTO> {
        let span = tracing::info_span!(
            "pricing_calculate",
            operation = "simulate",
            status = tracing::field::Empty,
            error = tracing::field::Empty
        );
        let result = {
            let _guard = span.enter();
            self.execute_inner(input)
        };
        match &result {
            Ok(output) => {
                span.record("status", "ok");
                for divergence in &output.divergences {
                    crate::telemetry::metrics::record_pricing_divergence(&divergence.kind);
                }
            }
            Err(errors) => {
                span.record("status", "error");
                crate::telemetry::spans::record_error(
                    &span,
                    super::message_list(errors).join("; "),
                );
            }
        }
        result
    }

    fn execute_inner(
        &self,
        input: PricingSimulationInDTO,
    ) -> DomainResult<PricingSimulationOutDTO> {
        let mut errors = DomainErrors::new();
        let supplier_cost = accumulate(
            SupplierCost::try_new(input.supplier_cost_cents),
            &mut errors,
        );
        let fee = accumulate(
            MarketplaceFee::try_new(input.fee_percent_bps, input.fee_fixed_cents),
            &mut errors,
        );
        let shipping_cost = accumulate(
            ShippingCost::try_new(input.shipping_cost_cents),
            &mut errors,
        );
        let current_price = accumulate(SalePrice::try_new(input.current_price_cents), &mut errors);
        let target_margin = accumulate(TargetMargin::try_new(input.target_margin_bps), &mut errors);
        let tax_data = accumulate(
            TaxData::try_new(
                input.tax_data.as_ref().and_then(|tax| tax.ncm.as_deref()),
                input.tax_data.as_ref().and_then(|tax| tax.ean.as_deref()),
                input.tax_data.as_ref().and_then(|tax| tax.csosn.as_deref()),
            ),
            &mut errors,
        );
        if !errors.is_empty() {
            return Err(errors);
        }
        let supplier_cost = supplier_cost.expect("validated supplier cost");
        let fee = fee.expect("validated fee");
        let shipping_cost = shipping_cost.expect("validated shipping cost");
        let current_price = current_price.expect("validated current price");
        let target_margin = target_margin.expect("validated target margin");
        let tax_data = tax_data.expect("validated tax data");

        let pricing_input = PricingInput {
            supplier_cost_cents: supplier_cost.cents(),
            fee_percent_bps: fee.percent_bps(),
            fee_fixed_cents: fee.fixed_cents(),
            shipping_cost_cents: shipping_cost.cents(),
            current_price_cents: current_price.cents(),
            target_margin_bps: target_margin.as_u32(),
        };
        let calculation = MarginCalculator.calculate(&pricing_input)?;
        let divergence_input = DivergenceInput {
            supplier_cost_cents: supplier_cost.cents(),
            target_margin_bps: target_margin.as_u32(),
            tax_complete: !tax_data.has_missing(),
        };
        let divergences = DivergencePolicy.evaluate_values(divergence_input, &calculation, &[]);
        Ok(PricingSimulationOutDTO::from_parts(
            &calculation,
            &divergences,
        ))
    }
}
