use chrono::{DateTime, Utc};
use shared_kernel::{DomainErrors, DomainResult};

use super::value_objects::{
    MarketplaceFee, OfferCode, OfferId, OfferStatus, ProductTitle, SalePrice, ShippingCost,
    SupplierCost, TargetMargin, TaxData,
};

/// Dados fiscais brutos de entrada (opcionais; vazio vira ausente, sem default).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaxDataInput {
    pub ncm: Option<String>,
    pub ean: Option<String>,
    pub csosn: Option<String>,
}

/// Dados de criação/atualização de uma oferta (entrada da aplicação).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OfferInput {
    pub code: String,
    pub title: String,
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    pub tax_data: TaxDataInput,
    pub status: Option<String>,
}

fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

fn parse_status(raw: Option<&str>, default: OfferStatus) -> DomainResult<OfferStatus> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => OfferStatus::parse(value),
        None => Ok(default),
    }
}

/// Aggregate root de uma oferta/anúncio monitorado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    id: OfferId,
    code: OfferCode,
    title: ProductTitle,
    supplier_cost: SupplierCost,
    fee: MarketplaceFee,
    shipping_cost: ShippingCost,
    current_price: SalePrice,
    target_margin: TargetMargin,
    tax_data: TaxData,
    status: OfferStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Offer {
    pub fn create(id: OfferId, input: OfferInput, now: DateTime<Utc>) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        let code = accumulate(OfferCode::try_new(&input.code), &mut errors);
        let title = accumulate(ProductTitle::try_new(&input.title), &mut errors);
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
                input.tax_data.ncm.as_deref(),
                input.tax_data.ean.as_deref(),
                input.tax_data.csosn.as_deref(),
            ),
            &mut errors,
        );
        let status = accumulate(
            parse_status(input.status.as_deref(), OfferStatus::Active),
            &mut errors,
        );
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self {
            id,
            code: code.expect("validated code"),
            title: title.expect("validated title"),
            supplier_cost: supplier_cost.expect("validated supplier cost"),
            fee: fee.expect("validated fee"),
            shipping_cost: shipping_cost.expect("validated shipping cost"),
            current_price: current_price.expect("validated current price"),
            target_margin: target_margin.expect("validated target margin"),
            tax_data: tax_data.expect("validated tax data"),
            status: status.expect("validated status"),
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: OfferId,
        code: OfferCode,
        title: ProductTitle,
        supplier_cost: SupplierCost,
        fee: MarketplaceFee,
        shipping_cost: ShippingCost,
        current_price: SalePrice,
        target_margin: TargetMargin,
        tax_data: TaxData,
        status: OfferStatus,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            code,
            title,
            supplier_cost,
            fee,
            shipping_cost,
            current_price,
            target_margin,
            tax_data,
            status,
            created_at,
            updated_at,
        }
    }

    pub fn update(&mut self, input: OfferInput, now: DateTime<Utc>) -> DomainResult<()> {
        let mut errors = DomainErrors::new();
        let code = accumulate(OfferCode::try_new(&input.code), &mut errors);
        let title = accumulate(ProductTitle::try_new(&input.title), &mut errors);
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
                input.tax_data.ncm.as_deref(),
                input.tax_data.ean.as_deref(),
                input.tax_data.csosn.as_deref(),
            ),
            &mut errors,
        );
        let status = accumulate(
            parse_status(input.status.as_deref(), self.status),
            &mut errors,
        );
        if !errors.is_empty() {
            return Err(errors);
        }
        self.code = code.expect("validated code");
        self.title = title.expect("validated title");
        self.supplier_cost = supplier_cost.expect("validated supplier cost");
        self.fee = fee.expect("validated fee");
        self.shipping_cost = shipping_cost.expect("validated shipping cost");
        self.current_price = current_price.expect("validated current price");
        self.target_margin = target_margin.expect("validated target margin");
        self.tax_data = tax_data.expect("validated tax data");
        self.status = status.expect("validated status");
        self.updated_at = now;
        Ok(())
    }

    pub fn update_title(&mut self, title: ProductTitle, now: DateTime<Utc>) {
        self.title = title;
        self.updated_at = now;
    }

    pub fn update_code(&mut self, code: OfferCode, now: DateTime<Utc>) {
        self.code = code;
        self.updated_at = now;
    }

    pub fn update_supplier_cost(&mut self, supplier_cost: SupplierCost, now: DateTime<Utc>) {
        self.supplier_cost = supplier_cost;
        self.updated_at = now;
    }

    pub fn update_fee(&mut self, fee: MarketplaceFee, now: DateTime<Utc>) {
        self.fee = fee;
        self.updated_at = now;
    }

    pub fn update_shipping_cost(&mut self, shipping_cost: ShippingCost, now: DateTime<Utc>) {
        self.shipping_cost = shipping_cost;
        self.updated_at = now;
    }

    pub fn update_current_price(&mut self, current_price: SalePrice, now: DateTime<Utc>) {
        self.current_price = current_price;
        self.updated_at = now;
    }

    pub fn update_target_margin(&mut self, target_margin: TargetMargin, now: DateTime<Utc>) {
        self.target_margin = target_margin;
        self.updated_at = now;
    }

    pub fn update_tax_data(&mut self, tax_data: TaxData, now: DateTime<Utc>) {
        self.tax_data = tax_data;
        self.updated_at = now;
    }

    pub fn activate(&mut self, now: DateTime<Utc>) {
        self.status = OfferStatus::Active;
        self.updated_at = now;
    }

    pub fn deactivate(&mut self, now: DateTime<Utc>) {
        self.status = OfferStatus::Inactive;
        self.updated_at = now;
    }

    pub fn id(&self) -> &OfferId {
        &self.id
    }

    pub fn code(&self) -> &OfferCode {
        &self.code
    }

    pub fn title(&self) -> &ProductTitle {
        &self.title
    }

    pub fn supplier_cost(&self) -> SupplierCost {
        self.supplier_cost
    }

    pub fn fee(&self) -> MarketplaceFee {
        self.fee
    }

    pub fn shipping_cost(&self) -> ShippingCost {
        self.shipping_cost
    }

    pub fn current_price(&self) -> SalePrice {
        self.current_price
    }

    pub fn target_margin(&self) -> TargetMargin {
        self.target_margin
    }

    pub fn tax_data(&self) -> &TaxData {
        &self.tax_data
    }

    pub fn status(&self) -> OfferStatus {
        self.status
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> OfferInput {
        OfferInput {
            code: " sku-001 ".into(),
            title: "Organizador de Gaveta".into(),
            supplier_cost_cents: 10_000,
            fee_percent_bps: 0,
            fee_fixed_cents: 0,
            shipping_cost_cents: 0,
            current_price_cents: 12_500,
            target_margin_bps: 2_000,
            tax_data: TaxDataInput::default(),
            status: None,
        }
    }

    #[test]
    fn create_normalizes_code_and_keeps_empty_tax_absent() {
        let now = Utc::now();
        let offer = Offer::create(OfferId::new_v4(), valid_input(), now).unwrap();
        assert_eq!(offer.code().as_str(), "SKU-001");
        assert_eq!(offer.status(), OfferStatus::Active);
        assert!(offer.tax_data().ncm().is_none());
        assert!(offer.tax_data().ean().is_none());
        assert!(offer.tax_data().csosn().is_none());
        assert_eq!(offer.created_at(), now);
        assert_eq!(offer.updated_at(), now);
    }

    #[test]
    fn create_accumulates_all_validation_errors() {
        let input = OfferInput {
            code: "".into(),
            title: "A".into(),
            supplier_cost_cents: -1,
            fee_percent_bps: 10_001,
            fee_fixed_cents: -1,
            shipping_cost_cents: -1,
            current_price_cents: 0,
            target_margin_bps: 10_001,
            tax_data: TaxDataInput {
                ncm: Some("123".into()),
                ean: Some("123".into()),
                csosn: Some("12".into()),
            },
            status: Some("archived".into()),
        };
        let errors = Offer::create(OfferId::new_v4(), input, Utc::now()).unwrap_err();
        assert!(errors.as_slice().len() >= 10);
    }

    #[test]
    fn update_replaces_fields_and_preserves_created_at() {
        let now = Utc::now();
        let mut offer = Offer::create(OfferId::new_v4(), valid_input(), now).unwrap();
        let later = now + chrono::Duration::minutes(5);
        let mut input = valid_input();
        input.title = "Novo título".into();
        input.current_price_cents = 15_000;
        input.status = Some("Inactive".into());
        offer.update(input, later).unwrap();
        assert_eq!(offer.title().as_str(), "Novo título");
        assert_eq!(offer.current_price().cents(), 15_000);
        assert_eq!(offer.status(), OfferStatus::Inactive);
        assert_eq!(offer.created_at(), now);
        assert_eq!(offer.updated_at(), later);
    }

    #[test]
    fn granular_updates_and_activation_work() {
        let now = Utc::now();
        let mut offer = Offer::create(OfferId::new_v4(), valid_input(), now).unwrap();
        let later = now + chrono::Duration::minutes(1);
        offer.update_title(ProductTitle::try_new("Outro título").unwrap(), later);
        offer.update_code(OfferCode::try_new("sku-002").unwrap(), later);
        offer.update_supplier_cost(SupplierCost::try_new(2_000).unwrap(), later);
        offer.update_fee(MarketplaceFee::try_new(1_200, 400).unwrap(), later);
        offer.update_shipping_cost(ShippingCost::try_new(300).unwrap(), later);
        offer.update_current_price(SalePrice::try_new(8_000).unwrap(), later);
        offer.update_target_margin(TargetMargin::try_new(1_500).unwrap(), later);
        offer.update_tax_data(
            TaxData::try_new(Some("39249000"), Some("7891234567895"), Some("102")).unwrap(),
            later,
        );
        offer.deactivate(later);
        assert_eq!(offer.status(), OfferStatus::Inactive);
        offer.activate(later);
        assert_eq!(offer.status(), OfferStatus::Active);
        assert_eq!(offer.code().as_str(), "SKU-002");
        assert_eq!(offer.target_margin().as_u32(), 1_500);
        assert_eq!(offer.tax_data().csosn_str(), Some("102"));
        assert_eq!(offer.updated_at(), later);
    }

    #[test]
    fn scenario_h_invalid_fiscal_data_accumulates_three_errors() {
        let input = OfferInput {
            tax_data: TaxDataInput {
                ncm: Some("123".into()),
                ean: Some("123".into()),
                csosn: Some("12".into()),
            },
            ..valid_input()
        };
        let errors = Offer::create(OfferId::new_v4(), input, Utc::now()).unwrap_err();
        let messages = errors
            .as_slice()
            .iter()
            .map(|error| error.message().to_string())
            .collect::<Vec<_>>();
        assert_eq!(messages.len(), 3);
        assert!(messages.iter().any(|message| message.starts_with("ncm")));
        assert!(messages.iter().any(|message| message.starts_with("ean")));
        assert!(messages.iter().any(|message| message.starts_with("csosn")));
    }
}
