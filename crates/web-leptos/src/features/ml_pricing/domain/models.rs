//! Modelos espelho do contrato HTTP do precificador no cliente.
//!
//! O backend permanece a fonte de verdade; aqui há apenas normalização de
//! status/severidade/kind e metadados de paginação para a UI.

use serde::{Deserialize, Serialize};

/// Dados fiscais opcionais (valores da fonte, sem default).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxData {
    #[serde(default)]
    pub ncm: Option<String>,
    #[serde(default)]
    pub ean: Option<String>,
    #[serde(default)]
    pub csosn: Option<String>,
}

/// Status da oferta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfferStatus {
    #[default]
    Active,
    Inactive,
}

impl OfferStatus {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "inactive" => Self::Inactive,
            _ => Self::Active,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Inactive => "Inactive",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Active => "Ativa",
            Self::Inactive => "Inativa",
        }
    }

    pub fn all() -> [OfferStatus; 2] {
        [Self::Active, Self::Inactive]
    }
}

/// Tipo de divergência de anúncio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DivergenceKind {
    #[default]
    Loss,
    MarginBelowTarget,
    MissingCost,
    MissingTaxData,
    InvalidTaxData,
}

impl DivergenceKind {
    pub fn parse(raw: &str) -> Self {
        let normalized = normalize_enum(raw);
        match normalized.as_str() {
            "loss" => Self::Loss,
            "marginbelowtarget" => Self::MarginBelowTarget,
            "missingcost" => Self::MissingCost,
            "missingtaxdata" => Self::MissingTaxData,
            "invalidtaxdata" => Self::InvalidTaxData,
            _ => Self::Loss,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Loss => "Loss",
            Self::MarginBelowTarget => "MarginBelowTarget",
            Self::MissingCost => "MissingCost",
            Self::MissingTaxData => "MissingTaxData",
            Self::InvalidTaxData => "InvalidTaxData",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Loss => "Prejuízo",
            Self::MarginBelowTarget => "Margem abaixo do alvo",
            Self::MissingCost => "Custo ausente",
            Self::MissingTaxData => "Dado fiscal ausente",
            Self::InvalidTaxData => "Dado fiscal inválido",
        }
    }

    pub fn all() -> [DivergenceKind; 5] {
        [
            Self::Loss,
            Self::MarginBelowTarget,
            Self::MissingCost,
            Self::MissingTaxData,
            Self::InvalidTaxData,
        ]
    }
}

/// Severidade da divergência.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DivergenceSeverity {
    #[default]
    Low,
    Medium,
    High,
    Critical,
}

impl DivergenceSeverity {
    pub fn parse(raw: &str) -> Self {
        match normalize_enum(raw).as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => Self::Low,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Critical => "Critical",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Low => "Baixa",
            Self::Medium => "Média",
            Self::High => "Alta",
            Self::Critical => "Crítica",
        }
    }

    pub fn all() -> [DivergenceSeverity; 4] {
        [Self::Low, Self::Medium, Self::High, Self::Critical]
    }
}

fn normalize_enum(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|character| *character != '_' && *character != '-' && *character != ' ')
        .collect::<String>()
        .to_ascii_lowercase()
}

/// Resultado do cálculo de uma oferta/simulação.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricingCalculation {
    #[serde(default)]
    pub you_receive_cents: i64,
    #[serde(default)]
    pub profit_cents: i64,
    #[serde(default)]
    pub margin_bps: i64,
    #[serde(default)]
    pub suggested_price_cents: i64,
}

/// Divergência resumida no detalhe/simulação.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DivergenceItem {
    pub kind: String,
    pub severity: String,
    pub message: String,
}

impl DivergenceItem {
    pub fn kind_enum(&self) -> DivergenceKind {
        DivergenceKind::parse(&self.kind)
    }

    pub fn severity_enum(&self) -> DivergenceSeverity {
        DivergenceSeverity::parse(&self.severity)
    }

    pub fn kind_label(&self) -> &'static str {
        self.kind_enum().label()
    }

    pub fn severity_label(&self) -> &'static str {
        self.severity_enum().label()
    }
}

/// Oferta completa (`OfferOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferDetail {
    pub id: String,
    pub code: String,
    pub title: String,
    #[serde(default)]
    pub supplier_cost_cents: i64,
    #[serde(default)]
    pub fee_percent_bps: i64,
    #[serde(default)]
    pub fee_fixed_cents: i64,
    #[serde(default)]
    pub shipping_cost_cents: i64,
    #[serde(default)]
    pub current_price_cents: i64,
    #[serde(default)]
    pub target_margin_bps: i64,
    #[serde(default)]
    pub tax_data: TaxData,
    pub status: String,
    #[serde(default)]
    pub pricing: PricingCalculation,
    #[serde(default)]
    pub divergences: Vec<DivergenceItem>,
    pub created_at: String,
    pub updated_at: String,
}

impl OfferDetail {
    pub fn status_enum(&self) -> OfferStatus {
        OfferStatus::parse(&self.status)
    }

    pub fn status_label(&self) -> &'static str {
        self.status_enum().label()
    }
}

/// Oferta resumida no painel de margens (`OfferSummaryDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferSummary {
    pub id: String,
    pub code: String,
    pub title: String,
    #[serde(default)]
    pub current_price_cents: i64,
    #[serde(default)]
    pub margin_bps: i64,
    #[serde(default)]
    pub target_margin_bps: i64,
    #[serde(default)]
    pub suggested_price_cents: i64,
    #[serde(default)]
    pub divergence_count: i64,
    #[serde(default)]
    pub max_severity: Option<String>,
    pub status: String,
}

impl OfferSummary {
    pub fn status_enum(&self) -> OfferStatus {
        OfferStatus::parse(&self.status)
    }

    pub fn status_label(&self) -> &'static str {
        self.status_enum().label()
    }

    pub fn max_severity_label(&self) -> &'static str {
        self.max_severity
            .as_deref()
            .map(DivergenceSeverity::parse)
            .map(|severity| severity.label())
            .unwrap_or("—")
    }
}

/// Página de ofertas (`OfferPageOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferPage {
    #[serde(default)]
    pub items: Vec<OfferSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl OfferPage {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

/// Resultado da simulação (`PricingSimulationOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PricingSimulationOut {
    #[serde(default)]
    pub you_receive_cents: i64,
    #[serde(default)]
    pub profit_cents: i64,
    #[serde(default)]
    pub margin_bps: i64,
    #[serde(default)]
    pub suggested_price_cents: i64,
    #[serde(default)]
    pub divergences: Vec<DivergenceItem>,
}

/// Erro de linha/campo da importação (`ImportRowErrorDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRowError {
    pub line: i64,
    pub field: String,
    pub message: String,
}

/// Relatório de importação (`OfferImportReportDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub total_rows: i64,
    pub accepted_rows: i64,
    pub rejected_rows: i64,
    #[serde(default)]
    pub errors: Vec<ImportRowError>,
}

/// Linha do relatório de divergências (`DivergenceOutDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DivergenceReportItem {
    pub offer_id: String,
    pub code: String,
    pub title: String,
    pub kind: String,
    pub severity: String,
    pub message: String,
    #[serde(default)]
    pub current_price_cents: i64,
    #[serde(default)]
    pub suggested_price_cents: i64,
    #[serde(default)]
    pub current_margin_bps: i64,
    #[serde(default)]
    pub target_margin_bps: i64,
}

impl DivergenceReportItem {
    pub fn kind_enum(&self) -> DivergenceKind {
        DivergenceKind::parse(&self.kind)
    }

    pub fn severity_enum(&self) -> DivergenceSeverity {
        DivergenceSeverity::parse(&self.severity)
    }

    pub fn kind_label(&self) -> &'static str {
        self.kind_enum().label()
    }

    pub fn severity_label(&self) -> &'static str {
        self.severity_enum().label()
    }
}

/// Página do relatório de divergências (`DivergenceReportDTO`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DivergenceReport {
    #[serde(default)]
    pub items: Vec<DivergenceReportItem>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl DivergenceReport {
    pub fn total_pages(&self) -> u32 {
        if self.per_page == 0 || self.total <= 0 {
            return 1;
        }
        (self.total as u64).div_ceil(u64::from(self.per_page)) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_parse_serialize_and_label() {
        assert_eq!(OfferStatus::parse("inactive"), OfferStatus::Inactive);
        assert_eq!(OfferStatus::parse("other"), OfferStatus::Active);
        assert_eq!(OfferStatus::Active.as_str(), "Active");
        assert_eq!(OfferStatus::Inactive.label(), "Inativa");
        assert_eq!(OfferStatus::all().len(), 2);

        assert_eq!(
            DivergenceKind::parse("margin_below_target"),
            DivergenceKind::MarginBelowTarget
        );
        assert_eq!(DivergenceKind::parse("other"), DivergenceKind::Loss);
        assert_eq!(DivergenceKind::Loss.label(), "Prejuízo");
        assert_eq!(DivergenceKind::all().len(), 5);

        assert_eq!(
            DivergenceSeverity::parse("CRITICAL"),
            DivergenceSeverity::Critical
        );
        assert_eq!(DivergenceSeverity::parse("other"), DivergenceSeverity::Low);
        assert_eq!(DivergenceSeverity::Critical.label(), "Crítica");
        assert_eq!(DivergenceSeverity::all().len(), 4);
    }

    #[test]
    fn deserializes_offer_detail_and_page() {
        let detail: OfferDetail = serde_json::from_str(
            r#"{"id":"o1","code":"SKU-001","title":"Organizador","supplier_cost_cents":10000,"fee_percent_bps":0,"fee_fixed_cents":0,"shipping_cost_cents":0,"current_price_cents":12500,"target_margin_bps":2000,"tax_data":{"ncm":null,"ean":null,"csosn":"102"},"status":"Active","pricing":{"you_receive_cents":12500,"profit_cents":2500,"margin_bps":2000,"suggested_price_cents":12500},"divergences":[{"kind":"MissingTaxData","severity":"Low","message":"tax data is missing"}],"created_at":"2026-12-31T10:00:00Z","updated_at":"2026-12-31T10:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(detail.code, "SKU-001");
        assert_eq!(detail.status_label(), "Ativa");
        assert_eq!(detail.tax_data.ncm, None);
        assert_eq!(detail.tax_data.csosn.as_deref(), Some("102"));
        assert_eq!(detail.divergences[0].kind_label(), "Dado fiscal ausente");
        assert_eq!(detail.divergences[0].severity_label(), "Baixa");

        let page: OfferPage = serde_json::from_str(
            r#"{"items":[{"id":"o1","code":"SKU-001","title":"Organizador","current_price_cents":12500,"margin_bps":2000,"target_margin_bps":2000,"suggested_price_cents":12500,"divergence_count":1,"max_severity":"Low","status":"Active"}],"page":1,"per_page":20,"total":41}"#,
        )
        .unwrap();
        assert_eq!(page.total_pages(), 3);
        assert_eq!(page.items[0].status_label(), "Ativa");
        assert_eq!(page.items[0].max_severity_label(), "Baixa");
        assert_eq!(OfferPage::default().total_pages(), 1);
    }

    #[test]
    fn deserializes_report_and_simulation_with_defaults() {
        let report: DivergenceReport = serde_json::from_str(
            r#"{"items":[{"offer_id":"o1","code":"SKU-E","title":"Oferta","kind":"Loss","severity":"Critical","message":"loss","current_price_cents":13000,"suggested_price_cents":17143,"current_margin_bps":-231,"target_margin_bps":2000}],"page":1,"per_page":20,"total":1}"#,
        )
        .unwrap();
        assert_eq!(report.total_pages(), 1);
        assert_eq!(report.items[0].kind_label(), "Prejuízo");
        assert_eq!(report.items[0].severity_label(), "Crítica");
        assert_eq!(DivergenceReport::default().total_pages(), 1);

        let simulation: PricingSimulationOut = serde_json::from_str(
            r#"{"you_receive_cents":12500,"profit_cents":2500,"margin_bps":2000,"suggested_price_cents":12500,"divergences":[]}"#,
        )
        .unwrap();
        assert_eq!(simulation.margin_bps, 2_000);
    }
}
