//! Fakes in-memory para testes de domain/application do Bulk Process (sem Postgres).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::bulk::domain::ports::{
    BulkJobRepository, BulkOrderRepository, BulkRowErrorRepository, OrderFileParser, Page,
    ParsedOrderFile,
};
use crate::modules::bulk::domain::{
    Branch, BulkJob, BulkJobStatus, BulkOrder, BulkOrderItem, BulkRowError, CustomerCode,
    Description, FileFormat, FileHash, FileName, IssueDate, JobId, Money, OrderNumber, OrderStatus,
    ProductCode, Quantity, RowNumber, StoreCode,
};

use super::{database_error, DATABASE_ERROR};

#[derive(Debug, Default)]
struct FakeJobState {
    jobs: Vec<BulkJob>,
    fail_insert: bool,
    fail_next_insert: bool,
    decline_next_insert: bool,
    fail_find: bool,
    fail_update: bool,
    fail_list: bool,
    fail_unfinished: bool,
    fail_reset: bool,
}

/// Repositório fake em memória de `BulkJob` com filtro/paginação e falhas injetáveis.
#[derive(Clone, Default)]
pub struct FakeBulkJobRepository {
    state: Arc<Mutex<FakeJobState>>,
}

impl FakeBulkJobRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, job: BulkJob) {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .jobs
            .push(job);
    }

    pub fn count(&self) -> usize {
        self.state.lock().expect("fake bulk job lock").jobs.len()
    }

    pub fn last(&self) -> Option<BulkJob> {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .jobs
            .last()
            .cloned()
    }

    pub fn get(&self, id: &JobId) -> Option<BulkJob> {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .jobs
            .iter()
            .find(|job| job.id() == id)
            .cloned()
    }

    pub fn fail_insert(&self) {
        self.state.lock().expect("fake bulk job lock").fail_insert = true;
    }

    pub fn fail_next_insert(&self) {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .fail_next_insert = true;
    }

    /// Simula a corrida de `ON CONFLICT` sem linha existente.
    pub fn decline_next_insert(&self) {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .decline_next_insert = true;
    }

    pub fn fail_find(&self) {
        self.state.lock().expect("fake bulk job lock").fail_find = true;
    }

    pub fn allow_find(&self) {
        self.state.lock().expect("fake bulk job lock").fail_find = false;
    }

    pub fn fail_update(&self) {
        self.state.lock().expect("fake bulk job lock").fail_update = true;
    }

    pub fn fail_list(&self) {
        self.state.lock().expect("fake bulk job lock").fail_list = true;
    }

    pub fn fail_unfinished(&self) {
        self.state
            .lock()
            .expect("fake bulk job lock")
            .fail_unfinished = true;
    }

    pub fn fail_reset(&self) {
        self.state.lock().expect("fake bulk job lock").fail_reset = true;
    }
}

#[async_trait]
impl BulkJobRepository for FakeBulkJobRepository {
    async fn insert_if_absent(&self, job: &BulkJob) -> DomainResult<bool> {
        let mut state = self.state.lock().expect("fake bulk job lock");
        if state.fail_insert {
            return Err(database_error());
        }
        if state.fail_next_insert {
            state.fail_next_insert = false;
            return Err(database_error());
        }
        if state.decline_next_insert {
            state.decline_next_insert = false;
            return Ok(false);
        }
        let exists = state.jobs.iter().any(|existing| {
            existing.uploaded_by() == job.uploaded_by()
                && existing.file_sha256() == job.file_sha256()
        });
        if exists {
            return Ok(false);
        }
        state.jobs.push(job.clone());
        Ok(true)
    }

    async fn find_by_id(&self, id: &JobId) -> DomainResult<Option<BulkJob>> {
        let state = self.state.lock().expect("fake bulk job lock");
        if state.fail_find {
            return Err(database_error());
        }
        Ok(state.jobs.iter().find(|job| job.id() == id).cloned())
    }

    async fn find_by_uploader_and_hash(
        &self,
        uploaded_by: Uuid,
        file_hash: &FileHash,
    ) -> DomainResult<Option<BulkJob>> {
        let state = self.state.lock().expect("fake bulk job lock");
        if state.fail_find {
            return Err(database_error());
        }
        Ok(state
            .jobs
            .iter()
            .find(|job| job.uploaded_by() == uploaded_by && job.file_sha256() == file_hash)
            .cloned())
    }

    async fn update(&self, job: &BulkJob) -> DomainResult<()> {
        let mut state = self.state.lock().expect("fake bulk job lock");
        if state.fail_update {
            return Err(database_error());
        }
        let existing = state
            .jobs
            .iter_mut()
            .find(|existing| existing.id() == job.id())
            .ok_or_else(|| DomainErrors::single("fake job not found"))?;
        *existing = job.clone();
        Ok(())
    }

    async fn list(
        &self,
        status: Option<BulkJobStatus>,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkJob>> {
        let state = self.state.lock().expect("fake bulk job lock");
        if state.fail_list {
            return Err(database_error());
        }
        let mut items: Vec<BulkJob> = state
            .jobs
            .iter()
            .filter(|job| status.is_none_or(|expected| job.status() == expected))
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .created_at()
                .cmp(&left.created_at())
                .then_with(|| right.id().as_uuid().cmp(left.id().as_uuid()))
        });
        let total = items.len() as i64;
        let offset = (page.saturating_sub(1) as usize).saturating_mul(per_page as usize);
        let items = items
            .into_iter()
            .skip(offset)
            .take(per_page as usize)
            .collect();
        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }

    async fn list_unfinished(&self) -> DomainResult<Vec<BulkJob>> {
        let state = self.state.lock().expect("fake bulk job lock");
        if state.fail_unfinished {
            return Err(database_error());
        }
        let mut items: Vec<BulkJob> = state
            .jobs
            .iter()
            .filter(|job| job.status().is_unfinished())
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            left.created_at()
                .cmp(&right.created_at())
                .then_with(|| left.id().as_uuid().cmp(right.id().as_uuid()))
        });
        Ok(items)
    }

    async fn reset_interrupted(&self) -> DomainResult<Vec<JobId>> {
        let mut state = self.state.lock().expect("fake bulk job lock");
        if state.fail_reset {
            return Err(database_error());
        }
        let mut reset_ids = Vec::new();
        for slot in &mut state.jobs {
            if slot.status() == BulkJobStatus::Processing {
                let id = *slot.id();
                *slot = restore_with_status(slot, BulkJobStatus::Pending, None);
                reset_ids.push(id);
            }
        }
        Ok(reset_ids)
    }
}

fn restore_with_status(
    job: &BulkJob,
    status: BulkJobStatus,
    started_at: Option<DateTime<Utc>>,
) -> BulkJob {
    BulkJob::restore(
        *job.id(),
        job.uploaded_by(),
        job.file_name().clone(),
        job.format(),
        job.file_sha256().clone(),
        job.file_size_bytes(),
        job.content().map(<[u8]>::to_vec),
        status,
        job.total_rows(),
        job.processed_rows(),
        job.success_rows(),
        job.error_rows(),
        job.failure_reason().map(str::to_string),
        job.created_at(),
        started_at,
        job.finished_at(),
    )
}

pub fn job_repository(repository: Arc<FakeBulkJobRepository>) -> Arc<dyn BulkJobRepository> {
    repository
}

/// Repositório fake em memória de pedidos persistidos.
#[derive(Clone, Default)]
pub struct FakeBulkOrderRepository {
    orders: Arc<Mutex<Vec<BulkOrder>>>,
    batch_sizes: Arc<Mutex<Vec<usize>>>,
    delete_calls: Arc<AtomicUsize>,
    fail_insert: Arc<AtomicBool>,
    fail_delete: Arc<AtomicBool>,
}

impl FakeBulkOrderRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_orders(orders: Vec<BulkOrder>) -> Self {
        Self {
            orders: Arc::new(Mutex::new(orders)),
            ..Self::default()
        }
    }

    pub fn orders(&self) -> Vec<BulkOrder> {
        self.orders.lock().expect("fake order lock").clone()
    }

    pub fn count(&self) -> usize {
        self.orders.lock().expect("fake order lock").len()
    }

    pub fn batch_sizes(&self) -> Vec<usize> {
        self.batch_sizes.lock().expect("fake batch lock").clone()
    }

    pub fn delete_calls(&self) -> usize {
        self.delete_calls.load(Ordering::SeqCst)
    }

    pub fn fail_insert(&self) {
        self.fail_insert.store(true, Ordering::SeqCst);
    }

    pub fn fail_delete(&self) {
        self.fail_delete.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl BulkOrderRepository for FakeBulkOrderRepository {
    async fn insert_batch(&self, orders: &[BulkOrder]) -> DomainResult<()> {
        if self.fail_insert.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        self.batch_sizes
            .lock()
            .expect("fake batch lock")
            .push(orders.len());
        self.orders
            .lock()
            .expect("fake order lock")
            .extend_from_slice(orders);
        Ok(())
    }

    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()> {
        if self.fail_delete.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        self.delete_calls.fetch_add(1, Ordering::SeqCst);
        self.orders
            .lock()
            .expect("fake order lock")
            .retain(|order| order.job_id() != job_id);
        Ok(())
    }
}

pub fn order_repository(repository: Arc<FakeBulkOrderRepository>) -> Arc<dyn BulkOrderRepository> {
    repository
}

/// Repositório fake em memória dos erros de linha.
#[derive(Clone, Default)]
pub struct FakeBulkRowErrorRepository {
    errors: Arc<Mutex<Vec<BulkRowError>>>,
    batch_sizes: Arc<Mutex<Vec<usize>>>,
    delete_calls: Arc<AtomicUsize>,
    fail_insert: Arc<AtomicBool>,
    fail_delete: Arc<AtomicBool>,
    fail_list: Arc<AtomicBool>,
}

impl FakeBulkRowErrorRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_errors(errors: Vec<BulkRowError>) -> Self {
        Self {
            errors: Arc::new(Mutex::new(errors)),
            ..Self::default()
        }
    }

    pub fn errors(&self) -> Vec<BulkRowError> {
        self.errors.lock().expect("fake row error lock").clone()
    }

    pub fn count(&self) -> usize {
        self.errors.lock().expect("fake row error lock").len()
    }

    pub fn batch_sizes(&self) -> Vec<usize> {
        self.batch_sizes.lock().expect("fake batch lock").clone()
    }

    pub fn delete_calls(&self) -> usize {
        self.delete_calls.load(Ordering::SeqCst)
    }

    pub fn fail_insert(&self) {
        self.fail_insert.store(true, Ordering::SeqCst);
    }

    pub fn fail_delete(&self) {
        self.fail_delete.store(true, Ordering::SeqCst);
    }

    pub fn fail_list(&self) {
        self.fail_list.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl BulkRowErrorRepository for FakeBulkRowErrorRepository {
    async fn insert_batch(&self, errors: &[BulkRowError]) -> DomainResult<()> {
        if self.fail_insert.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        self.batch_sizes
            .lock()
            .expect("fake batch lock")
            .push(errors.len());
        self.errors
            .lock()
            .expect("fake row error lock")
            .extend_from_slice(errors);
        Ok(())
    }

    async fn delete_by_job(&self, job_id: &JobId) -> DomainResult<()> {
        if self.fail_delete.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        self.delete_calls.fetch_add(1, Ordering::SeqCst);
        self.errors
            .lock()
            .expect("fake row error lock")
            .retain(|error| error.job_id() != job_id);
        Ok(())
    }

    async fn list_by_job(
        &self,
        job_id: &JobId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<BulkRowError>> {
        if self.fail_list.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        let mut items: Vec<BulkRowError> = self
            .errors
            .lock()
            .expect("fake row error lock")
            .iter()
            .filter(|error| error.job_id() == job_id)
            .cloned()
            .collect();
        items.sort_by_key(|error| error.row_number().as_i64());
        let total = items.len() as i64;
        let offset = (page.saturating_sub(1) as usize).saturating_mul(per_page as usize);
        let items = items
            .into_iter()
            .skip(offset)
            .take(per_page as usize)
            .collect();
        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }
}

pub fn row_error_repository(
    repository: Arc<FakeBulkRowErrorRepository>,
) -> Arc<dyn BulkRowErrorRepository> {
    repository
}

/// Parser fake com resultado configurável e registro das chamadas.
#[derive(Clone)]
pub struct FakeOrderFileParser {
    format: FileFormat,
    result: Arc<Mutex<DomainResult<ParsedOrderFile>>>,
    calls: Arc<AtomicUsize>,
    last_job_id: Arc<Mutex<Option<JobId>>>,
    last_content: Arc<Mutex<Vec<u8>>>,
    last_max_rows: Arc<Mutex<Option<usize>>>,
}

impl FakeOrderFileParser {
    pub fn new(format: FileFormat) -> Self {
        Self::with_result(
            format,
            Ok(ParsedOrderFile {
                total_rows: 0,
                success_rows: 0,
                orders: Vec::new(),
                errors: Vec::new(),
            }),
        )
    }

    pub fn with_parsed(format: FileFormat, parsed: ParsedOrderFile) -> Self {
        Self::with_result(format, Ok(parsed))
    }

    pub fn with_error(format: FileFormat, errors: DomainErrors) -> Self {
        Self::with_result(format, Err(errors))
    }

    pub fn with_result(format: FileFormat, result: DomainResult<ParsedOrderFile>) -> Self {
        Self {
            format,
            result: Arc::new(Mutex::new(result)),
            calls: Arc::new(AtomicUsize::new(0)),
            last_job_id: Arc::new(Mutex::new(None)),
            last_content: Arc::new(Mutex::new(Vec::new())),
            last_max_rows: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_result(&self, result: DomainResult<ParsedOrderFile>) {
        *self.result.lock().expect("fake parser result lock") = result;
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub fn last_job_id(&self) -> Option<JobId> {
        *self.last_job_id.lock().expect("fake parser job lock")
    }

    pub fn last_content(&self) -> Vec<u8> {
        self.last_content
            .lock()
            .expect("fake parser content lock")
            .clone()
    }

    pub fn last_max_rows(&self) -> Option<usize> {
        *self.last_max_rows.lock().expect("fake parser rows lock")
    }

    pub fn into_port(self: Arc<Self>) -> Arc<dyn OrderFileParser> {
        self
    }
}

impl OrderFileParser for FakeOrderFileParser {
    fn format(&self) -> FileFormat {
        self.format
    }

    fn parse(
        &self,
        job_id: &JobId,
        content: &[u8],
        max_rows: usize,
    ) -> DomainResult<ParsedOrderFile> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *self.last_job_id.lock().expect("fake parser job lock") = Some(*job_id);
        *self.last_content.lock().expect("fake parser content lock") = content.to_vec();
        *self.last_max_rows.lock().expect("fake parser rows lock") = Some(max_rows);
        self.result.lock().expect("fake parser result lock").clone()
    }
}

/// Processador fake para testes do runner (registra chamadas e falhas).
#[derive(Clone)]
pub struct FakeBulkJobProcessor {
    calls: Arc<Mutex<VecDeque<JobId>>>,
    all_calls: Arc<Mutex<Vec<JobId>>>,
    gate: Arc<tokio::sync::Semaphore>,
    fail: Arc<AtomicBool>,
}

impl Default for FakeBulkJobProcessor {
    fn default() -> Self {
        Self {
            calls: Arc::new(Mutex::new(VecDeque::new())),
            all_calls: Arc::new(Mutex::new(Vec::new())),
            gate: Arc::new(tokio::sync::Semaphore::new(100)),
            fail: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl FakeBulkJobProcessor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn called(&self) -> Vec<JobId> {
        self.all_calls.lock().expect("fake processor lock").clone()
    }

    pub fn call_count(&self) -> usize {
        self.all_calls.lock().expect("fake processor lock").len()
    }

    pub fn fail(&self) {
        self.fail.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl super::process_bulk_job::BulkJobProcessor for FakeBulkJobProcessor {
    async fn process(&self, job_id: JobId) -> DomainResult<()> {
        self.all_calls
            .lock()
            .expect("fake processor lock")
            .push(job_id);
        let _permit = self
            .gate
            .acquire()
            .await
            .map_err(|_| DomainErrors::single("processor gate closed"))?;
        if self.fail.load(Ordering::SeqCst) {
            return Err(database_error());
        }
        let _ = self.calls.lock().expect("fake processor lock").pop_front();
        Ok(())
    }
}

pub fn sample_job(index: u32, format: &str) -> BulkJob {
    let file_format = FileFormat::parse(format).expect("valid sample format");
    let created_at =
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap() + Duration::seconds(i64::from(index));
    let content = format!("sample-{index}").into_bytes();
    let hash = format!("{index:064x}");
    BulkJob::new(
        JobId::new_v4(),
        Uuid::from_u128(u128::from(index) + 1),
        FileName::try_new(&format!("pedidos-{index}.{format}")).unwrap(),
        file_format,
        FileHash::try_new(&hash).unwrap(),
        content.len() as i64,
        content,
        created_at,
    )
    .unwrap()
}

pub fn sample_row_error(
    job_id: JobId,
    row: i64,
    field: Option<&str>,
    message: &str,
) -> BulkRowError {
    BulkRowError::new(job_id, RowNumber::try_new(row).unwrap(), field, message)
}

pub fn sample_order(job_id: JobId, number: &str, branch: &str) -> BulkOrder {
    BulkOrder::new(
        job_id,
        OrderNumber::try_new(number).unwrap(),
        Branch::try_new(branch).unwrap(),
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
    .unwrap()
}

pub fn parsed_file(
    total_rows: i64,
    success_rows: i64,
    orders: Vec<BulkOrder>,
    errors: Vec<BulkRowError>,
) -> ParsedOrderFile {
    ParsedOrderFile {
        total_rows,
        success_rows,
        orders,
        errors,
    }
}

/// Verifica se o fake devolve o marcador de erro de banco.
pub fn is_fake_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
}

// Mantém o helper de erro interno referenciado por compiladores com `-D warnings`.
const _: fn() -> DomainErrors = database_error;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_job_repository_supports_crud_filter_and_failures() {
        let repo = FakeBulkJobRepository::new();
        let first = sample_job(1, "csv");
        let mut second = sample_job(2, "xml");
        second.start(Utc::now()).unwrap();
        let first_id = *first.id();
        let second_id = *second.id();

        assert!(repo.insert_if_absent(&first).await.unwrap());
        assert!(!repo.insert_if_absent(&first).await.unwrap());
        assert_eq!(repo.count(), 1);
        assert_eq!(repo.get(&first_id).unwrap().id(), &first_id);
        assert_eq!(
            repo.find_by_uploader_and_hash(first.uploaded_by(), first.file_sha256())
                .await
                .unwrap()
                .unwrap()
                .id(),
            &first_id
        );

        repo.insert(second.clone());
        let mut updated = first.clone();
        updated.start(Utc::now()).unwrap();
        repo.update(&updated).await.unwrap();
        assert_eq!(
            repo.get(&first_id).unwrap().status(),
            BulkJobStatus::Processing
        );

        let list = repo.list(None, 1, 1).await.unwrap();
        assert_eq!(list.total, 2);
        assert_eq!(list.items.len(), 1);
        assert_eq!(
            repo.list(Some(BulkJobStatus::Pending), 1, 20)
                .await
                .unwrap()
                .items
                .len(),
            0
        );
        assert_eq!(
            repo.list(Some(BulkJobStatus::Processing), 1, 20)
                .await
                .unwrap()
                .items
                .len(),
            2
        );
        let unfinished = repo.list_unfinished().await.unwrap();
        assert_eq!(unfinished.len(), 2);
        assert_eq!(unfinished[0].id(), &first_id);

        let reset = repo.reset_interrupted().await.unwrap();
        assert_eq!(reset, vec![first_id, second_id]);
        assert_eq!(
            repo.get(&first_id).unwrap().status(),
            BulkJobStatus::Pending
        );
        assert_eq!(
            repo.get(&second_id).unwrap().status(),
            BulkJobStatus::Pending
        );
        assert_eq!(repo.get(&second_id).unwrap().started_at(), None);

        repo.decline_next_insert();
        assert!(!repo.insert_if_absent(&sample_job(3, "csv")).await.unwrap());
        repo.fail_next_insert();
        assert!(repo.insert_if_absent(&sample_job(4, "csv")).await.is_err());
        repo.fail_find();
        assert!(repo.find_by_id(&first_id).await.is_err());
        repo.fail_update();
        assert!(repo.update(&updated).await.is_err());
        repo.fail_list();
        assert!(repo.list(None, 1, 20).await.is_err());
        repo.fail_unfinished();
        assert!(repo.list_unfinished().await.is_err());
        repo.fail_reset();
        assert!(repo.reset_interrupted().await.is_err());
    }

    #[tokio::test]
    async fn fake_job_repository_fail_insert_and_allow_find_and_last() {
        let repo = FakeBulkJobRepository::new();
        repo.fail_next_insert();
        assert!(is_fake_database_error(
            &repo
                .insert_if_absent(&sample_job(1, "csv"))
                .await
                .unwrap_err()
        ));
        repo.fail_find();
        let job = sample_job(2, "csv");
        assert!(repo.insert_if_absent(&job).await.is_ok());
        assert!(repo
            .find_by_uploader_and_hash(job.uploaded_by(), job.file_sha256())
            .await
            .is_err());
        repo.allow_find();
        assert!(repo
            .find_by_uploader_and_hash(job.uploaded_by(), job.file_sha256())
            .await
            .unwrap()
            .is_some());
        assert!(repo.last().is_some());
        let missing = sample_job(99, "csv");
        assert!(repo.update(&missing).await.is_err());
    }

    #[tokio::test]
    async fn fake_order_and_error_repositories_track_batches_and_deletes() {
        let job_id = JobId::new_v4();
        let order = sample_order(job_id, "C1", "01");
        let orders = FakeBulkOrderRepository::with_orders(vec![order.clone()]);
        assert_eq!(orders.orders().len(), 1);
        order_repository(Arc::new(orders.clone()))
            .insert_batch(std::slice::from_ref(&order))
            .await
            .unwrap();
        assert_eq!(orders.count(), 2);
        order_repository(Arc::new(orders.clone()))
            .delete_by_job(&job_id)
            .await
            .unwrap();
        assert_eq!(orders.count(), 0);
        assert_eq!(orders.delete_calls(), 1);
        assert_eq!(orders.batch_sizes(), vec![1]);
        orders.fail_insert();
        assert!(order_repository(Arc::new(orders.clone()))
            .insert_batch(&[order])
            .await
            .is_err());
        orders.fail_delete();
        assert!(order_repository(Arc::new(orders))
            .delete_by_job(&job_id)
            .await
            .is_err());

        let error = sample_row_error(job_id, 2, None, "bad");
        let row_errors = FakeBulkRowErrorRepository::with_errors(vec![error.clone()]);
        row_error_repository(Arc::new(row_errors.clone()))
            .insert_batch(std::slice::from_ref(&error))
            .await
            .unwrap();
        assert_eq!(row_errors.count(), 2);
        let page = row_error_repository(Arc::new(row_errors.clone()))
            .list_by_job(&job_id, 1, 1)
            .await
            .unwrap();
        assert_eq!(page.total, 2);
        assert_eq!(page.items.len(), 1);
        row_error_repository(Arc::new(row_errors.clone()))
            .delete_by_job(&job_id)
            .await
            .unwrap();
        assert_eq!(row_errors.count(), 0);
        assert_eq!(row_errors.delete_calls(), 1);
        assert_eq!(row_errors.batch_sizes(), vec![1]);
        row_errors.fail_insert();
        assert!(row_error_repository(Arc::new(row_errors.clone()))
            .insert_batch(std::slice::from_ref(&error))
            .await
            .is_err());
        row_errors.fail_list();
        assert!(row_error_repository(Arc::new(row_errors.clone()))
            .list_by_job(&job_id, 1, 20)
            .await
            .is_err());
        row_errors.fail_delete();
        assert!(row_error_repository(Arc::new(row_errors.clone()))
            .delete_by_job(&job_id)
            .await
            .is_err());
        assert_eq!(row_errors.errors().len(), 0);
    }

    #[tokio::test]
    async fn fake_parser_records_inputs_and_returns_configured_result() {
        let job_id = JobId::new_v4();
        let parsed = parsed_file(1, 1, vec![sample_order(job_id, "C1", "01")], vec![]);
        let parser = Arc::new(FakeOrderFileParser::with_parsed(
            FileFormat::Csv,
            parsed.clone(),
        ));
        assert_eq!(parser.format(), FileFormat::Csv);
        let result = parser
            .clone()
            .into_port()
            .parse(&job_id, b"abc", 10)
            .unwrap();
        assert_eq!(result, parsed);
        assert_eq!(parser.calls(), 1);
        assert_eq!(parser.last_job_id(), Some(job_id));
        assert_eq!(parser.last_content(), b"abc");
        assert_eq!(parser.last_max_rows(), Some(10));

        let empty = FakeOrderFileParser::new(FileFormat::Xml);
        assert_eq!(empty.format(), FileFormat::Xml);
        assert_eq!(empty.parse(&job_id, b"", 1).unwrap().total_rows, 0);

        let failing =
            FakeOrderFileParser::with_error(FileFormat::Csv, DomainErrors::single("structural"));
        assert_eq!(
            failing.parse(&job_id, b"", 1).unwrap_err().as_slice()[0].message(),
            "structural"
        );
        parser.set_result(Err(DomainErrors::single("changed")));
        assert_eq!(
            parser.parse(&job_id, b"", 1).unwrap_err().as_slice()[0].message(),
            "changed"
        );
    }

    #[tokio::test]
    async fn sample_helpers_and_processor_fake() {
        use super::super::process_bulk_job::BulkJobProcessor;

        let job = sample_job(0, "csv");
        assert_eq!(job.file_name().as_str(), "pedidos-0.csv");
        assert_eq!(job.file_sha256().as_str(), &"0".repeat(64));
        let parsed = parsed_file(2, 1, vec![], vec![]);
        assert_eq!(parsed.error_rows(), 1);

        let processor = FakeBulkJobProcessor::new();
        assert_eq!(processor.call_count(), 0);
        processor.process(*job.id()).await.unwrap();
        assert_eq!(processor.called(), vec![*job.id()]);
        assert_eq!(processor.call_count(), 1);
        processor.fail();
        assert!(processor.process(*job.id()).await.is_err());
    }
}
