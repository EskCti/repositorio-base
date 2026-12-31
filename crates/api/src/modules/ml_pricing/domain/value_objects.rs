use std::fmt;

use shared_kernel::{DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

fn invalid(message: &str) -> DomainErrors {
    DomainErrors::single(message)
}

/// Identidade de uma oferta (`ml_pricing_offers.id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferId(Uuid);

impl OfferId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| invalid("invalid offer id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for OfferId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl From<Uuid> for OfferId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for OfferId {}

/// Código/SKU normalizado da oferta (`trim` + maiúsculas, 1..=64).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OfferCode(String);

impl OfferCode {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(invalid("code must not be empty"));
        }
        if trimmed.chars().count() > 64 {
            return Err(invalid("code must be at most 64 characters"));
        }
        Ok(Self(trimmed.to_uppercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for OfferCode {}

/// Título do anúncio (`trim`, 2..=200 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProductTitle(String);

impl ProductTitle {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        let length = trimmed.chars().count();
        if !(2..=200).contains(&length) {
            return Err(invalid("title must be between 2 and 200 characters"));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ProductTitle {}

/// Dinheiro em centavos inteiros de BRL (sem `f64` — RN-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Money(i64);

impl Money {
    pub fn try_new(cents: i64) -> DomainResult<Self> {
        Ok(Self(cents))
    }

    pub fn from_cents(cents: i64) -> Self {
        Self(cents)
    }

    pub fn cents(&self) -> i64 {
        self.0
    }
}

impl ValueObject for Money {}

/// Percentual em basis points (`u32`, 10.000 = 100%).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BasisPoints(u32);

impl BasisPoints {
    pub const MAX: u32 = 10_000;

    pub fn try_new(raw: i64) -> DomainResult<Self> {
        if !(0..=i64::from(Self::MAX)).contains(&raw) {
            return Err(invalid("basis points must be between 0 and 10000"));
        }
        Ok(Self(raw as u32))
    }

    pub fn as_u32(&self) -> u32 {
        self.0
    }
}

impl ValueObject for BasisPoints {}

/// Custo do fornecedor (`>= 0`; zero sinaliza custo ausente).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SupplierCost(Money);

impl SupplierCost {
    pub fn try_new(cents: i64) -> DomainResult<Self> {
        if cents < 0 {
            return Err(invalid(
                "supplier_cost must be greater than or equal to zero",
            ));
        }
        Ok(Self(Money::try_new(cents)?))
    }

    pub fn cents(&self) -> i64 {
        self.0.cents()
    }

    pub fn money(&self) -> Money {
        self.0
    }
}

impl ValueObject for SupplierCost {}

/// Tarifa do marketplace: percentual (bps) + fixa (centavos), ambos `>= 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MarketplaceFee {
    percent_bps: BasisPoints,
    fixed_cents: Money,
}

impl MarketplaceFee {
    pub fn try_new(percent_bps: i64, fixed_cents: i64) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        let percent = match BasisPoints::try_new(percent_bps) {
            Ok(value) => Some(value),
            Err(_) => {
                errors.extend(invalid(
                    "marketplace_fee_percent must be between 0 and 10000 basis points",
                ));
                None
            }
        };
        if fixed_cents < 0 {
            errors.extend(invalid(
                "marketplace_fee_fixed must be greater than or equal to zero",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self {
            percent_bps: percent.expect("validated fee percent"),
            fixed_cents: Money::try_new(fixed_cents)?,
        })
    }

    pub fn percent_bps(&self) -> u32 {
        self.percent_bps.as_u32()
    }

    pub fn fixed_cents(&self) -> i64 {
        self.fixed_cents.cents()
    }
}

impl ValueObject for MarketplaceFee {}

/// Frete fixo por item (`>= 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShippingCost(Money);

impl ShippingCost {
    pub fn try_new(cents: i64) -> DomainResult<Self> {
        if cents < 0 {
            return Err(invalid(
                "shipping_cost must be greater than or equal to zero",
            ));
        }
        Ok(Self(Money::try_new(cents)?))
    }

    pub fn cents(&self) -> i64 {
        self.0.cents()
    }

    pub fn money(&self) -> Money {
        self.0
    }
}

impl ValueObject for ShippingCost {}

/// Preço atual de venda (`> 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SalePrice(Money);

impl SalePrice {
    pub fn try_new(cents: i64) -> DomainResult<Self> {
        if cents <= 0 {
            return Err(invalid("current_price must be greater than zero"));
        }
        Ok(Self(Money::try_new(cents)?))
    }

    pub fn cents(&self) -> i64 {
        self.0.cents()
    }

    pub fn money(&self) -> Money {
        self.0
    }
}

impl ValueObject for SalePrice {}

/// Margem alvo (0..=10.000 bps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TargetMargin(BasisPoints);

impl TargetMargin {
    pub fn try_new(raw: i64) -> DomainResult<Self> {
        let bps = BasisPoints::try_new(raw)
            .map_err(|_| invalid("target_margin must be between 0 and 10000 basis points"))?;
        Ok(Self(bps))
    }

    pub fn as_u32(&self) -> u32 {
        self.0.as_u32()
    }
}

impl ValueObject for TargetMargin {}

fn try_digits(raw: &str, lengths: &[usize], message: &str) -> DomainResult<String> {
    let trimmed = raw.trim();
    if !trimmed.chars().all(|character| character.is_ascii_digit())
        || !lengths.contains(&trimmed.len())
    {
        return Err(invalid(message));
    }
    Ok(trimmed.to_string())
}

/// NCM com exatamente 8 dígitos.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ncm(String);

impl Ncm {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        try_digits(raw, &[8], "ncm must have exactly 8 digits").map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Ncm {}

/// EAN/GTIN com 8, 12, 13 ou 14 dígitos.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ean(String);

impl Ean {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        try_digits(
            raw,
            &[8, 12, 13, 14],
            "ean must have 8, 12, 13 or 14 digits",
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Ean {}

/// CSOSN com exatamente 3 dígitos.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Csosn(String);

impl Csosn {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        try_digits(raw, &[3], "csosn must have exactly 3 digits").map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Csosn {}

/// Dados fiscais opcionais, copiados da fonte, **sem default** (RN-015).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaxData {
    ncm: Option<Ncm>,
    ean: Option<Ean>,
    csosn: Option<Csosn>,
}

fn parse_optional<T>(
    raw: Option<&str>,
    parser: fn(&str) -> DomainResult<T>,
    errors: &mut DomainErrors,
) -> Option<T> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty())?;
    match parser(raw) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

impl TaxData {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn try_new(
        ncm: Option<&str>,
        ean: Option<&str>,
        csosn: Option<&str>,
    ) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        let ncm = parse_optional(ncm, Ncm::try_new, &mut errors);
        let ean = parse_optional(ean, Ean::try_new, &mut errors);
        let csosn = parse_optional(csosn, Csosn::try_new, &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self { ncm, ean, csosn })
    }

    pub fn ncm(&self) -> Option<&Ncm> {
        self.ncm.as_ref()
    }

    pub fn ean(&self) -> Option<&Ean> {
        self.ean.as_ref()
    }

    pub fn csosn(&self) -> Option<&Csosn> {
        self.csosn.as_ref()
    }

    pub fn ncm_str(&self) -> Option<&str> {
        self.ncm.as_ref().map(Ncm::as_str)
    }

    pub fn ean_str(&self) -> Option<&str> {
        self.ean.as_ref().map(Ean::as_str)
    }

    pub fn csosn_str(&self) -> Option<&str> {
        self.csosn.as_ref().map(Csosn::as_str)
    }

    pub fn has_missing(&self) -> bool {
        self.ncm.is_none() || self.ean.is_none() || self.csosn.is_none()
    }
}

impl ValueObject for TaxData {}

/// Status da oferta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OfferStatus {
    #[default]
    Active,
    Inactive,
}

impl OfferStatus {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            _ => Err(invalid("status must be Active or Inactive")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Inactive => "Inactive",
        }
    }
}

impl ValueObject for OfferStatus {}

/// Tipo de divergência de anúncio (RN-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DivergenceKind {
    Loss,
    MarginBelowTarget,
    MissingCost,
    MissingTaxData,
    InvalidTaxData,
}

impl DivergenceKind {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let normalized = normalize_enum(raw);
        match normalized.as_str() {
            "loss" => Ok(Self::Loss),
            "marginbelowtarget" => Ok(Self::MarginBelowTarget),
            "missingcost" => Ok(Self::MissingCost),
            "missingtaxdata" => Ok(Self::MissingTaxData),
            "invalidtaxdata" => Ok(Self::InvalidTaxData),
            _ => Err(invalid("invalid divergence kind")),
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
}

impl ValueObject for DivergenceKind {}

/// Severidade da divergência (ordem crescente: Low < Medium < High < Critical).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DivergenceSeverity {
    Low,
    Medium,
    High,
    Critical,
}

impl DivergenceSeverity {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match normalize_enum(raw).as_str() {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "critical" => Ok(Self::Critical),
            _ => Err(invalid("invalid divergence severity")),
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
}

impl ValueObject for DivergenceSeverity {}

fn normalize_enum(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|character| *character != '_' && *character != '-' && *character != ' ')
        .collect::<String>()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_code_normalizes_trim_and_case() {
        let code = OfferCode::try_new("  sku-001 ").unwrap();
        assert_eq!(code.as_str(), "SKU-001");
    }

    #[test]
    fn offer_code_rejects_empty_and_too_long() {
        assert!(OfferCode::try_new("   ").is_err());
        assert!(OfferCode::try_new(&"A".repeat(65)).is_err());
        assert!(OfferCode::try_new(&"A".repeat(64)).is_ok());
    }

    #[test]
    fn title_validates_length() {
        assert!(ProductTitle::try_new("A").is_err());
        assert!(ProductTitle::try_new("  AB  ").unwrap().as_str() == "AB");
        assert!(ProductTitle::try_new(&"A".repeat(201)).is_err());
        assert!(ProductTitle::try_new(&"A".repeat(200)).is_ok());
    }

    #[test]
    fn money_and_basis_points_are_deterministic_integers() {
        assert_eq!(Money::try_new(12_500).unwrap().cents(), 12_500);
        assert_eq!(BasisPoints::try_new(10_000).unwrap().as_u32(), 10_000);
        assert!(BasisPoints::try_new(10_001).is_err());
        assert!(BasisPoints::try_new(-1).is_err());
    }

    #[test]
    fn numeric_vos_enforce_bounds() {
        assert!(SupplierCost::try_new(0).is_ok());
        assert!(SupplierCost::try_new(-1).is_err());
        assert!(ShippingCost::try_new(0).is_ok());
        assert!(ShippingCost::try_new(-1).is_err());
        assert!(SalePrice::try_new(1).is_ok());
        assert!(SalePrice::try_new(0).is_err());
        assert!(TargetMargin::try_new(0).is_ok());
        assert!(TargetMargin::try_new(10_000).is_ok());
        assert!(TargetMargin::try_new(10_001).is_err());
    }

    #[test]
    fn marketplace_fee_accumulates_percent_and_fixed_errors() {
        let errors = MarketplaceFee::try_new(10_001, -1).unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
        let fee = MarketplaceFee::try_new(1_200, 400).unwrap();
        assert_eq!(fee.percent_bps(), 1_200);
        assert_eq!(fee.fixed_cents(), 400);
    }

    #[test]
    fn fiscal_vos_validate_digit_formats_and_accumulate() {
        assert!(Ncm::try_new("39249000").is_ok());
        assert!(Ncm::try_new("123").is_err());
        assert!(Ean::try_new("7891234567895").is_ok());
        assert!(Ean::try_new("12345678").is_ok());
        assert!(Ean::try_new("123456789012").is_ok());
        assert!(Ean::try_new("12345678901234").is_ok());
        assert!(Ean::try_new("123").is_err());
        assert!(Csosn::try_new("102").is_ok());
        assert!(Csosn::try_new("12").is_err());

        let errors = TaxData::try_new(Some("123"), Some("123"), Some("12")).unwrap_err();
        assert_eq!(errors.as_slice().len(), 3);
    }

    #[test]
    fn tax_data_empty_fields_remain_none_without_defaults() {
        let tax = TaxData::try_new(None, Some("   "), None).unwrap();
        assert!(tax.ncm().is_none());
        assert!(tax.ean().is_none());
        assert!(tax.csosn().is_none());
        assert!(tax.has_missing());
    }

    #[test]
    fn tax_data_accepts_complete_values() {
        let tax = TaxData::try_new(Some("39249000"), Some("7891234567895"), Some("102")).unwrap();
        assert!(!tax.has_missing());
        assert_eq!(tax.ncm_str(), Some("39249000"));
        assert_eq!(tax.ean_str(), Some("7891234567895"));
        assert_eq!(tax.csosn_str(), Some("102"));
    }

    #[test]
    fn status_and_divergence_enums_parse_and_render() {
        assert_eq!(OfferStatus::parse("active").unwrap(), OfferStatus::Active);
        assert_eq!(OfferStatus::parse("Inactive").unwrap().as_str(), "Inactive");
        assert!(OfferStatus::parse("archived").is_err());
        assert_eq!(
            DivergenceKind::parse("margin_below_target").unwrap(),
            DivergenceKind::MarginBelowTarget
        );
        assert_eq!(DivergenceKind::parse("Loss").unwrap().as_str(), "Loss");
        assert!(DivergenceKind::parse("other").is_err());
        assert_eq!(
            DivergenceSeverity::parse("critical").unwrap(),
            DivergenceSeverity::Critical
        );
        assert!(DivergenceSeverity::parse("other").is_err());
        assert!(DivergenceSeverity::Low < DivergenceSeverity::Critical);
    }
}
