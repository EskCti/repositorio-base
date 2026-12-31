use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::divergence::Divergence;
use super::entities::Offer;
use super::services::PricingCalculation;
use super::value_objects::{
    DivergenceKind, DivergenceSeverity, OfferCode, OfferId, OfferStatus, ProductTitle,
};

/// Paginação de entrada (default page=1, per_page=20; 1..=100).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageQuery {
    pub page: u32,
    pub per_page: u32,
}

impl Default for PageQuery {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 20,
        }
    }
}

/// Página de resultados com metadados de paginação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Filtros da listagem de ofertas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfferFilter {
    pub code: Option<String>,
    pub title: Option<String>,
    pub status: Option<OfferStatus>,
    pub severity: Option<DivergenceSeverity>,
}

/// Filtros do relatório de divergências.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DivergenceFilter {
    pub severity: Option<DivergenceSeverity>,
    pub kind: Option<DivergenceKind>,
}

/// Read model resumido de oferta (painel de margens).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferSummary {
    pub id: OfferId,
    pub code: OfferCode,
    pub title: ProductTitle,
    pub current_price_cents: i64,
    pub margin_bps: i64,
    pub target_margin_bps: u32,
    pub suggested_price_cents: i64,
    pub divergence_count: usize,
    pub max_severity: Option<DivergenceSeverity>,
    pub status: OfferStatus,
}

/// Detalhe da oferta com cálculo e divergências.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferDetail {
    pub offer: Offer,
    pub calculation: PricingCalculation,
    pub divergences: Vec<Divergence>,
}

/// Linha do relatório de divergências.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DivergenceView {
    pub offer_id: OfferId,
    pub code: OfferCode,
    pub title: ProductTitle,
    pub kind: DivergenceKind,
    pub severity: DivergenceSeverity,
    pub message: String,
    pub current_price_cents: i64,
    pub suggested_price_cents: i64,
    pub current_margin_bps: i64,
    pub target_margin_bps: u32,
}

/// Erro de validação/parse de uma linha de importação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRowError {
    pub line: usize,
    pub field: String,
    pub message: String,
}

/// Oferta bruta extraída do CSV antes da validação de domínio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferDraft {
    pub code: String,
    pub title: String,
    pub supplier_cost_cents: i64,
    pub fee_percent_bps: i64,
    pub fee_fixed_cents: i64,
    pub shipping_cost_cents: i64,
    pub current_price_cents: i64,
    pub target_margin_bps: i64,
    pub ncm: Option<String>,
    pub ean: Option<String>,
    pub csosn: Option<String>,
    pub status: Option<String>,
}

/// Linha de importação: sucesso no parse ou lista completa de erros da linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRow {
    pub line: usize,
    pub result: Result<OfferDraft, Vec<ImportRowError>>,
}

#[async_trait]
pub trait OfferRepository: Send + Sync {
    async fn save(&self, offer: &Offer) -> DomainResult<()>;
    async fn find_by_id(&self, id: &OfferId) -> DomainResult<Option<Offer>>;
    async fn find_by_code(&self, code: &OfferCode) -> DomainResult<Option<Offer>>;
    async fn delete(&self, id: &OfferId) -> DomainResult<()>;
}

#[async_trait]
pub trait OfferReadRepository: Send + Sync {
    async fn list(
        &self,
        filter: &OfferFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<OfferSummary>>;
    async fn find_detail(&self, id: &OfferId) -> DomainResult<Option<OfferDetail>>;
    async fn list_divergences(
        &self,
        filter: &DivergenceFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<DivergenceView>>;
}

#[async_trait]
pub trait OfferImportPort: Send + Sync {
    async fn parse_csv(&self, bytes: &[u8]) -> DomainResult<Vec<ImportRow>>;
}

/// Porta futura de leitura de anúncios externos (fora do MVP — RN-019).
#[async_trait]
pub trait MarketplaceCatalogPort: Send + Sync {
    async fn fetch_listing_title(&self, code: &OfferCode) -> DomainResult<Option<String>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_query_default_is_page_one_with_twenty_items() {
        let page = PageQuery::default();
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
    }
}
