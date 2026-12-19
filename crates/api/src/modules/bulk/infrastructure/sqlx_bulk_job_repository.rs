use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::bulk::domain::ports::{BulkJobRepository, Page};
use crate::modules::bulk::domain::{BulkJob, BulkJobStatus, FileFormat, FileHash, FileName, JobId};

const JOB_COLUMNS: &str = r#"
    id, uploaded_by, file_name, format, file_sha256, file_size_bytes, content,
    status, total_rows, processed_rows, success_rows, error_rows, failure_reason,
    created_at, started_at, finished_at
"#;

const JOB_LIST_COLUMNS: &str = r#"
    id, uploaded_by, file_name, format, file_sha256, file_size_bytes,
    NULL::bytea AS content, status, total_rows, processed_rows, success_rows,
    error_rows, failure_reason, created_at, started_at, finished_at
"#;

#[derive(Clone)]
pub struct SqlxBulkJobRepository {
    pool: PgPool,
}

impl SqlxBulkJobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct BulkJobRow {
    id: Uuid,
    uploaded_by: Uuid,
    file_name: String,
    format: String,
    file_sha256: String,
    file_size_bytes: i64,
    content: Option<Vec<u8>>,
    status: String,
    total_rows: i64,
    processed_rows: i64,
    success_rows: i64,
    error_rows: i64,
    failure_reason: Option<String>,
    created_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

impl BulkJobRow {
    fn to_domain(&self) -> DomainResult<BulkJob> {
        if self.file_size_bytes < 0 {
            return Err(DomainErrors::single("file size must not be negative"));
        }
        let file_name = FileName::try_new(&self.file_name)?;
        let format = FileFormat::parse(&self.format)?;
        let file_sha256 = FileHash::try_new(&self.file_sha256)?;
        let status = BulkJobStatus::parse(&self.status)?;
        Ok(BulkJob::restore(
            JobId::new(self.id),
            self.uploaded_by,
            file_name,
            format,
            file_sha256,
            self.file_size_bytes,
            self.content.clone(),
            status,
            self.total_rows,
            self.processed_rows,
            self.success_rows,
            self.error_rows,
            self.failure_reason.clone(),
            self.created_at,
            self.started_at,
            self.finished_at,
        ))
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "bulk job persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl BulkJobRepository for SqlxBulkJobRepository {
    async fn insert_if_absent(&self, job: &BulkJob) -> DomainResult<bool> {
        let inserted = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO bulk_jobs (
                id, uploaded_by, file_name, format, file_sha256, file_size_bytes, content,
                status, total_rows, processed_rows, success_rows, error_rows, failure_reason,
                created_at, started_at, finished_at
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7,
                $8, $9, $10, $11, $12, $13,
                $14, $15, $16
            )
            ON CONFLICT (uploaded_by, file_sha256) DO NOTHING
            RETURNING id
            "#,
        )
        .bind(*job.id().as_uuid())
        .bind(job.uploaded_by())
        .bind(job.file_name().as_str())
        .bind(job.format().as_str())
        .bind(job.file_sha256().as_str())
        .bind(job.file_size_bytes())
        .bind(job.content())
        .bind(job.status().as_str())
        .bind(job.total_rows())
        .bind(job.processed_rows())
        .bind(job.success_rows())
        .bind(job.error_rows())
        .bind(job.failure_reason())
        .bind(job.created_at())
        .bind(job.started_at())
        .bind(job.finished_at())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(inserted.is_some())
    }

    async fn find_by_id(&self, id: &JobId) -> DomainResult<Option<BulkJob>> {
        let sql = format!("SELECT {JOB_COLUMNS} FROM bulk_jobs WHERE id = $1");
        let row = sqlx::query_as::<_, BulkJobRow>(&sql)
            .bind(*id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn find_by_uploader_and_hash(
        &self,
        uploaded_by: Uuid,
        file_hash: &FileHash,
    ) -> DomainResult<Option<BulkJob>> {
        let sql = format!(
            "SELECT {JOB_COLUMNS} FROM bulk_jobs WHERE uploaded_by = $1 AND file_sha256 = $2"
        );
        let row = sqlx::query_as::<_, BulkJobRow>(&sql)
            .bind(uploaded_by)
            .bind(file_hash.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn update(&self, job: &BulkJob) -> DomainResult<()> {
        sqlx::query(
            r#"
            UPDATE bulk_jobs
            SET content = $2,
                status = $3,
                total_rows = $4,
                processed_rows = $5,
                success_rows = $6,
                error_rows = $7,
                failure_reason = $8,
                started_at = $9,
                finished_at = $10
            WHERE id = $1
            "#,
        )
        .bind(*job.id().as_uuid())
        .bind(job.content())
        .bind(job.status().as_str())
        .bind(job.total_rows())
        .bind(job.processed_rows())
        .bind(job.success_rows())
        .bind(job.error_rows())
        .bind(job.failure_reason())
        .bind(job.started_at())
        .bind(job.finished_at())
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(())
    }

    async fn list(
        &self,
        status: Option<BulkJobStatus>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkJob>> {
        let status_value = status.map(|value| value.as_str().to_string());
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bulk_jobs WHERE ($1::text IS NULL OR status = $1)",
        )
        .bind(&status_value)
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;

        let limit = i64::from(per_page);
        let offset = i64::from(page.saturating_sub(1)) * limit;
        let sql = format!(
            r#"
            SELECT {JOB_LIST_COLUMNS}
            FROM bulk_jobs
            WHERE ($1::text IS NULL OR status = $1)
            ORDER BY created_at DESC, id DESC
            LIMIT $2 OFFSET $3
            "#
        );
        let rows = sqlx::query_as::<_, BulkJobRow>(&sql)
            .bind(&status_value)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        let items = rows
            .iter()
            .map(BulkJobRow::to_domain)
            .collect::<DomainResult<Vec<_>>>()?;

        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }

    async fn list_unfinished(&self) -> DomainResult<Vec<BulkJob>> {
        let sql = format!(
            r#"
            SELECT {JOB_COLUMNS}
            FROM bulk_jobs
            WHERE status IN ('Pending', 'Processing')
            ORDER BY created_at ASC, id ASC
            "#
        );
        let rows = sqlx::query_as::<_, BulkJobRow>(&sql)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        rows.iter().map(BulkJobRow::to_domain).collect()
    }

    async fn reset_interrupted(&self) -> DomainResult<Vec<JobId>> {
        let ids = sqlx::query_scalar::<_, Uuid>(
            r#"
            UPDATE bulk_jobs
            SET status = 'Pending', started_at = NULL
            WHERE status = 'Processing'
            RETURNING id
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(ids.into_iter().map(JobId::new).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn ts(second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, second).unwrap()
    }

    fn job_row() -> BulkJobRow {
        BulkJobRow {
            id: Uuid::new_v4(),
            uploaded_by: Uuid::new_v4(),
            file_name: "pedidos.csv".into(),
            format: "csv".into(),
            file_sha256: "a".repeat(64),
            file_size_bytes: 4,
            content: Some(b"data".to_vec()),
            status: "Processing".into(),
            total_rows: 5,
            processed_rows: 3,
            success_rows: 2,
            error_rows: 1,
            failure_reason: None,
            created_at: ts(0),
            started_at: Some(ts(1)),
            finished_at: None,
        }
    }

    #[test]
    fn row_maps_to_domain() {
        let row = job_row();
        let job = row.to_domain().unwrap();
        assert_eq!(*job.id().as_uuid(), row.id);
        assert_eq!(job.uploaded_by(), row.uploaded_by);
        assert_eq!(job.file_name().as_str(), "pedidos.csv");
        assert_eq!(job.format(), FileFormat::Csv);
        assert_eq!(job.file_sha256().as_str(), &"a".repeat(64));
        assert_eq!(job.file_size_bytes(), 4);
        assert_eq!(job.content(), Some(b"data".as_slice()));
        assert_eq!(job.status(), BulkJobStatus::Processing);
        assert_eq!(job.total_rows(), 5);
        assert_eq!(job.processed_rows(), 3);
        assert_eq!(job.success_rows(), 2);
        assert_eq!(job.error_rows(), 1);
        assert_eq!(job.failure_reason(), None);
        assert_eq!(job.created_at(), ts(0));
        assert_eq!(job.started_at(), Some(ts(1)));
        assert_eq!(job.finished_at(), None);
    }

    #[test]
    fn row_rejects_invalid_values() {
        let mut row = job_row();
        row.status = "Unknown".into();
        assert!(row.to_domain().is_err());

        let mut row = job_row();
        row.format = "json".into();
        assert!(row.to_domain().is_err());

        let mut row = job_row();
        row.file_sha256 = "short".into();
        assert!(row.to_domain().is_err());

        let mut row = job_row();
        row.file_name = "  ".into();
        assert!(row.to_domain().is_err());

        let mut row = job_row();
        row.file_size_bytes = -1;
        assert!(row.to_domain().is_err());
    }

    fn database_url() -> Option<String> {
        std::env::var("DATABASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
    }

    #[tokio::test]
    async fn persistence_flow_roundtrip_with_database() {
        let Some(database_url) = database_url() else {
            return;
        };
        let pool = PgPool::connect(&database_url).await.expect("database");
        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .expect("migrations");

        use crate::modules::bulk::domain::ports::{BulkOrderRepository, BulkRowErrorRepository};
        use crate::modules::bulk::domain::{
            Branch, BulkOrder, BulkOrderItem, BulkRowError, CustomerCode, Description, IssueDate,
            Money, OrderNumber, OrderStatus, ProductCode, Quantity, RowNumber, StoreCode,
        };
        use crate::modules::bulk::infrastructure::{
            SqlxBulkOrderRepository, SqlxBulkRowErrorRepository,
        };

        let uploaded_by = Uuid::new_v4();
        let job_id = JobId::new_v4();
        let job = BulkJob::new(
            job_id,
            uploaded_by,
            FileName::try_new("pedidos.csv").unwrap(),
            FileFormat::Csv,
            FileHash::try_new(&"b".repeat(64)).unwrap(),
            4,
            b"data".to_vec(),
            ts(0),
        )
        .unwrap();
        let jobs = SqlxBulkJobRepository::new(pool.clone());
        assert!(jobs.insert_if_absent(&job).await.unwrap());
        assert!(!jobs.insert_if_absent(&job).await.unwrap());

        let found = jobs.find_by_id(&job_id).await.unwrap().unwrap();
        assert_eq!(found.content(), Some(b"data".as_slice()));
        let by_hash = jobs
            .find_by_uploader_and_hash(uploaded_by, job.file_sha256())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(by_hash.id(), job.id());

        let mut processing = found;
        processing.start(ts(1)).unwrap();
        processing.record_progress(2, 1, 1, 0).unwrap();
        jobs.update(&processing).await.unwrap();
        let updated = jobs.find_by_id(&job_id).await.unwrap().unwrap();
        assert_eq!(updated.status(), BulkJobStatus::Processing);
        assert_eq!(updated.processed_rows(), 1);
        assert_eq!(updated.started_at(), Some(ts(1)));

        let order = BulkOrder::new(
            job_id,
            OrderNumber::try_new("C0001").unwrap(),
            Branch::try_new("01").unwrap(),
            CustomerCode::try_new("0001").unwrap(),
            StoreCode::try_new("01").unwrap(),
            IssueDate::parse("2026-12-01").unwrap(),
            OrderStatus::try_new("Aprovado").unwrap(),
            vec![BulkOrderItem::new(
                ProductCode::try_new("PA1").unwrap(),
                Description::try_new("Plano").unwrap(),
                Quantity::parse("2").unwrap(),
                Money::parse("10.50").unwrap(),
            )],
        )
        .unwrap();
        let orders = SqlxBulkOrderRepository::new(pool.clone());
        orders
            .insert_batch(std::slice::from_ref(&order))
            .await
            .unwrap();
        orders
            .insert_batch(std::slice::from_ref(&order))
            .await
            .unwrap();
        let order_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM bulk_orders WHERE job_id = $1")
                .bind(*job_id.as_uuid())
                .fetch_one(&pool)
                .await
                .unwrap();
        let item_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bulk_order_items i JOIN bulk_orders o ON o.id = i.order_id WHERE o.job_id = $1",
        )
        .bind(*job_id.as_uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(order_count, 1);
        assert_eq!(item_count, 1);

        let row_errors = SqlxBulkRowErrorRepository::new(pool.clone());
        let errors = vec![
            BulkRowError::new(
                job_id,
                RowNumber::try_new(2).unwrap(),
                Some("numero"),
                "blank",
            ),
            BulkRowError::new(job_id, RowNumber::try_new(3).unwrap(), None, "duplicate"),
        ];
        row_errors.insert_batch(&errors).await.unwrap();
        let first_page = row_errors.list_by_job(&job_id, 1, 1).await.unwrap();
        assert_eq!(first_page.total, 2);
        assert_eq!(first_page.page, 1);
        assert_eq!(first_page.per_page, 1);
        assert_eq!(first_page.items.len(), 1);
        assert_eq!(first_page.items[0].row_number().as_i64(), 2);
        assert_eq!(first_page.items[0].field(), Some("numero"));
        let second_page = row_errors.list_by_job(&job_id, 2, 1).await.unwrap();
        assert_eq!(second_page.items.len(), 1);
        assert_eq!(second_page.items[0].row_number().as_i64(), 3);
        row_errors.delete_by_job(&job_id).await.unwrap();
        assert_eq!(
            row_errors.list_by_job(&job_id, 1, 20).await.unwrap().total,
            0
        );

        orders.delete_by_job(&job_id).await.unwrap();
        let order_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM bulk_orders WHERE job_id = $1")
                .bind(*job_id.as_uuid())
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(order_count, 0);

        processing.record_progress(2, 2, 2, 0).unwrap();
        processing.finish(BulkJobStatus::Completed, ts(2)).unwrap();
        jobs.update(&processing).await.unwrap();
        let completed = jobs.find_by_id(&job_id).await.unwrap().unwrap();
        assert_eq!(completed.status(), BulkJobStatus::Completed);
        assert_eq!(completed.content(), None);
        assert_eq!(completed.finished_at(), Some(ts(2)));

        let list = jobs
            .list(Some(BulkJobStatus::Completed), 1, 100)
            .await
            .unwrap();
        assert!(list.items.iter().any(|item| item.id() == &job_id));
        assert!(list.total >= 1);
        let empty = jobs
            .list(Some(BulkJobStatus::Failed), 1, 100)
            .await
            .unwrap();
        assert!(empty
            .items
            .iter()
            .all(|item| item.status() == BulkJobStatus::Failed));

        let second_id = JobId::new_v4();
        let second = BulkJob::new(
            second_id,
            Uuid::new_v4(),
            FileName::try_new("secondo.xml").unwrap(),
            FileFormat::Xml,
            FileHash::try_new(&"c".repeat(64)).unwrap(),
            3,
            b"<x>".to_vec(),
            ts(3),
        )
        .unwrap();
        assert!(jobs.insert_if_absent(&second).await.unwrap());
        let mut processing_second = second;
        processing_second.start(ts(4)).unwrap();
        jobs.update(&processing_second).await.unwrap();

        let reset_ids = jobs.reset_interrupted().await.unwrap();
        assert!(reset_ids.contains(&second_id));
        let reset = jobs.find_by_id(&second_id).await.unwrap().unwrap();
        assert_eq!(reset.status(), BulkJobStatus::Pending);
        assert_eq!(reset.started_at(), None);
        let unfinished = jobs.list_unfinished().await.unwrap();
        assert!(unfinished.iter().any(|item| item.id() == &second_id));

        let paged = jobs.list(None, 1, 1).await.unwrap();
        assert_eq!(paged.items.len(), 1);
        assert!(paged.total >= 2);
        let second_page = jobs.list(None, 2, 1).await.unwrap();
        assert_eq!(second_page.items.len(), 1);

        sqlx::query("DELETE FROM bulk_jobs WHERE id = ANY($1)")
            .bind(vec![*job_id.as_uuid(), *second_id.as_uuid()])
            .execute(&pool)
            .await
            .unwrap();
    }
}
