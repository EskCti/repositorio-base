//! Filtros, formulários e helpers de apresentação do precificador no cliente.
//!
//! A validação aqui é apenas de apresentação (parse de R$/percentual); as
//! regras de negócio permanecem no backend (DEC-015).

use serde::{Deserialize, Serialize};

use super::models::{OfferDetail, TaxData};

/// Filtro/paginação da listagem de ofertas (`GET /api/pricing/offers`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OfferFilter {
    pub code: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl OfferFilter {
    pub fn new(
        code: Option<String>,
        title: Option<String>,
        status: Option<String>,
        severity: Option<String>,
        page: u32,
        per_page: u32,
    ) -> Self {
        Self {
            code,
            title,
            status,
            severity,
            page,
            per_page,
        }
    }
}

/// Filtro/paginação do relatório de divergências (`GET /api/pricing/divergences`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DivergenceFilter {
    pub severity: Option<String>,
    pub kind: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl DivergenceFilter {
    pub fn new(severity: Option<String>, kind: Option<String>, page: u32, per_page: u32) -> Self {
        Self {
            severity,
            kind,
            page,
            per_page,
        }
    }
}

/// Formulário de importação assistida (CSV lido no browser ou colado).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportForm {
    pub file_name: String,
    pub content: String,
}

/// Payload de criação/edição de oferta (`OfferInDTO`, centavos/bps).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferPayload {
    pub code: String,
    pub title: String,
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    #[serde(default)]
    pub tax_data: Option<TaxData>,
    #[serde(default)]
    pub status: Option<String>,
}

/// Payload de simulação (`PricingSimulationInDTO`, sem persistência).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricingSimulationPayload {
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    #[serde(default)]
    pub tax_data: Option<TaxData>,
}

/// Formulário de oferta com campos de exibição em R$/percentual.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OfferForm {
    pub code: String,
    pub title: String,
    pub supplier_cost: String,
    pub fee_percent: String,
    pub fee_fixed: String,
    pub shipping_cost: String,
    pub current_price: String,
    pub target_margin: String,
    pub ncm: String,
    pub ean: String,
    pub csosn: String,
    pub status: String,
}

impl OfferForm {
    pub fn from_detail(detail: &OfferDetail) -> Self {
        Self {
            code: detail.code.clone(),
            title: detail.title.clone(),
            supplier_cost: cents_to_input(detail.supplier_cost_cents),
            fee_percent: bps_to_input(detail.fee_percent_bps),
            fee_fixed: cents_to_input(detail.fee_fixed_cents),
            shipping_cost: cents_to_input(detail.shipping_cost_cents),
            current_price: cents_to_input(detail.current_price_cents),
            target_margin: bps_to_input(detail.target_margin_bps),
            ncm: detail.tax_data.ncm.clone().unwrap_or_default(),
            ean: detail.tax_data.ean.clone().unwrap_or_default(),
            csosn: detail.tax_data.csosn.clone().unwrap_or_default(),
            status: detail.status.clone(),
        }
    }

    pub fn to_payload(&self) -> Result<OfferPayload, Vec<String>> {
        let mut errors = Vec::new();
        let supplier_cost_cents = parse_field(
            &self.supplier_cost,
            "Custo do fornecedor",
            parse_brl_to_cents,
            &mut errors,
        );
        let fee_percent_bps = parse_field(
            &self.fee_percent,
            "Tarifa (%)",
            parse_percent_to_bps,
            &mut errors,
        );
        let fee_fixed_cents = parse_field(
            &self.fee_fixed,
            "Tarifa fixa",
            parse_brl_to_cents,
            &mut errors,
        );
        let shipping_cost_cents = parse_field(
            &self.shipping_cost,
            "Frete",
            parse_brl_to_cents,
            &mut errors,
        );
        let current_price_cents = parse_field(
            &self.current_price,
            "Preço atual",
            parse_brl_to_cents,
            &mut errors,
        );
        let target_margin_bps = parse_field(
            &self.target_margin,
            "Margem alvo (%)",
            parse_percent_to_bps,
            &mut errors,
        );
        if !errors.is_empty() {
            return Err(errors);
        }
        let status = optional_filter(&self.status);
        Ok(OfferPayload {
            code: self.code.clone(),
            title: self.title.clone(),
            supplier_cost_cents: supplier_cost_cents.unwrap_or_default(),
            fee_percent_bps: fee_percent_bps.unwrap_or_default(),
            fee_fixed_cents: fee_fixed_cents.unwrap_or_default(),
            shipping_cost_cents: shipping_cost_cents.unwrap_or_default(),
            current_price_cents: current_price_cents.unwrap_or_default(),
            target_margin_bps: target_margin_bps.unwrap_or_default(),
            tax_data: build_tax_data(&self.ncm, &self.ean, &self.csosn),
            status,
        })
    }

    pub fn to_simulation_payload(&self) -> Result<PricingSimulationPayload, Vec<String>> {
        let mut errors = Vec::new();
        let supplier_cost_cents = parse_field(
            &self.supplier_cost,
            "Custo do fornecedor",
            parse_brl_to_cents,
            &mut errors,
        );
        let fee_percent_bps = parse_field(
            &self.fee_percent,
            "Tarifa (%)",
            parse_percent_to_bps,
            &mut errors,
        );
        let fee_fixed_cents = parse_field(
            &self.fee_fixed,
            "Tarifa fixa",
            parse_brl_to_cents,
            &mut errors,
        );
        let shipping_cost_cents = parse_field(
            &self.shipping_cost,
            "Frete",
            parse_brl_to_cents,
            &mut errors,
        );
        let current_price_cents = parse_field(
            &self.current_price,
            "Preço atual",
            parse_brl_to_cents,
            &mut errors,
        );
        let target_margin_bps = parse_field(
            &self.target_margin,
            "Margem alvo (%)",
            parse_percent_to_bps,
            &mut errors,
        );
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(PricingSimulationPayload {
            supplier_cost_cents: supplier_cost_cents.unwrap_or_default(),
            fee_percent_bps: fee_percent_bps.unwrap_or_default(),
            fee_fixed_cents: fee_fixed_cents.unwrap_or_default(),
            shipping_cost_cents: shipping_cost_cents.unwrap_or_default(),
            current_price_cents: current_price_cents.unwrap_or_default(),
            target_margin_bps: target_margin_bps.unwrap_or_default(),
            tax_data: build_tax_data(&self.ncm, &self.ean, &self.csosn),
        })
    }
}

fn parse_field(
    raw: &str,
    label: &str,
    parser: fn(&str) -> Result<i64, String>,
    errors: &mut Vec<String>,
) -> Option<i64> {
    match parser(raw) {
        Ok(value) => Some(value),
        Err(message) => {
            errors.push(format!("{label}: {message}"));
            None
        }
    }
}

fn build_tax_data(ncm: &str, ean: &str, csosn: &str) -> Option<TaxData> {
    let ncm = optional_filter(ncm);
    let ean = optional_filter(ean);
    let csosn = optional_filter(csosn);
    if ncm.is_none() && ean.is_none() && csosn.is_none() {
        None
    } else {
        Some(TaxData { ncm, ean, csosn })
    }
}

/// Normaliza um filtro de texto opcional (trim + vazio vira `None`).
pub fn optional_filter(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Formata centavos como R$ com 2 casas (ex.: `12500` -> `R$ 125,00`).
pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.abs();
    format!("{sign}R$ {},{:02}", absolute / 100, absolute % 100)
}

/// Formata basis points como percentual com 2 casas (ex.: `2000` -> `20,00%`).
pub fn format_bps(bps: i64) -> String {
    let sign = if bps < 0 { "-" } else { "" };
    let absolute = bps.abs();
    format!("{sign}{},{:02}%", absolute / 100, absolute % 100)
}

/// Converte centavos em texto editável em reais (ex.: `12500` -> `125.00`).
pub fn cents_to_input(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents.abs() % 100)
}

/// Converte basis points em texto editável em percentual (ex.: `2000` -> `20.00`).
pub fn bps_to_input(bps: i64) -> String {
    format!("{}.{:02}", bps / 100, bps.abs() % 100)
}

/// Converte um valor em reais digitado (`.`/`,`/`R$`) em centavos sem `f64`.
pub fn parse_brl_to_cents(raw: &str) -> Result<i64, String> {
    parse_scaled_2(raw, true)
}

/// Converte um percentual digitado (`%`/`.`/`,`) em basis points sem `f64`.
pub fn parse_percent_to_bps(raw: &str) -> Result<i64, String> {
    parse_scaled_2(raw, false)
}

fn parse_scaled_2(raw: &str, allow_currency: bool) -> Result<i64, String> {
    let mut cleaned = raw.trim().replace(' ', "");
    if allow_currency {
        cleaned = cleaned
            .strip_prefix("R$")
            .or_else(|| cleaned.strip_prefix("r$"))
            .unwrap_or(&cleaned)
            .trim()
            .to_string();
    }
    cleaned = cleaned
        .strip_suffix('%')
        .unwrap_or(&cleaned)
        .trim()
        .to_string();
    if cleaned.is_empty() {
        return Err("informe um valor".to_string());
    }
    if cleaned.starts_with('-') {
        return Err("não pode ser negativo".to_string());
    }
    if cleaned.contains('.') && cleaned.contains(',') {
        cleaned = cleaned.replace('.', "").replace(',', ".");
    } else if cleaned.contains(',') {
        cleaned = cleaned.replace(',', ".");
    }
    let (integer_part, fraction_part) = match cleaned.split_once('.') {
        Some((integer, fraction)) => (integer.to_string(), fraction.to_string()),
        None => (cleaned.clone(), String::new()),
    };
    if integer_part.is_empty()
        || !integer_part
            .chars()
            .all(|character| character.is_ascii_digit())
        || !fraction_part
            .chars()
            .all(|character| character.is_ascii_digit())
        || fraction_part.len() > 2
    {
        return Err("número inválido (use até 2 casas decimais)".to_string());
    }
    let padded = format!("{fraction_part:0<2}");
    let combined = format!("{integer_part}{padded}");
    let value: i128 = combined
        .parse()
        .map_err(|_| "número muito grande".to_string())?;
    i64::try_from(value).map_err(|_| "número muito grande".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::ml_pricing::domain::models::{
        DivergenceItem, OfferDetail, PricingCalculation, TaxData,
    };

    #[test]
    fn formats_and_inputs_round_trip() {
        assert_eq!(format_cents(12_500), "R$ 125,00");
        assert_eq!(format_cents(-300), "-R$ 3,00");
        assert_eq!(format_cents(0), "R$ 0,00");
        assert_eq!(format_bps(2_000), "20,00%");
        assert_eq!(format_bps(-231), "-2,31%");
        assert_eq!(format_bps(1_857), "18,57%");
        assert_eq!(cents_to_input(12_500), "125.00");
        assert_eq!(bps_to_input(2_000), "20.00");
    }

    #[test]
    fn parses_currency_and_percent_without_float() {
        assert_eq!(parse_brl_to_cents("100.00").unwrap(), 10_000);
        assert_eq!(parse_brl_to_cents("100,00").unwrap(), 10_000);
        assert_eq!(parse_brl_to_cents("R$ 176,47").unwrap(), 17_647);
        assert_eq!(parse_brl_to_cents("1.234,56").unwrap(), 123_456);
        assert_eq!(parse_percent_to_bps("20").unwrap(), 2_000);
        assert_eq!(parse_percent_to_bps("12,5%").unwrap(), 1_250);
        assert_eq!(parse_percent_to_bps("20.00").unwrap(), 2_000);
        assert!(parse_brl_to_cents("").is_err());
        assert!(parse_brl_to_cents("-1").is_err());
        assert!(parse_brl_to_cents("abc").is_err());
        assert!(parse_percent_to_bps("1,234").is_err());
    }

    #[test]
    fn form_to_payload_accumulates_presentation_errors() {
        let form = OfferForm {
            code: "SKU-001".into(),
            title: "Organizador".into(),
            supplier_cost: "abc".into(),
            fee_percent: "12".into(),
            fee_fixed: "0".into(),
            shipping_cost: "x".into(),
            current_price: "125.00".into(),
            target_margin: "20".into(),
            ncm: "".into(),
            ean: "".into(),
            csosn: "102".into(),
            status: "Active".into(),
        };
        let errors = form.to_payload().unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("Custo do fornecedor"));
        assert!(errors[1].contains("Frete"));

        let valid = OfferForm {
            supplier_cost: "100.00".into(),
            fee_percent: "12".into(),
            fee_fixed: "0".into(),
            shipping_cost: "20.00".into(),
            current_price: "200.00".into(),
            target_margin: "20".into(),
            ..form
        };
        let payload = valid.to_payload().unwrap();
        assert_eq!(payload.supplier_cost_cents, 10_000);
        assert_eq!(payload.fee_percent_bps, 1_200);
        assert_eq!(
            payload.tax_data.as_ref().unwrap().csosn.as_deref(),
            Some("102")
        );
        assert_eq!(payload.status.as_deref(), Some("Active"));
        let simulation = valid.to_simulation_payload().unwrap();
        assert_eq!(simulation.current_price_cents, 20_000);
    }

    #[test]
    fn form_from_detail_populates_inputs_and_empty_tax() {
        let detail = OfferDetail {
            code: "SKU-001".into(),
            title: "Organizador".into(),
            supplier_cost_cents: 10_000,
            fee_percent_bps: 0,
            fee_fixed_cents: 400,
            shipping_cost_cents: 1_000,
            current_price_cents: 7_111,
            target_margin_bps: 1_000,
            tax_data: TaxData {
                ncm: None,
                ean: None,
                csosn: Some("102".into()),
            },
            status: "Active".into(),
            pricing: PricingCalculation::default(),
            divergences: vec![DivergenceItem::default()],
            ..Default::default()
        };
        let form = OfferForm::from_detail(&detail);
        assert_eq!(form.supplier_cost, "100.00");
        assert_eq!(form.fee_percent, "0.00");
        assert_eq!(form.fee_fixed, "4.00");
        assert_eq!(form.shipping_cost, "10.00");
        assert_eq!(form.current_price, "71.11");
        assert_eq!(form.target_margin, "10.00");
        assert!(form.ncm.is_empty());
        assert_eq!(form.csosn, "102");
        let payload = form.to_payload().unwrap();
        assert_eq!(payload.tax_data.as_ref().unwrap().ncm, None);
        assert_eq!(
            payload.tax_data.as_ref().unwrap().csosn.as_deref(),
            Some("102")
        );
    }

    #[test]
    fn tax_data_is_none_when_all_fields_empty() {
        let form = OfferForm {
            supplier_cost: "10".into(),
            fee_percent: "0".into(),
            fee_fixed: "0".into(),
            shipping_cost: "0".into(),
            current_price: "20".into(),
            target_margin: "10".into(),
            ..Default::default()
        };
        assert!(form.to_payload().unwrap().tax_data.is_none());
        assert_eq!(optional_filter("   "), None);
        assert_eq!(optional_filter(" x "), Some("x".into()));
    }
}
