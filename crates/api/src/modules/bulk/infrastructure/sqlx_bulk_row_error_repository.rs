use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};
use sqlx::{FromRow, PgPool};

use crate::modules::bulk::domain::ports::{BulkRowErrorRepository, Page};
use crate::modules::bulk::domain::{BulkRowError, JobId, RowNumber};

#[derive(Clone)]
pub struct SqlxBulkRowErrorRepository {
    pool: PgPool,
}

impl SqlxBulkRowErrorRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct BulkRowErrorRow {
    row_number: i64,
    field: Option<String>,
    message: String,
}

impl BulkRowErrorRow {
    fn to_domain(&self, job_id: &JobId) -> DomainResult<BulkRowError> {
        let row_number = RowNumber::try_new(self.row_number)?;
        Ok(BulkRowError::restore(
            *job_id,
            row_number,
            self.field.clone(),
            self.message.clone(),
        ))
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "bulk row error persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl BulkRowErrorRepository for SqlxBulkRowErrorRepository {
    async fn insert_batch(&self, errors: &[BulkRowError]) -> DomainResult<()> {
        if errors.is_empty() {
            return Ok(());
        }
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        for error in errors {
            sqlx::query(
                r#"
                INSERT INTO bulk_row_errors (job_id, row_number, field, message)
                VALUES ($1, $2, $3, $4)
                "#,
            )
            .bind(*error.job_id().as_uuid())
            .bind(error.row_number().as_i64())
            .bind(error.field())
            .bind(error.message())
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)
    }

    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()> {
        sqlx::query("DELETE FROM bulk_row_errors WHERE job_id = $1")
            .bind(*job_id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }

    async fn list_by_job(
        &self,
        job_id: &JobId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkRowError>> {
        let job_uuid = *job_id.as_uuid();
        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM bulk_row_errors WHERE job_id = $1")
                .bind(job_uuid)
                .fetch_one(&self.pool)
                .await
                .map_err(db_error)?;

        let limit = i64::from(per_page);
        let offset = i64::from(page.saturating_sub(1)) * limit;
        let rows = sqlx::query_as::<_, BulkRowErrorRow>(
            r#"
            SELECT row_number, field, message
            FROM bulk_row_errors
            WHERE job_id = $1
            ORDER BY row_number ASC, id ASC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(job_uuid)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let items = rows
            .iter()
            .map(|row| row.to_domain(job_id))
            .collect::<DomainResult<Vec<_>>>()?;
        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_maps_to_domain_error() {
        let job_id = JobId::new_v4();
        let row = BulkRowErrorRow {
            row_number: 3,
            field: Some("numero".into()),
            message: "order number must not be blank".into(),
        };
        let error = row.to_domain(&job_id).unwrap();
        assert_eq!(*error.job_id(), job_id);
        assert_eq!(error.row_number().as_i64(), 3);
        assert_eq!(error.field(), Some("numero"));
        assert_eq!(error.message(), "order number must not be blank");
    }

    #[test]
    fn row_rejects_non_positive_row_number() {
        let job_id = JobId::new_v4();
        let row = BulkRowErrorRow {
            row_number: 0,
            field: None,
            message: "bad".into(),
        };
        assert!(row.to_domain(&job_id).is_err());
    }
}
