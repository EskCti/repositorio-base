use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use shared_kernel::{DomainErrors, DomainResult};
use tracing::Instrument;

use crate::modules::bulk::domain::ports::{
    BulkJobRepository, BulkOrderRepository, BulkRowErrorRepository, OrderFileParser,
};
use crate::modules::bulk::domain::{BulkJob, BulkJobStatus, JobId};
use crate::telemetry::metrics;
use crate::telemetry::spans;

use super::job_not_found;

/// Tamanho máximo de cada lote persistido em transação.
pub const PERSIST_BATCH_SIZE: usize = 500;

/// Porta de execução de um job, implementada pelo caso de uso e usada pelo runner.
#[async_trait]
pub trait BulkJobProcessor: Send + Sync {
    async fn process(&self, job_id: JobId) -> DomainResult<()>;
}

/// Processa um `BulkJob` persistido: valida o arquivo, grava pedidos/erros em
/// chunks, atualiza progresso e define o status final.
pub struct ProcessBulkJobUseCase {
    jobs: Arc<dyn BulkJobRepository>,
    orders: Arc<dyn BulkOrderRepository>,
    row_errors: Arc<dyn BulkRowErrorRepository>,
    parsers: Vec<Arc<dyn OrderFileParser>>,
    max_rows: usize,
}

impl ProcessBulkJobUseCase {
    pub fn new(
        jobs: Arc<dyn BulkJobRepository>,
        orders: Arc<dyn BulkOrderRepository>,
        row_errors: Arc<dyn BulkRowErrorRepository>,
        parser: Arc<dyn OrderFileParser>,
        max_rows: usize,
    ) -> Self {
        Self::from_parsers(jobs, orders, row_errors, vec![parser], max_rows)
    }

    pub fn from_parsers(
        jobs: Arc<dyn BulkJobRepository>,
        orders: Arc<dyn BulkOrderRepository>,
        row_errors: Arc<dyn BulkRowErrorRepository>,
        parsers: Vec<Arc<dyn OrderFileParser>>,
        max_rows: usize,
    ) -> Self {
        Self {
            jobs,
            orders,
            row_errors,
            parsers,
            max_rows,
        }
    }

    pub async fn execute(&self, job_id: JobId) -> DomainResult<()> {
        let span = tracing::info_span!(
            "bulk_job",
            job_id = %job_id,
            status = tracing::field::Empty,
            error = tracing::field::Empty
        );
        let result = async move { self.process(job_id).await }
            .instrument(span.clone())
            .await;
        if let Err(errors) = &result {
            span.record("status", "Failed");
            spans::record_error(&span, join_errors(errors));
        }
        result
    }

    async fn process(&self, job_id: JobId) -> DomainResult<()> {
        let mut job = self
            .jobs
            .find_by_id(&job_id)
            .await?
            .ok_or_else(|| DomainErrors::single("bulk job not found"))?;
        if job.status() != BulkJobStatus::Pending {
            tracing::Span::current().record("status", job.status().as_str());
            tracing::info!(
                job_id = %job_id,
                status = job.status().as_str(),
                "bulk job skipped because it is not pending"
            );
            return Ok(());
        }

        let Some(content) = job.content().map(<[u8]>::to_vec) else {
            return self
                .mark_failed(&mut job, "stored file content is missing")
                .await;
        };

        let now = Utc::now();
        job.start(now)?;
        self.jobs.update(&job).await?;
        tracing::info!(job_id = %job_id, format = job.format().as_str(), "bulk job processing started");

        if let Err(errors) = self.row_errors.delete_by_job(&job_id).await {
            return self
                .mark_failed(
                    &mut job,
                    format!(
                        "failed to clear previous row errors: {}",
                        join_errors(&errors)
                    ),
                )
                .await;
        }
        if let Err(errors) = self.orders.delete_by_job(&job_id).await {
            return self
                .mark_failed(
                    &mut job,
                    format!("failed to clear previous orders: {}", join_errors(&errors)),
                )
                .await;
        }

        let Some(parser) = self
            .parsers
            .iter()
            .find(|parser| parser.format() == job.format())
            .cloned()
        else {
            return self
                .mark_failed(&mut job, "unsupported file format for bulk processing")
                .await;
        };

        let parsed = match parser.parse(&job_id, &content, self.max_rows) {
            Ok(parsed) => parsed,
            Err(errors) => {
                return self.mark_failed(&mut job, join_errors(&errors)).await;
            }
        };

        let total_rows = parsed.total_rows.max(0);
        let success_rows = parsed.success_rows.clamp(0, total_rows);
        let error_rows = parsed.error_rows();

        job.record_progress(total_rows, 0, 0, 0)?;
        self.jobs.update(&job).await?;

        let mut persisted_errors = 0_i64;
        let error_chunks: Vec<_> = parsed.errors.chunks(PERSIST_BATCH_SIZE).collect();
        for (index, chunk) in error_chunks.iter().enumerate() {
            if let Err(errors) = self.row_errors.insert_batch(chunk).await {
                return self
                    .mark_failed(
                        &mut job,
                        format!("failed to persist row errors: {}", join_errors(&errors)),
                    )
                    .await;
            }
            let is_last = index + 1 == error_chunks.len();
            let rows_done = (index + 1) * PERSIST_BATCH_SIZE;
            persisted_errors = if is_last {
                error_rows
            } else {
                proportional(
                    error_rows,
                    rows_done.min(parsed.errors.len()),
                    parsed.errors.len(),
                )
            };
            job.record_progress(total_rows, persisted_errors, 0, persisted_errors)?;
            self.jobs.update(&job).await?;
        }

        let order_chunks: Vec<_> = parsed.orders.chunks(PERSIST_BATCH_SIZE).collect();
        for (index, chunk) in order_chunks.iter().enumerate() {
            if let Err(errors) = self.orders.insert_batch(chunk).await {
                return self
                    .mark_failed(
                        &mut job,
                        format!("failed to persist orders: {}", join_errors(&errors)),
                    )
                    .await;
            }
            let is_last = index + 1 == order_chunks.len();
            let orders_done = (index + 1) * PERSIST_BATCH_SIZE;
            let persisted_success = if is_last {
                success_rows
            } else {
                proportional(
                    success_rows,
                    orders_done.min(parsed.orders.len()),
                    parsed.orders.len(),
                )
            };
            let processed = persisted_success.saturating_add(persisted_errors);
            job.record_progress(total_rows, processed, persisted_success, persisted_errors)?;
            self.jobs.update(&job).await?;
        }

        job.record_progress(
            total_rows,
            success_rows.saturating_add(error_rows),
            success_rows,
            error_rows,
        )?;
        let final_status = if error_rows > 0 {
            BulkJobStatus::CompletedWithErrors
        } else {
            BulkJobStatus::Completed
        };
        job.finish(final_status, Utc::now())?;
        self.jobs.update(&job).await?;

        metrics::record_bulk_job(final_status.as_str());
        metrics::record_bulk_rows(success_rows, error_rows);
        tracing::Span::current().record("status", final_status.as_str());
        tracing::info!(
            job_id = %job_id,
            status = final_status.as_str(),
            total_rows,
            success_rows,
            error_rows,
            "bulk job processing finished"
        );
        Ok(())
    }

    async fn mark_failed(&self, job: &mut BulkJob, reason: impl AsRef<str>) -> DomainResult<()> {
        let reason = reason.as_ref().trim();
        let reason = if reason.is_empty() {
            "bulk processing failed"
        } else {
            reason
        };
        job.fail(reason, Utc::now())?;
        self.jobs.update(job).await?;
        metrics::record_bulk_job(BulkJobStatus::Failed.as_str());
        let current = tracing::Span::current();
        current.record("status", BulkJobStatus::Failed.as_str());
        spans::record_error(&current, reason);
        tracing::error!(
            job_id = %job.id(),
            status = BulkJobStatus::Failed.as_str(),
            failure_reason = reason,
            "bulk job processing failed"
        );
        Ok(())
    }
}

#[async_trait]
impl BulkJobProcessor for ProcessBulkJobUseCase {
    async fn process(&self, job_id: JobId) -> DomainResult<()> {
        self.execute(job_id).await
    }
}

fn join_errors(errors: &DomainErrors) -> String {
    let joined = errors
        .as_slice()
        .iter()
        .map(|error| error.message().trim())
        .filter(|message| !message.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    if joined.is_empty() {
        "bulk processing failed".to_string()
    } else {
        joined
    }
}

fn proportional(total: i64, done: usize, len: usize) -> i64 {
    if total <= 0 || done == 0 {
        return 0;
    }
    if len == 0 || done >= len {
        return total;
    }
    ((i128::from(total) * done as i128) / len as i128) as i64
}

// Mantém o helper de erro de job ausente disponível para extensões do módulo.
const _: fn() -> DomainErrors = job_not_found;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::modules::bulk::application::test_support::{
        order_repository, parsed_file, row_error_repository, sample_job, sample_order,
        sample_row_error, FakeBulkJobRepository, FakeBulkOrderRepository,
        FakeBulkRowErrorRepository, FakeOrderFileParser,
    };
    use crate::modules::bulk::domain::ports::OrderFileParser;
    use crate::modules::bulk::domain::{FileFormat, FileHash, FileName, JobId, ParsedOrderFile};

    struct Fixture {
        jobs: Arc<FakeBulkJobRepository>,
        orders: Arc<FakeBulkOrderRepository>,
        row_errors: Arc<FakeBulkRowErrorRepository>,
        parser: Arc<FakeOrderFileParser>,
    }

    impl Fixture {
        fn new(format: FileFormat, parsed: ParsedOrderFile) -> (Self, JobId) {
            let jobs = Arc::new(FakeBulkJobRepository::new());
            let job = sample_job(1, format.as_str());
            let job_id = *job.id();
            jobs.insert(job);
            let parser = Arc::new(FakeOrderFileParser::with_parsed(format, parsed));
            (
                Self {
                    jobs,
                    orders: Arc::new(FakeBulkOrderRepository::new()),
                    row_errors: Arc::new(FakeBulkRowErrorRepository::new()),
                    parser,
                },
                job_id,
            )
        }

        fn use_case(&self, max_rows: usize) -> ProcessBulkJobUseCase {
            ProcessBulkJobUseCase::new(
                self.jobs.clone(),
                self.orders.clone(),
                self.row_errors.clone(),
                self.parser.clone(),
                max_rows,
            )
        }
    }

    fn pending_job_without_content() -> (BulkJob, JobId) {
        let job = BulkJob::restore(
            JobId::new_v4(),
            uuid::Uuid::new_v4(),
            FileName::try_new("missing.csv").unwrap(),
            FileFormat::Csv,
            FileHash::try_new(&"c".repeat(64)).unwrap(),
            4,
            None,
            BulkJobStatus::Pending,
            0,
            0,
            0,
            0,
            None,
            Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap(),
            None,
            None,
        );
        let id = *job.id();
        (job, id)
    }

    fn parsed_with(
        total_rows: i64,
        success_rows: i64,
        orders: Vec<crate::modules::bulk::domain::BulkOrder>,
        errors: Vec<crate::modules::bulk::domain::BulkRowError>,
    ) -> ParsedOrderFile {
        parsed_file(total_rows, success_rows, orders, errors)
    }

    #[tokio::test]
    async fn completed_job_persists_orders_and_cleans_content() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(1, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let orders = Arc::new(FakeBulkOrderRepository::new());
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        let parsed = parsed_with(
            2,
            2,
            vec![
                sample_order(job_id, "C1", "01"),
                sample_order(job_id, "C2", "01"),
            ],
            vec![],
        );
        let parser = Arc::new(FakeOrderFileParser::with_parsed(FileFormat::Csv, parsed));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders.clone(),
            row_errors.clone(),
            parser.clone(),
            100,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Completed);
        assert_eq!(stored.total_rows(), 2);
        assert_eq!(stored.processed_rows(), 2);
        assert_eq!(stored.success_rows(), 2);
        assert_eq!(stored.error_rows(), 0);
        assert!(stored.content().is_none());
        assert!(stored.started_at().is_some());
        assert!(stored.finished_at().is_some());
        assert_eq!(orders.count(), 2);
        assert_eq!(orders.batch_sizes(), vec![2]);
        assert_eq!(row_errors.count(), 0);
        assert_eq!(parser.calls(), 1);
        assert_eq!(parser.last_max_rows(), Some(100));
        assert_eq!(orders.delete_calls(), 1);
        assert_eq!(row_errors.delete_calls(), 1);
    }

    #[tokio::test]
    async fn completed_with_errors_persists_report_and_counts() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(2, "xml");
        let job_id = *job.id();
        jobs.insert(job);
        let orders = Arc::new(FakeBulkOrderRepository::new());
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        let parsed = parsed_with(
            3,
            1,
            vec![sample_order(job_id, "C1", "01")],
            vec![
                sample_row_error(job_id, 2, Some("quantidade"), "must be greater than zero"),
                sample_row_error(job_id, 2, Some("preco_unitario"), "must not be negative"),
                sample_row_error(job_id, 3, None, "order must have at least one item"),
            ],
        );
        let parser = Arc::new(FakeOrderFileParser::with_parsed(FileFormat::Xml, parsed));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders.clone(),
            row_errors.clone(),
            parser,
            100,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::CompletedWithErrors);
        assert_eq!(stored.total_rows(), 3);
        assert_eq!(stored.processed_rows(), 3);
        assert_eq!(stored.success_rows(), 1);
        assert_eq!(stored.error_rows(), 2);
        assert!(stored.failure_reason().is_none());
        assert!(stored.content().is_none());
        assert_eq!(orders.count(), 1);
        assert_eq!(row_errors.count(), 3);
    }

    #[tokio::test]
    async fn chunks_orders_and_errors_at_500_and_reports_progress() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(3, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let orders_repo = Arc::new(FakeBulkOrderRepository::new());
        let errors_repo = Arc::new(FakeBulkRowErrorRepository::new());
        let order_list = (0..501)
            .map(|index| sample_order(job_id, &format!("C{index:04}"), "01"))
            .collect();
        let error_list = (0..502)
            .map(|index| sample_row_error(job_id, i64::from(index) + 1, None, "invalid"))
            .collect();
        let parser = Arc::new(FakeOrderFileParser::with_parsed(
            FileFormat::Csv,
            parsed_with(1003, 501, order_list, error_list),
        ));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders_repo.clone(),
            errors_repo.clone(),
            parser,
            10_000,
        );

        use_case.execute(job_id).await.unwrap();

        assert_eq!(orders_repo.batch_sizes(), vec![500, 1]);
        assert_eq!(errors_repo.batch_sizes(), vec![500, 2]);
        assert_eq!(orders_repo.count(), 501);
        assert_eq!(errors_repo.count(), 502);
        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::CompletedWithErrors);
        assert_eq!(stored.total_rows(), 1003);
        assert_eq!(stored.processed_rows(), 1003);
        assert_eq!(stored.success_rows(), 501);
        assert_eq!(stored.error_rows(), 502);
    }

    #[tokio::test]
    async fn parse_error_marks_failed_with_reason_and_cleans_content() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(4, "xml");
        let job_id = *job.id();
        jobs.insert(job);
        let orders = Arc::new(FakeBulkOrderRepository::new());
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        let parser = Arc::new(FakeOrderFileParser::with_error(
            FileFormat::Xml,
            DomainErrors::single("XML DTD/ENTITY declarations are not allowed"),
        ));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders.clone(),
            row_errors.clone(),
            parser,
            100,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Failed);
        assert_eq!(
            stored.failure_reason(),
            Some("XML DTD/ENTITY declarations are not allowed")
        );
        assert!(stored.content().is_none());
        assert_eq!(orders.delete_calls(), 1);
        assert_eq!(row_errors.delete_calls(), 1);
    }

    #[tokio::test]
    async fn row_limit_error_marks_failed() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(5, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let parser = Arc::new(FakeOrderFileParser::with_error(
            FileFormat::Csv,
            DomainErrors::single("row limit exceeded: maximum is 2"),
        ));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            Arc::new(FakeBulkOrderRepository::new()),
            Arc::new(FakeBulkRowErrorRepository::new()),
            parser,
            2,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Failed);
        assert_eq!(
            stored.failure_reason(),
            Some("row limit exceeded: maximum is 2")
        );
    }

    #[tokio::test]
    async fn skips_non_pending_jobs_and_rejects_missing_job() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(6, "csv");
        let mut processing = job.clone();
        processing
            .start(Utc.with_ymd_and_hms(2026, 12, 1, 12, 1, 0).unwrap())
            .unwrap();
        let job_id = *job.id();
        jobs.insert(processing);
        let orders = Arc::new(FakeBulkOrderRepository::new());
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        let parser = Arc::new(FakeOrderFileParser::new(FileFormat::Csv));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders.clone(),
            row_errors.clone(),
            parser.clone(),
            100,
        );

        use_case.execute(job_id).await.unwrap();
        assert_eq!(parser.calls(), 0);
        assert_eq!(orders.delete_calls(), 0);
        assert_eq!(
            jobs.get(&job_id).unwrap().status(),
            BulkJobStatus::Processing
        );

        let missing = JobId::new_v4();
        let errors = use_case.execute(missing).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "bulk job not found");
    }

    #[tokio::test]
    async fn missing_content_marks_failed() {
        let (job, job_id) = pending_job_without_content();
        let jobs = Arc::new(FakeBulkJobRepository::new());
        jobs.insert(job);
        let parser = Arc::new(FakeOrderFileParser::new(FileFormat::Csv));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            Arc::new(FakeBulkOrderRepository::new()),
            Arc::new(FakeBulkRowErrorRepository::new()),
            parser.clone(),
            100,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Failed);
        assert_eq!(
            stored.failure_reason(),
            Some("stored file content is missing")
        );
        assert_eq!(parser.calls(), 0);
    }

    #[tokio::test]
    async fn persistence_failures_mark_job_failed() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(7, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let orders = Arc::new(FakeBulkOrderRepository::new());
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        orders.fail_insert();
        let parsed = parsed_with(1, 1, vec![sample_order(job_id, "C1", "01")], vec![]);
        let parser = Arc::new(FakeOrderFileParser::with_parsed(FileFormat::Csv, parsed));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            orders.clone(),
            row_errors.clone(),
            parser.clone(),
            100,
        );

        use_case.execute(job_id).await.unwrap();
        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Failed);
        assert_eq!(
            stored.failure_reason(),
            Some("failed to persist orders: database error")
        );

        let jobs2 = Arc::new(FakeBulkJobRepository::new());
        let job2 = sample_job(8, "csv");
        let job_id2 = *job2.id();
        jobs2.insert(job2);
        let errors2 = Arc::new(FakeBulkRowErrorRepository::new());
        errors2.fail_insert();
        let parsed2 = parsed_with(
            1,
            0,
            vec![],
            vec![sample_row_error(job_id2, 1, None, "invalid")],
        );
        let parser2 = Arc::new(FakeOrderFileParser::with_parsed(FileFormat::Csv, parsed2));
        let use_case2 = ProcessBulkJobUseCase::new(
            jobs2.clone(),
            Arc::new(FakeBulkOrderRepository::new()),
            errors2,
            parser2,
            100,
        );
        use_case2.execute(job_id2).await.unwrap();
        assert_eq!(
            jobs2.get(&job_id2).unwrap().failure_reason(),
            Some("failed to persist row errors: database error")
        );
    }

    #[tokio::test]
    async fn cleanup_failure_marks_job_failed() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(9, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        let row_errors = Arc::new(FakeBulkRowErrorRepository::new());
        row_errors.fail_delete();
        let parser = Arc::new(FakeOrderFileParser::new(FileFormat::Csv));
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            Arc::new(FakeBulkOrderRepository::new()),
            row_errors,
            parser.clone(),
            100,
        );

        use_case.execute(job_id).await.unwrap();

        let stored = jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Failed);
        assert_eq!(
            stored.failure_reason(),
            Some("failed to clear previous row errors: database error")
        );
        assert_eq!(parser.calls(), 0);
    }

    #[tokio::test]
    async fn start_update_and_find_errors_propagate() {
        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(10, "csv");
        let job_id = *job.id();
        jobs.insert(job);
        jobs.fail_update();
        let use_case = ProcessBulkJobUseCase::new(
            jobs.clone(),
            Arc::new(FakeBulkOrderRepository::new()),
            Arc::new(FakeBulkRowErrorRepository::new()),
            Arc::new(FakeOrderFileParser::new(FileFormat::Csv)),
            100,
        );
        assert!(use_case.execute(job_id).await.is_err());
        assert_eq!(jobs.get(&job_id).unwrap().status(), BulkJobStatus::Pending);

        jobs.fail_find();
        let not_found = use_case.execute(job_id).await.unwrap_err();
        assert_eq!(not_found.as_slice()[0].message(), "database error");
    }

    #[tokio::test]
    async fn zero_orders_and_errors_completes_with_zero_counters() {
        let (fixture, job_id) = Fixture::new(
            FileFormat::Csv,
            ParsedOrderFile {
                total_rows: 0,
                success_rows: 0,
                orders: vec![],
                errors: vec![],
            },
        );
        fixture.use_case(100).execute(job_id).await.unwrap();
        let stored = fixture.jobs.get(&job_id).unwrap();
        assert_eq!(stored.status(), BulkJobStatus::Completed);
        assert_eq!(stored.processed_rows(), 0);
        assert_eq!(stored.error_rows(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn bulk_span_records_status_and_error_attributes() {
        use crate::telemetry::spans::test_support::capture_logs;

        let jobs = Arc::new(FakeBulkJobRepository::new());
        let job = sample_job(4, "xml");
        let job_id = *job.id();
        jobs.insert(job);
        let parser = Arc::new(FakeOrderFileParser::with_error(
            FileFormat::Xml,
            DomainErrors::single("XML DTD/ENTITY declarations are not allowed"),
        ));
        let use_case = ProcessBulkJobUseCase::new(
            jobs,
            Arc::new(FakeBulkOrderRepository::new()),
            Arc::new(FakeBulkRowErrorRepository::new()),
            parser,
            100,
        );

        let (buffer, guard) = capture_logs();
        use_case.execute(job_id).await.unwrap();
        drop(guard);

        let captured = buffer.contents();
        let lines: Vec<serde_json::Value> = captured
            .lines()
            .map(|line| serde_json::from_str(line).expect("json log"))
            .collect();
        let error_event = lines
            .iter()
            .find(|line| line["fields"]["message"] == "operation failed")
            .unwrap_or_else(|| panic!("missing bulk error event: {captured}"));
        assert_eq!(error_event["fields"]["error"], true);
        assert_eq!(
            error_event["fields"]["reason"],
            "XML DTD/ENTITY declarations are not allowed"
        );
        let span = &error_event["span"];
        assert_eq!(span["job_id"], job_id.to_string());
        assert_eq!(span["status"], "Failed");
        assert_eq!(span["error"], true);
    }

    #[test]
    fn helper_progress_and_processor_impl() {
        assert_eq!(proportional(100, 0, 10), 0);
        assert_eq!(proportional(100, 5, 10), 50);
        assert_eq!(proportional(100, 10, 10), 100);
        assert_eq!(proportional(0, 3, 10), 0);
        assert_eq!(
            join_errors(&DomainErrors::single("  ")),
            "bulk processing failed"
        );
        assert_eq!(
            join_errors(&{
                let mut values = DomainErrors::single("a");
                values.extend(DomainErrors::single("b"));
                values
            }),
            "a; b"
        );

        let _ = order_repository(Arc::new(FakeBulkOrderRepository::new()));
        let _ = row_error_repository(Arc::new(FakeBulkRowErrorRepository::new()));
        let parser: Arc<dyn OrderFileParser> = Arc::new(FakeOrderFileParser::new(FileFormat::Csv));
        assert_eq!(parser.format(), FileFormat::Csv);
    }
}
