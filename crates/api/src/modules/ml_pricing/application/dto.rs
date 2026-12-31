use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::ml_pricing::domain::ports::{
    DivergenceView, ImportRowError, OfferSummary, Page,
};
use crate::modules::ml_pricing::domain::{
    Divergence, DivergenceKind, DivergenceSeverity, Offer, OfferDetail, OfferInput, OfferStatus,
    PricingCalculation, TaxData, TaxDataInput,
};

/// Dados fiscais de entrada (opcionais; vazio = ausente, sem default).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, ToSchema)]
pub struct TaxDataInDTO {
    #[serde(default)]
    pub ncm: Option<String>,
    #[serde(default)]
    pub ean: Option<String>,
    #[serde(default)]
    pub csosn: Option<String>,
}

/// Dados fiscais de saída (valores da fonte, nunca inventados).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct TaxDataOutDTO {
    pub ncm: Option<String>,
    pub ean: Option<String>,
    pub csosn: Option<String>,
}

impl TaxDataOutDTO {
    pub fn from_tax_data(tax_data: &TaxData) -> Self {
        Self {
            ncm: tax_data.ncm_str().map(str::to_string),
            ean: tax_data.ean_str().map(str::to_string),
            csosn: tax_data.csosn_str().map(str::to_string),
        }
    }
}

/// Corpo de criação/edição de oferta (valores em centavos/bps).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct OfferInDTO {
    pub code: String,
    pub title: String,
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    #[serde(default)]
    pub tax_data: Option<TaxDataInDTO>,
    #[serde(default)]
    pub status: Option<String>,
}

impl OfferInDTO {
    pub fn to_domain_input(&self) -> OfferInput {
        let tax_data = self.tax_data.clone().unwrap_or_default();
        OfferInput {
            code: self.code.clone(),
            title: self.title.clone(),
            supplier_cost_cents: self.supplier_cost_cents,
            fee_percent_bps: self.fee_percent_bps,
            fee_fixed_cents: self.fee_fixed_cents,
            shipping_cost_cents: self.shipping_cost_cents,
            current_price_cents: self.current_price_cents,
            target_margin_bps: self.target_margin_bps,
            tax_data: TaxDataInput {
                ncm: tax_data.ncm,
                ean: tax_data.ean,
                csosn: tax_data.csosn,
            },
            status: self.status.clone(),
        }
    }
}

/// Entrada da simulação de preço (sem persistência).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PricingSimulationInDTO {
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    #[serde(default)]
    pub tax_data: Option<TaxDataInDTO>,
}

/// Resultado do cálculo de precificação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PricingOutDTO {
    pub you_receive_cents: i64,
    pub profit_cents: i64,
    pub margin_bps: i64,
    pub suggested_price_cents: i64,
}

impl PricingOutDTO {
    pub fn from_calculation(calculation: &PricingCalculation) -> Self {
        Self {
            you_receive_cents: calculation.you_receive_cents,
            profit_cents: calculation.profit_cents,
            margin_bps: calculation.margin_bps,
            suggested_price_cents: calculation.suggested_price_cents,
        }
    }
}

/// Divergência resumida exibida no detalhe/simulação de oferta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DivergenceItemDTO {
    pub kind: String,
    pub severity: String,
    pub message: String,
}

impl DivergenceItemDTO {
    pub fn from_divergence(divergence: &Divergence) -> Self {
        Self {
            kind: divergence.kind.as_str().to_string(),
            severity: divergence.severity.as_str().to_string(),
            message: divergence.message.clone(),
        }
    }
}

/// Representação completa de uma oferta (detalhe/criação/edição).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OfferOutDTO {
    pub id: String,
    pub code: String,
    pub title: String,
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: u32,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: u32,
    pub tax_data: TaxDataOutDTO,
    pub status: String,
    pub pricing: PricingOutDTO,
    pub divergences: Vec<DivergenceItemDTO>,
    pub created_at: String,
    pub updated_at: String,
}

impl OfferOutDTO {
    pub fn from_parts(
        offer: &Offer,
        calculation: &PricingCalculation,
        divergences: &[Divergence],
    ) -> Self {
        Self {
            id: offer.id().to_string(),
            code: offer.code().as_str().to_string(),
            title: offer.title().as_str().to_string(),
            supplier_cost_cents: offer.supplier_cost().cents(),
            fee_percent_bps: offer.fee().percent_bps(),
            fee_fixed_cents: offer.fee().fixed_cents(),
            shipping_cost_cents: offer.shipping_cost().cents(),
            current_price_cents: offer.current_price().cents(),
            target_margin_bps: offer.target_margin().as_u32(),
            tax_data: TaxDataOutDTO::from_tax_data(offer.tax_data()),
            status: offer.status().as_str().to_string(),
            pricing: PricingOutDTO::from_calculation(calculation),
            divergences: divergences
                .iter()
                .map(DivergenceItemDTO::from_divergence)
                .collect(),
            created_at: offer.created_at().to_rfc3339(),
            updated_at: offer.updated_at().to_rfc3339(),
        }
    }

    pub fn from_detail(detail: &OfferDetail) -> Self {
        Self::from_parts(&detail.offer, &detail.calculation, &detail.divergences)
    }
}

/// Linha do painel de margens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OfferSummaryDTO {
    pub id: String,
    pub code: String,
    pub title: String,
    pub current_price_cents: i64,
    pub margin_bps: i64,
    pub target_margin_bps: u32,
    pub suggested_price_cents: i64,
    pub divergence_count: i64,
    pub max_severity: Option<String>,
    pub status: String,
}

impl OfferSummaryDTO {
    pub fn from_summary(summary: &OfferSummary) -> Self {
        Self {
            id: summary.id.to_string(),
            code: summary.code.as_str().to_string(),
            title: summary.title.as_str().to_string(),
            current_price_cents: summary.current_price_cents,
            margin_bps: summary.margin_bps,
            target_margin_bps: summary.target_margin_bps,
            suggested_price_cents: summary.suggested_price_cents,
            divergence_count: summary.divergence_count as i64,
            max_severity: summary.max_severity.map(|value| value.as_str().to_string()),
            status: summary.status.as_str().to_string(),
        }
    }
}

/// Página de ofertas do painel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OfferPageOutDTO {
    pub items: Vec<OfferSummaryDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl OfferPageOutDTO {
    pub fn from_page(page: Page<OfferSummary>) -> Self {
        Self {
            items: page
                .items
                .iter()
                .map(OfferSummaryDTO::from_summary)
                .collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Resultado da simulação de preço.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PricingSimulationOutDTO {
    pub you_receive_cents: i64,
    pub profit_cents: i64,
    pub margin_bps: i64,
    pub suggested_price_cents: i64,
    pub divergences: Vec<DivergenceItemDTO>,
}

impl PricingSimulationOutDTO {
    pub fn from_parts(calculation: &PricingCalculation, divergences: &[Divergence]) -> Self {
        Self {
            you_receive_cents: calculation.you_receive_cents,
            profit_cents: calculation.profit_cents,
            margin_bps: calculation.margin_bps,
            suggested_price_cents: calculation.suggested_price_cents,
            divergences: divergences
                .iter()
                .map(DivergenceItemDTO::from_divergence)
                .collect(),
        }
    }
}

/// Erro de linha/campo da importação assistida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ImportRowErrorDTO {
    pub line: i64,
    pub field: String,
    pub message: String,
}

impl ImportRowErrorDTO {
    pub fn from_error(error: &ImportRowError) -> Self {
        Self {
            line: error.line as i64,
            field: error.field.clone(),
            message: error.message.clone(),
        }
    }
}

/// Relatório da importação de CSV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OfferImportReportDTO {
    pub total_rows: i64,
    pub accepted_rows: i64,
    pub rejected_rows: i64,
    pub errors: Vec<ImportRowErrorDTO>,
}

impl OfferImportReportDTO {
    pub fn new(
        total_rows: i64,
        accepted_rows: i64,
        rejected_rows: i64,
        errors: Vec<ImportRowError>,
    ) -> Self {
        Self {
            total_rows,
            accepted_rows,
            rejected_rows,
            errors: errors.iter().map(ImportRowErrorDTO::from_error).collect(),
        }
    }
}

/// Linha do relatório de divergências.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DivergenceOutDTO {
    pub offer_id: String,
    pub code: String,
    pub title: String,
    pub kind: String,
    pub severity: String,
    pub message: String,
    pub current_price_cents: i64,
    pub suggested_price_cents: i64,
    pub current_margin_bps: i64,
    pub target_margin_bps: u32,
}

impl DivergenceOutDTO {
    pub fn from_view(view: &DivergenceView) -> Self {
        Self {
            offer_id: view.offer_id.to_string(),
            code: view.code.as_str().to_string(),
            title: view.title.as_str().to_string(),
            kind: view.kind.as_str().to_string(),
            severity: view.severity.as_str().to_string(),
            message: view.message.clone(),
            current_price_cents: view.current_price_cents,
            suggested_price_cents: view.suggested_price_cents,
            current_margin_bps: view.current_margin_bps,
            target_margin_bps: view.target_margin_bps,
        }
    }
}

/// Página do relatório de divergências.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DivergenceReportDTO {
    pub items: Vec<DivergenceOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl DivergenceReportDTO {
    pub fn from_page(page: Page<DivergenceView>) -> Self {
        Self {
            items: page.items.iter().map(DivergenceOutDTO::from_view).collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

/// Parâmetros de query da listagem de ofertas.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListOffersParams {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Parâmetros de query do relatório de divergências.
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ListDivergencesParams {
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
}

/// Schema do formulário multipart de importação (documentação OpenAPI).
#[derive(Debug, Clone, ToSchema)]
pub struct PricingImportForm {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}

/// Converte `DivergenceKind`/`DivergenceSeverity` de texto para os DTOs.
pub fn kind_label(kind: DivergenceKind) -> String {
    kind.as_str().to_string()
}

/// Converte severidade para o label canônico.
pub fn severity_label(severity: DivergenceSeverity) -> String {
    severity.as_str().to_string()
}

/// Converte status para o label canônico.
pub fn status_label(status: OfferStatus) -> String {
    status.as_str().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_in_dto_maps_tax_data_without_defaults() {
        let dto = OfferInDTO {
            code: " sku-001 ".into(),
            title: "Organizador".into(),
            supplier_cost_cents: 10_000,
            fee_percent_bps: 0,
            fee_fixed_cents: 0,
            shipping_cost_cents: 0,
            current_price_cents: 12_500,
            target_margin_bps: 2_000,
            tax_data: Some(TaxDataInDTO {
                ncm: None,
                ean: Some("".into()),
                csosn: Some("102".into()),
            }),
            status: None,
        };
        let input = dto.to_domain_input();
        assert_eq!(input.code, " sku-001 ");
        assert_eq!(input.tax_data.ncm, None);
        assert_eq!(input.tax_data.ean.as_deref(), Some(""));
        assert_eq!(input.tax_data.csosn.as_deref(), Some("102"));
        assert_eq!(input.status, None);
    }

    #[test]
    fn simulation_in_dto_deserializes_snake_case() {
        let dto: PricingSimulationInDTO = serde_json::from_value(serde_json::json!({
            "supplier_cost_cents": 10000,
            "fee_percent_bps": 0,
            "fee_fixed_cents": 0,
            "shipping_cost_cents": 0,
            "current_price_cents": 12500,
            "target_margin_bps": 2000
        }))
        .unwrap();
        assert_eq!(dto.supplier_cost_cents, 10_000);
        assert!(dto.tax_data.is_none());
    }

    #[test]
    fn labels_match_domain_serialization() {
        assert_eq!(kind_label(DivergenceKind::Loss), "Loss");
        assert_eq!(severity_label(DivergenceSeverity::Critical), "Critical");
        assert_eq!(status_label(OfferStatus::Inactive), "Inactive");
    }
}
