use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::ml_pricing::domain::ports::OfferRepository;
use crate::modules::ml_pricing::domain::{
    MarketplaceFee, Offer, OfferCode, OfferId, OfferStatus, ProductTitle, SalePrice, ShippingCost,
    SupplierCost, TargetMargin, TaxData, DATABASE_ERROR, OFFER_CODE_CONFLICT,
};

pub(crate) const OFFER_COLUMNS: &str = r#"
    id, code, title, supplier_cost_cents, fee_percent_bps, fee_fixed_cents,
    shipping_cost_cents, current_price_cents, target_margin_bps,
    ncm, ean, csosn, status, created_at, updated_at
"#;

#[derive(Clone)]
pub struct SqlxOfferRepository {
    pool: PgPool,
}

impl SqlxOfferRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
pub(crate) struct OfferRow {
    pub(crate) id: Uuid,
    pub(crate) code: String,
    pub(crate) title: String,
    pub(crate) supplier_cost_cents: i64,
    pub(crate) fee_percent_bps: i32,
    pub(crate) fee_fixed_cents: i64,
    pub(crate) shipping_cost_cents: i64,
    pub(crate) current_price_cents: i64,
    pub(crate) target_margin_bps: i32,
    pub(crate) ncm: Option<String>,
    pub(crate) ean: Option<String>,
    pub(crate) csosn: Option<String>,
    pub(crate) status: String,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl OfferRow {
    pub(crate) fn to_domain(&self) -> DomainResult<Offer> {
        let code = OfferCode::try_new(&self.code)?;
        let title = ProductTitle::try_new(&self.title)?;
        let supplier_cost = SupplierCost::try_new(self.supplier_cost_cents)?;
        let fee = MarketplaceFee::try_new(i64::from(self.fee_percent_bps), self.fee_fixed_cents)?;
        let shipping_cost = ShippingCost::try_new(self.shipping_cost_cents)?;
        let current_price = SalePrice::try_new(self.current_price_cents)?;
        let target_margin = TargetMargin::try_new(i64::from(self.target_margin_bps))?;
        let tax_data = TaxData::try_new(
            self.ncm.as_deref(),
            self.ean.as_deref(),
            self.csosn.as_deref(),
        )?;
        let status = OfferStatus::parse(&self.status)?;
        Ok(Offer::reconstitute(
            OfferId::new(self.id),
            code,
            title,
            supplier_cost,
            fee,
            shipping_cost,
            current_price,
            target_margin,
            tax_data,
            status,
            self.created_at,
            self.updated_at,
        ))
    }
}

pub(crate) fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "ml pricing persistence error");
    DomainErrors::single(DATABASE_ERROR)
}

fn map_save_error(error: sqlx::Error) -> DomainErrors {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.is_unique_violation() {
            return DomainErrors::single(OFFER_CODE_CONFLICT);
        }
    }
    db_error(error)
}

#[async_trait]
impl OfferRepository for SqlxOfferRepository {
    async fn save(&self, offer: &Offer) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO ml_pricing_offers (
                id, code, title, supplier_cost_cents, fee_percent_bps, fee_fixed_cents,
                shipping_cost_cents, current_price_cents, target_margin_bps,
                ncm, ean, csosn, status, created_at, updated_at
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15
            )
            ON CONFLICT (id) DO UPDATE SET
                code = EXCLUDED.code,
                title = EXCLUDED.title,
                supplier_cost_cents = EXCLUDED.supplier_cost_cents,
                fee_percent_bps = EXCLUDED.fee_percent_bps,
                fee_fixed_cents = EXCLUDED.fee_fixed_cents,
                shipping_cost_cents = EXCLUDED.shipping_cost_cents,
                current_price_cents = EXCLUDED.current_price_cents,
                target_margin_bps = EXCLUDED.target_margin_bps,
                ncm = EXCLUDED.ncm,
                ean = EXCLUDED.ean,
                csosn = EXCLUDED.csosn,
                status = EXCLUDED.status,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(*offer.id().as_uuid())
        .bind(offer.code().as_str())
        .bind(offer.title().as_str())
        .bind(offer.supplier_cost().cents())
        .bind(offer.fee().percent_bps() as i32)
        .bind(offer.fee().fixed_cents())
        .bind(offer.shipping_cost().cents())
        .bind(offer.current_price().cents())
        .bind(offer.target_margin().as_u32() as i32)
        .bind(offer.tax_data().ncm_str())
        .bind(offer.tax_data().ean_str())
        .bind(offer.tax_data().csosn_str())
        .bind(offer.status().as_str())
        .bind(offer.created_at())
        .bind(offer.updated_at())
        .execute(&self.pool)
        .await
        .map_err(map_save_error)?;
        Ok(())
    }

    async fn find_by_id(&self, id: &OfferId) -> DomainResult<Option<Offer>> {
        let sql = format!("SELECT {OFFER_COLUMNS} FROM ml_pricing_offers WHERE id = $1");
        let row = sqlx::query_as::<_, OfferRow>(&sql)
            .bind(*id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn find_by_code(&self, code: &OfferCode) -> DomainResult<Option<Offer>> {
        let sql = format!("SELECT {OFFER_COLUMNS} FROM ml_pricing_offers WHERE code = $1");
        let row = sqlx::query_as::<_, OfferRow>(&sql)
            .bind(code.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn delete(&self, id: &OfferId) -> DomainResult<()> {
        sqlx::query("DELETE FROM ml_pricing_offers WHERE id = $1")
            .bind(*id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_row() -> OfferRow {
        let now = Utc::now();
        OfferRow {
            id: Uuid::new_v4(),
            code: "SKU-001".into(),
            title: "Organizador de Gaveta".into(),
            supplier_cost_cents: 10_000,
            fee_percent_bps: 0,
            fee_fixed_cents: 0,
            shipping_cost_cents: 0,
            current_price_cents: 12_500,
            target_margin_bps: 2_000,
            ncm: None,
            ean: None,
            csosn: None,
            status: "Active".into(),
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn row_maps_to_domain_offer() {
        let row = sample_row();
        let offer = row.to_domain().unwrap();
        assert_eq!(*offer.id(), OfferId::new(row.id));
        assert_eq!(offer.code().as_str(), "SKU-001");
        assert_eq!(offer.title().as_str(), "Organizador de Gaveta");
        assert_eq!(offer.supplier_cost().cents(), 10_000);
        assert_eq!(offer.fee().percent_bps(), 0);
        assert_eq!(offer.current_price().cents(), 12_500);
        assert_eq!(offer.target_margin().as_u32(), 2_000);
        assert!(offer.tax_data().ncm().is_none());
        assert_eq!(offer.status(), OfferStatus::Active);
        assert_eq!(offer.created_at(), row.created_at);
    }

    #[test]
    fn row_maps_tax_data_and_inactive_status() {
        let row = OfferRow {
            ncm: Some("39249000".into()),
            ean: Some("7891234567895".into()),
            csosn: Some("102".into()),
            status: "Inactive".into(),
            ..sample_row()
        };
        let offer = row.to_domain().unwrap();
        assert_eq!(offer.tax_data().ncm_str(), Some("39249000"));
        assert_eq!(offer.tax_data().ean_str(), Some("7891234567895"));
        assert_eq!(offer.tax_data().csosn_str(), Some("102"));
        assert_eq!(offer.status(), OfferStatus::Inactive);
    }

    #[test]
    fn row_rejects_invalid_values() {
        let invalid_price = OfferRow {
            current_price_cents: 0,
            ..sample_row()
        };
        assert!(invalid_price.to_domain().is_err());
        let invalid_tax = OfferRow {
            ncm: Some("123".into()),
            ..sample_row()
        };
        assert!(invalid_tax.to_domain().is_err());
    }
}
