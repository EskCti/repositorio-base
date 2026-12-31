use async_trait::async_trait;
use sqlx::PgPool;

use shared_kernel::DomainResult;

use super::sqlx_offer_repository::{db_error, OfferRow, OFFER_COLUMNS};
use crate::modules::ml_pricing::domain::ports::{
    DivergenceFilter, DivergenceView, OfferDetail, OfferFilter, OfferReadRepository, OfferSummary,
    Page, PageQuery,
};
use crate::modules::ml_pricing::domain::{
    Divergence, DivergencePolicy, MarginCalculator, Offer, OfferId, PricingCalculation,
};

#[derive(Clone)]
pub struct SqlxOfferReadRepository {
    pool: PgPool,
}

impl SqlxOfferReadRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn escape_like(raw: &str) -> String {
    let mut output = String::with_capacity(raw.len());
    for character in raw.chars() {
        if matches!(character, '\\' | '%' | '_') {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

fn like_pattern(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
        .map(|raw| format!("%{}%", escape_like(raw)))
}

fn page_slice<T>(items: Vec<T>, page: &PageQuery) -> Vec<T> {
    let per_page = page.per_page.max(1) as usize;
    let offset = page.page.saturating_sub(1) as usize * per_page;
    items.into_iter().skip(offset).take(per_page).collect()
}

fn calculate(offer: &Offer) -> DomainResult<(PricingCalculation, Vec<Divergence>)> {
    let calculation = MarginCalculator.calculate_for_offer(offer)?;
    let divergences = DivergencePolicy.evaluate(offer, &calculation);
    Ok((calculation, divergences))
}

pub(crate) fn summarize(offer: &Offer) -> DomainResult<(OfferSummary, Vec<Divergence>)> {
    let (calculation, divergences) = calculate(offer)?;
    let max_severity = divergences
        .iter()
        .map(|divergence| divergence.severity)
        .max();
    let summary = OfferSummary {
        id: *offer.id(),
        code: offer.code().clone(),
        title: offer.title().clone(),
        current_price_cents: offer.current_price().cents(),
        margin_bps: calculation.margin_bps,
        target_margin_bps: offer.target_margin().as_u32(),
        suggested_price_cents: calculation.suggested_price_cents,
        divergence_count: divergences.len(),
        max_severity,
        status: offer.status(),
    };
    Ok((summary, divergences))
}

pub(crate) fn divergence_views(offer: &Offer) -> DomainResult<Vec<DivergenceView>> {
    let (calculation, divergences) = calculate(offer)?;
    Ok(divergences
        .iter()
        .map(|divergence| DivergenceView {
            offer_id: *offer.id(),
            code: offer.code().clone(),
            title: offer.title().clone(),
            kind: divergence.kind,
            severity: divergence.severity,
            message: divergence.message.clone(),
            current_price_cents: offer.current_price().cents(),
            suggested_price_cents: calculation.suggested_price_cents,
            current_margin_bps: calculation.margin_bps,
            target_margin_bps: offer.target_margin().as_u32(),
        })
        .collect())
}

#[async_trait]
impl OfferReadRepository for SqlxOfferReadRepository {
    async fn list(
        &self,
        filter: &OfferFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<OfferSummary>> {
        let code = like_pattern(filter.code.as_deref());
        let title = like_pattern(filter.title.as_deref());
        let status = filter.status.map(|value| value.as_str().to_string());
        let sql = format!(
            r#"
            SELECT {OFFER_COLUMNS}
            FROM ml_pricing_offers
            WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\')
              AND ($2::text IS NULL OR title ILIKE $2 ESCAPE '\')
              AND ($3::text IS NULL OR status = $3)
            ORDER BY code ASC, id ASC
            "#
        );
        let rows = sqlx::query_as::<_, OfferRow>(&sql)
            .bind(&code)
            .bind(&title)
            .bind(&status)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        let mut summaries = Vec::with_capacity(rows.len());
        for row in &rows {
            let offer = row.to_domain()?;
            let (summary, divergences) = summarize(&offer)?;
            if let Some(severity) = filter.severity {
                if !divergences
                    .iter()
                    .any(|divergence| divergence.severity == severity)
                {
                    continue;
                }
            }
            summaries.push(summary);
        }
        let total = summaries.len() as i64;
        let items = page_slice(summaries, page);
        Ok(Page {
            items,
            page: page.page,
            per_page: page.per_page,
            total,
        })
    }

    async fn find_detail(&self, id: &OfferId) -> DomainResult<Option<OfferDetail>> {
        let sql = format!("SELECT {OFFER_COLUMNS} FROM ml_pricing_offers WHERE id = $1");
        let row = sqlx::query_as::<_, OfferRow>(&sql)
            .bind(*id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        match row {
            Some(row) => {
                let offer = row.to_domain()?;
                let (calculation, divergences) = calculate(&offer)?;
                Ok(Some(OfferDetail {
                    offer,
                    calculation,
                    divergences,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_divergences(
        &self,
        filter: &DivergenceFilter,
        page: &PageQuery,
    ) -> DomainResult<Page<DivergenceView>> {
        let sql =
            format!("SELECT {OFFER_COLUMNS} FROM ml_pricing_offers ORDER BY code ASC, id ASC");
        let rows = sqlx::query_as::<_, OfferRow>(&sql)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        let mut views = Vec::new();
        for row in &rows {
            let offer = row.to_domain()?;
            for view in divergence_views(&offer)? {
                if let Some(severity) = filter.severity {
                    if view.severity != severity {
                        continue;
                    }
                }
                if let Some(kind) = filter.kind {
                    if view.kind != kind {
                        continue;
                    }
                }
                views.push(view);
            }
        }
        views.sort_by(|left, right| {
            left.code
                .as_str()
                .cmp(right.code.as_str())
                .then(left.kind.cmp(&right.kind))
                .then(right.severity.cmp(&left.severity))
        });
        let total = views.len() as i64;
        let items = page_slice(views, page);
        Ok(Page {
            items,
            page: page.page,
            per_page: page.per_page,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use chrono::Utc;

    use crate::modules::ml_pricing::domain::{
        DivergenceKind, DivergenceSeverity, OfferCode, OfferId, OfferInput, TaxDataInput,
    };

    fn offer(code: &str, supplier_cost_cents: i64, current_price_cents: i64) -> Offer {
        Offer::create(
            OfferId::new_v4(),
            OfferInput {
                code: code.into(),
                title: "Oferta de teste".into(),
                supplier_cost_cents,
                fee_percent_bps: 1_000,
                fee_fixed_cents: 0,
                shipping_cost_cents: 2_000,
                current_price_cents,
                target_margin_bps: 2_000,
                tax_data: TaxDataInput::default(),
                status: None,
            },
            Utc::now(),
        )
        .unwrap()
    }

    #[test]
    fn escape_like_and_like_pattern_work() {
        assert_eq!(escape_like("100%_off\\path"), "100\\%\\_off\\\\path");
        assert_eq!(like_pattern(Some(" sku ")), Some("%sku%".into()));
        assert_eq!(like_pattern(Some("   ")), None);
        assert_eq!(like_pattern(None), None);
    }

    #[test]
    fn page_slice_respects_page_and_per_page() {
        let items = vec![1, 2, 3, 4, 5];
        assert_eq!(
            page_slice(
                items.clone(),
                &PageQuery {
                    page: 1,
                    per_page: 2
                }
            ),
            vec![1, 2]
        );
        assert_eq!(
            page_slice(
                items.clone(),
                &PageQuery {
                    page: 2,
                    per_page: 2
                }
            ),
            vec![3, 4]
        );
        assert_eq!(
            page_slice(
                items,
                &PageQuery {
                    page: 4,
                    per_page: 2
                }
            ),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn summarize_computes_margin_and_max_severity() {
        let offer = offer("SKU-001", 10_000, 13_000);
        let (summary, divergences) = summarize(&offer).unwrap();
        assert_eq!(summary.code, OfferCode::try_new("SKU-001").unwrap());
        assert_eq!(summary.margin_bps, -231);
        assert_eq!(summary.divergence_count, divergences.len());
        assert_eq!(summary.max_severity, Some(DivergenceSeverity::Critical));
    }

    #[test]
    fn divergence_views_map_all_divergences() {
        let offer = offer("SKU-002", 0, 10_000);
        let views = divergence_views(&offer).unwrap();
        assert!(views
            .iter()
            .any(|view| view.kind == DivergenceKind::MissingCost
                && view.severity == DivergenceSeverity::Medium));
        assert!(views
            .iter()
            .any(|view| view.kind == DivergenceKind::MissingTaxData
                && view.severity == DivergenceSeverity::Low));
        assert!(views.iter().all(|view| view.code.as_str() == "SKU-002"));
    }
}
