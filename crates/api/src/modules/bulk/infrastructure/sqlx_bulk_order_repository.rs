use async_trait::async_trait;
use sqlx::PgPool;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::bulk::domain::ports::BulkOrderRepository;
use crate::modules::bulk::domain::{BulkOrder, JobId};

#[derive(Clone)]
pub struct SqlxBulkOrderRepository {
    pool: PgPool,
}

impl SqlxBulkOrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "bulk order persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl BulkOrderRepository for SqlxBulkOrderRepository {
    async fn insert_batch(&self, orders: &[BulkOrder]) -> DomainResult<()> {
        if orders.is_empty() {
            return Ok(());
        }
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        for order in orders {
            let inserted = sqlx::query_scalar::<_, uuid::Uuid>(
                r#"
                INSERT INTO bulk_orders (
                    id, job_id, order_number, branch, customer_code, store_code,
                    issue_date, order_status, total_value
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                ON CONFLICT (job_id, order_number, branch) DO NOTHING
                RETURNING id
                "#,
            )
            .bind(order.id())
            .bind(*order.job_id().as_uuid())
            .bind(order.order_number().as_str())
            .bind(order.branch().as_str())
            .bind(order.customer_code().as_str())
            .bind(order.store_code().as_str())
            .bind(order.issue_date().as_naive_date())
            .bind(order.order_status().as_str())
            .bind(order.total_value().as_decimal())
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_error)?;

            if inserted.is_none() {
                continue;
            }

            for item in order.items() {
                sqlx::query(
                    r#"
                    INSERT INTO bulk_order_items (
                        id, order_id, product_code, description, quantity, unit_price
                    )
                    VALUES ($1, $2, $3, $4, $5, $6)
                    ON CONFLICT (id) DO NOTHING
                    "#,
                )
                .bind(item.id())
                .bind(order.id())
                .bind(item.product_code().as_str())
                .bind(item.description().as_str())
                .bind(item.quantity().as_decimal())
                .bind(item.unit_price().as_decimal())
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
            }
        }
        tx.commit().await.map_err(db_error)
    }

    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()> {
        sqlx::query("DELETE FROM bulk_orders WHERE job_id = $1")
            .bind(*job_id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }
}
