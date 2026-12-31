use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::ml_pricing::domain::ports::{
    DivergenceFilter, DivergenceView, ImportRow, OfferDetail, OfferFilter, OfferImportPort,
    OfferReadRepository, OfferRepository, OfferSummary, Page, PageQuery,
};
use crate::modules::ml_pricing::domain::{
    DivergencePolicy, MarginCalculator, Offer, OfferId, OfferInput, TaxDataInput,
    OFFER_CODE_CONFLICT,
};

/// Repositório fake em memória para testes de aplicação.
#[derive(Default)]
pub struct FakeOfferRepository {
    offers: Mutex<HashMap<Uuid, Offer>>,
}

impl FakeOfferRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed(&self, offer: Offer) {
        self.offers
            .lock()
            .expect("offers lock")
            .insert(*offer.id().as_uuid(), offer);
    }

    pub fn count(&self) -> usize {
        self.offers.lock().expect("offers lock").len()
    }

    pub fn get(&self, id: &OfferId) -> Option<Offer> {
        self.offers
            .lock()
            .expect("offers lock")
            .get(id.as_uuid())
            .cloned()
    }

    pub fn find_by_code_value(&self, code: &str) -> Option<Offer> {
        self.offers
            .lock()
            .expect("offers lock")
            .values()
            .find(|offer| offer.code().as_str() == code)
            .cloned()
    }
}

#[async_trait]
impl OfferRepository for FakeOfferRepository {
    async fn save(&self, offer: &Offer) -> DomainResult<()> {
        let mut guard = self.offers.lock().expect("offers lock");
        if guard
            .values()
            .any(|existing| existing.code() == offer.code() && existing.id() != offer.id())
        {
            return Err(DomainErrors::single(OFFER_CODE_CONFLICT));
        }
        guard.insert(*offer.id().as_uuid(), offer.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: &OfferId) -> DomainResult<Option<Offer>> {
        Ok(self
            .offers
            .lock()
            .expect("offers lock")
            .get(id.as_uuid())
            .cloned())
    }

    async fn find_by_code(
        &self,
        code: &crate::modules::ml_pricing::domain::OfferCode,
    ) -> DomainResult<Option<Offer>> {
        Ok(self
            .offers
            .lock()
            .expect("offers lock")
            .values()
            .find(|offer| offer.code() == code)
            .cloned())
    }

    async fn delete(&self, id: &OfferId) -> DomainResult<()> {
        self.offers
            .lock()
            .expect("offers lock")
            .remove(id.as_uuid());
        Ok(())
    }
}

/// Repositório de leitura fake com resultados configuráveis.
pub struct FakeOfferReadRepository {
    pub summaries: Mutex<Page<OfferSummary>>,
    pub details: Mutex<HashMap<OfferId, OfferDetail>>,
    pub divergences: Mutex<Page<DivergenceView>>,
    pub last_filter: Mutex<Option<OfferFilter>>,
    pub last_page: Mutex<Option<PageQuery>>,
    pub last_divergence_filter: Mutex<Option<DivergenceFilter>>,
    pub last_divergence_page: Mutex<Option<PageQuery>>,
}

impl Default for FakeOfferReadRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeOfferReadRepository {
    pub fn new() -> Self {
        Self {
            summaries: Mutex::new(Page {
                items: Vec::new(),
                page: 1,
                per_page: 20,
                total: 0,
            }),
            details: Mutex::new(HashMap::new()),
            divergences: Mutex::new(Page {
                items: Vec::new(),
                page: 1,
                per_page: 20,
                total: 0,
            }),
            last_filter: Mutex::new(None),
            last_page: Mutex::new(None),
            last_divergence_filter: Mutex::new(None),
            last_divergence_page: Mutex::new(None),
        }
    }

    pub fn set_summaries(&self, page: Page<OfferSummary>) {
        *self.summaries.lock().expect("summaries lock") = page;
    }

    pub fn insert_detail(&self, detail: OfferDetail) {
        self.details
            .lock()
            .expect("details lock")
            .insert(*detail.offer.id(), detail);
    }

    pub fn set_divergences(&self, page: Page<DivergenceView>) {
        *self.divergences.lock().expect("divergences lock") = page;
    }
}

#[async_trait]
impl OfferReadRepository for FakeOfferReadRepository {
    async fn list(
        &self,
        filter: &OfferFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<OfferSummary>> {
        *self.last_filter.lock().expect("filter lock") = Some(filter.clone());
        *self.last_page.lock().expect("page lock") = Some(*page);
        Ok(self.summaries.lock().expect("summaries lock").clone())
    }

    async fn find_detail(&self, id: &OfferId) -> DomainResult<Option<OfferDetail>> {
        Ok(self.details.lock().expect("details lock").get(id).cloned())
    }

    async fn list_divergences(
        &self,
        filter: &DivergenceFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<DivergenceView>> {
        *self
            .last_divergence_filter
            .lock()
            .expect("divergence filter lock") = Some(filter.clone());
        *self
            .last_divergence_page
            .lock()
            .expect("divergence page lock") = Some(*page);
        Ok(self.divergences.lock().expect("divergences lock").clone())
    }
}

/// Porta de importação fake para testes de aplicação.
pub struct FakeOfferImportPort {
    rows: Mutex<Result<Vec<ImportRow>, DomainErrors>>,
    calls: Mutex<usize>,
}

impl FakeOfferImportPort {
    pub fn with_rows(rows: Vec<ImportRow>) -> Self {
        Self {
            rows: Mutex::new(Ok(rows)),
            calls: Mutex::new(0),
        }
    }

    pub fn with_error(error: DomainErrors) -> Self {
        Self {
            rows: Mutex::new(Err(error)),
            calls: Mutex::new(0),
        }
    }

    pub fn calls(&self) -> usize {
        *self.calls.lock().expect("calls lock")
    }
}

#[async_trait]
impl OfferImportPort for FakeOfferImportPort {
    async fn parse_csv(&self, _bytes: &[u8]) -> DomainResult<Vec<ImportRow>> {
        *self.calls.lock().expect("calls lock") += 1;
        self.rows.lock().expect("rows lock").clone()
    }
}

/// Entrada da oferta do cenário A (válida, sem dados fiscais).
pub fn sample_offer_input() -> OfferInput {
    OfferInput {
        code: "SKU-001".into(),
        title: "Organizador de Gaveta 4 Divisões".into(),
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

/// Oferta de teste a partir de uma entrada.
pub fn offer_from_input(input: OfferInput) -> Offer {
    Offer::create(OfferId::new_v4(), input, Utc::now()).expect("valid sample offer")
}

/// Oferta de teste do cenário A.
pub fn sample_offer() -> Offer {
    offer_from_input(sample_offer_input())
}

/// Oferta de teste com dados fiscais completos.
pub fn sample_offer_with_tax() -> Offer {
    let mut input = sample_offer_input();
    input.tax_data = TaxDataInput {
        ncm: Some("39249000".into()),
        ean: Some("7891234567895".into()),
        csosn: Some("102".into()),
    };
    offer_from_input(input)
}

/// DTO de entrada do cenário A.
pub fn sample_offer_dto() -> crate::modules::ml_pricing::application::dto::OfferInDTO {
    crate::modules::ml_pricing::application::dto::OfferInDTO {
        code: "SKU-001".into(),
        title: "Organizador de Gaveta 4 Divisões".into(),
        supplier_cost_cents: 10_000,
        fee_percent_bps: 0,
        fee_fixed_cents: 0,
        shipping_cost_cents: 0,
        current_price_cents: 12_500,
        target_margin_bps: 2_000,
        tax_data: None,
        status: None,
    }
}

/// Detalhe calculado de uma oferta (para fakes de leitura).
pub fn offer_detail(offer: &Offer) -> OfferDetail {
    let calculation = MarginCalculator
        .calculate_for_offer(offer)
        .expect("calculation");
    let divergences = DivergencePolicy.evaluate(offer, &calculation);
    OfferDetail {
        offer: offer.clone(),
        calculation,
        divergences,
    }
}
