use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use shared_kernel::{DomainErrors, DomainResult, Entity};
use uuid::Uuid;

use super::value_objects::{
    Branch, BulkJobStatus, CustomerCode, Description, FileFormat, FileHash, FileName, IssueDate,
    JobId, Money, OrderNumber, OrderStatus, ProductCode, Quantity, RowNumber, StoreCode,
};

/// Aggregate root do processamento em lote.
#[derive(Debug, Clone)]
pub struct BulkJob {
    id: JobId,
    uploaded_by: Uuid,
    file_name: FileName,
    format: FileFormat,
    file_sha256: FileHash,
    file_size_bytes: i64,
    content: Option<Vec<u8>>,
    status: BulkJobStatus,
    total_rows: i64,
    processed_rows: i64,
    success_rows: i64,
    error_rows: i64,
    failure_reason: Option<String>,
    created_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

impl BulkJob {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: JobId,
        uploaded_by: Uuid,
        file_name: FileName,
        format: FileFormat,
        file_sha256: FileHash,
        file_size_bytes: i64,
        content: Vec<u8>,
        created_at: DateTime<Utc>,
    ) -> DomainResult<Self> {
        if file_size_bytes < 0 {
            return Err(DomainErrors::single("file size must not be negative"));
        }
        let size = usize::try_from(file_size_bytes)
            .map_err(|_| DomainErrors::single("file size exceeds addressable memory"))?;
        if size != content.len() {
            return Err(DomainErrors::single("file size must match content length"));
        }
        Ok(Self {
            id,
            uploaded_by,
            file_name,
            format,
            file_sha256,
            file_size_bytes,
            content: Some(content),
            status: BulkJobStatus::Pending,
            total_rows: 0,
            processed_rows: 0,
            success_rows: 0,
            error_rows: 0,
            failure_reason: None,
            created_at,
            started_at: None,
            finished_at: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: JobId,
        uploaded_by: Uuid,
        file_name: FileName,
        format: FileFormat,
        file_sha256: FileHash,
        file_size_bytes: i64,
        content: Option<Vec<u8>>,
        status: BulkJobStatus,
        total_rows: i64,
        processed_rows: i64,
        success_rows: i64,
        error_rows: i64,
        failure_reason: Option<String>,
        created_at: DateTime<Utc>,
        started_at: Option<DateTime<Utc>>,
        finished_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            uploaded_by,
            file_name,
            format,
            file_sha256,
            file_size_bytes,
            content,
            status,
            total_rows,
            processed_rows,
            success_rows,
            error_rows,
            failure_reason,
            created_at,
            started_at,
            finished_at,
        }
    }

    pub fn id(&self) -> &JobId {
        &self.id
    }

    pub fn uploaded_by(&self) -> Uuid {
        self.uploaded_by
    }

    pub fn file_name(&self) -> &FileName {
        &self.file_name
    }

    pub fn format(&self) -> FileFormat {
        self.format
    }

    pub fn file_sha256(&self) -> &FileHash {
        &self.file_sha256
    }

    pub fn file_size_bytes(&self) -> i64 {
        self.file_size_bytes
    }

    pub fn content(&self) -> Option<&[u8]> {
        self.content.as_deref()
    }

    pub fn status(&self) -> BulkJobStatus {
        self.status
    }

    pub fn total_rows(&self) -> i64 {
        self.total_rows
    }

    pub fn processed_rows(&self) -> i64 {
        self.processed_rows
    }

    pub fn success_rows(&self) -> i64 {
        self.success_rows
    }

    pub fn error_rows(&self) -> i64 {
        self.error_rows
    }

    pub fn failure_reason(&self) -> Option<&str> {
        self.failure_reason.as_deref()
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn started_at(&self) -> Option<DateTime<Utc>> {
        self.started_at
    }

    pub fn finished_at(&self) -> Option<DateTime<Utc>> {
        self.finished_at
    }

    /// Inicia o processamento a partir de `Pending`, zerando contadores.
    pub fn start(&mut self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != BulkJobStatus::Pending {
            return Err(DomainErrors::single("bulk job can only start from Pending"));
        }
        self.status = BulkJobStatus::Processing;
        self.total_rows = 0;
        self.processed_rows = 0;
        self.success_rows = 0;
        self.error_rows = 0;
        self.failure_reason = None;
        self.started_at = Some(now);
        self.finished_at = None;
        Ok(())
    }

    /// Registra o avanço do processamento, validando a coerência dos contadores.
    pub fn record_progress(
        &mut self,
        total_rows: i64,
        processed_rows: i64,
        success_rows: i64,
        error_rows: i64,
    ) -> DomainResult<()> {
        if self.status != BulkJobStatus::Processing {
            return Err(DomainErrors::single("bulk job is not processing"));
        }
        if total_rows < 0 || processed_rows < 0 || success_rows < 0 || error_rows < 0 {
            return Err(DomainErrors::single("counters must not be negative"));
        }
        if processed_rows != success_rows.saturating_add(error_rows) {
            return Err(DomainErrors::single(
                "processed rows must equal success plus error rows",
            ));
        }
        if processed_rows > total_rows {
            return Err(DomainErrors::single(
                "processed rows cannot exceed total rows",
            ));
        }
        self.total_rows = total_rows;
        self.processed_rows = processed_rows;
        self.success_rows = success_rows;
        self.error_rows = error_rows;
        Ok(())
    }

    /// Finaliza o job com `Completed` ou `CompletedWithErrors`.
    pub fn finish(&mut self, status: BulkJobStatus, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status != BulkJobStatus::Processing {
            return Err(DomainErrors::single("bulk job is not processing"));
        }
        if !matches!(
            status,
            BulkJobStatus::Completed | BulkJobStatus::CompletedWithErrors
        ) {
            return Err(DomainErrors::single(
                "bulk job can only finish as Completed or CompletedWithErrors",
            ));
        }
        if self.processed_rows != self.success_rows.saturating_add(self.error_rows) {
            return Err(DomainErrors::single(
                "processed rows must equal success plus error rows",
            ));
        }
        if self.processed_rows != self.total_rows {
            return Err(DomainErrors::single(
                "processed rows must equal total rows when finishing",
            ));
        }
        match status {
            BulkJobStatus::Completed if self.error_rows != 0 => {
                return Err(DomainErrors::single(
                    "Completed bulk job cannot have error rows",
                ));
            }
            BulkJobStatus::CompletedWithErrors if self.error_rows == 0 => {
                return Err(DomainErrors::single(
                    "CompletedWithErrors bulk job requires at least one error row",
                ));
            }
            _ => {}
        }
        self.status = status;
        self.finished_at = Some(now);
        self.failure_reason = None;
        self.content = None;
        Ok(())
    }

    /// Marca o job como `Failed`, preservando o motivo e limpando o conteúdo.
    pub fn fail(&mut self, reason: impl AsRef<str>, now: DateTime<Utc>) -> DomainResult<()> {
        if self.status.is_terminal() {
            return Err(DomainErrors::single(
                "bulk job is already in a terminal state",
            ));
        }
        let reason = reason.as_ref().trim();
        if reason.is_empty() {
            return Err(DomainErrors::single("failure reason must not be blank"));
        }
        self.status = BulkJobStatus::Failed;
        self.failure_reason = Some(reason.to_string());
        self.finished_at = Some(now);
        self.content = None;
        Ok(())
    }
}

impl Entity for BulkJob {
    fn id(&self) -> &Uuid {
        self.id.as_uuid()
    }
}

/// Item de um pedido no arquivo importado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkOrderItem {
    id: Uuid,
    product_code: ProductCode,
    description: Description,
    quantity: Quantity,
    unit_price: Money,
}

impl BulkOrderItem {
    pub fn new(
        product_code: ProductCode,
        description: Description,
        quantity: Quantity,
        unit_price: Money,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            product_code,
            description,
            quantity,
            unit_price,
        }
    }

    pub fn restore(
        id: Uuid,
        product_code: ProductCode,
        description: Description,
        quantity: Quantity,
        unit_price: Money,
    ) -> Self {
        Self {
            id,
            product_code,
            description,
            quantity,
            unit_price,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn product_code(&self) -> &ProductCode {
        &self.product_code
    }

    pub fn description(&self) -> &Description {
        &self.description
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn unit_price(&self) -> &Money {
        &self.unit_price
    }
}

/// Pedido válido pronto para persistência, com valor total calculado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkOrder {
    id: Uuid,
    job_id: JobId,
    order_number: OrderNumber,
    branch: Branch,
    customer_code: CustomerCode,
    store_code: StoreCode,
    issue_date: IssueDate,
    order_status: OrderStatus,
    total_value: Money,
    items: Vec<BulkOrderItem>,
}

impl BulkOrder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        job_id: JobId,
        order_number: OrderNumber,
        branch: Branch,
        customer_code: CustomerCode,
        store_code: StoreCode,
        issue_date: IssueDate,
        order_status: OrderStatus,
        items: Vec<BulkOrderItem>,
    ) -> DomainResult<Self> {
        if items.is_empty() {
            return Err(DomainErrors::single("order must have at least one item"));
        }
        let total_value = compute_total_value(&items)?;
        Ok(Self {
            id: Uuid::new_v4(),
            job_id,
            order_number,
            branch,
            customer_code,
            store_code,
            issue_date,
            order_status,
            total_value,
            items,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        job_id: JobId,
        order_number: OrderNumber,
        branch: Branch,
        customer_code: CustomerCode,
        store_code: StoreCode,
        issue_date: IssueDate,
        order_status: OrderStatus,
        total_value: Money,
        items: Vec<BulkOrderItem>,
    ) -> Self {
        Self {
            id,
            job_id,
            order_number,
            branch,
            customer_code,
            store_code,
            issue_date,
            order_status,
            total_value,
            items,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn job_id(&self) -> &JobId {
        &self.job_id
    }

    pub fn order_number(&self) -> &OrderNumber {
        &self.order_number
    }

    pub fn branch(&self) -> &Branch {
        &self.branch
    }

    pub fn customer_code(&self) -> &CustomerCode {
        &self.customer_code
    }

    pub fn store_code(&self) -> &StoreCode {
        &self.store_code
    }

    pub fn issue_date(&self) -> IssueDate {
        self.issue_date
    }

    pub fn order_status(&self) -> &OrderStatus {
        &self.order_status
    }

    pub fn total_value(&self) -> &Money {
        &self.total_value
    }

    pub fn items(&self) -> &[BulkOrderItem] {
        &self.items
    }
}

fn compute_total_value(items: &[BulkOrderItem]) -> DomainResult<Money> {
    let mut total = Decimal::ZERO;
    for item in items {
        let line_total = item
            .quantity()
            .as_decimal()
            .checked_mul(item.unit_price().as_decimal())
            .ok_or_else(|| DomainErrors::single("order total overflow"))?;
        total = total
            .checked_add(line_total)
            .ok_or_else(|| DomainErrors::single("order total overflow"))?;
    }
    Money::try_new(total.round_dp(2))
}

/// Erro de validação de uma linha do arquivo, associado ao job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkRowError {
    job_id: JobId,
    row_number: RowNumber,
    field: Option<String>,
    message: String,
}

impl BulkRowError {
    pub fn new(
        job_id: JobId,
        row_number: RowNumber,
        field: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        let field = field
            .map(str::trim)
            .filter(|field| !field.is_empty())
            .map(str::to_string);
        Self {
            job_id,
            row_number,
            field,
            message: message.into(),
        }
    }

    pub fn restore(
        job_id: JobId,
        row_number: RowNumber,
        field: Option<String>,
        message: String,
    ) -> Self {
        Self {
            job_id,
            row_number,
            field: field.filter(|field| !field.trim().is_empty()),
            message,
        }
    }

    pub fn job_id(&self) -> &JobId {
        &self.job_id
    }

    pub fn row_number(&self) -> RowNumber {
        self.row_number
    }

    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::modules::bulk::domain::value_objects::{
        Branch, BulkJobStatus, CustomerCode, Description, FileFormat, FileHash, FileName,
        IssueDate, JobId, Money, OrderNumber, OrderStatus, ProductCode, Quantity, RowNumber,
        StoreCode,
    };

    fn ts(second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, second).unwrap()
    }

    fn job() -> BulkJob {
        BulkJob::new(
            JobId::new_v4(),
            Uuid::new_v4(),
            FileName::try_new("pedidos.csv").unwrap(),
            FileFormat::Csv,
            FileHash::try_new(&"a".repeat(64)).unwrap(),
            4,
            b"data".to_vec(),
            ts(0),
        )
        .unwrap()
    }

    fn item(quantity: &str, price: &str) -> BulkOrderItem {
        BulkOrderItem::new(
            ProductCode::try_new("PA1001").unwrap(),
            Description::try_new("Plano mensal").unwrap(),
            Quantity::parse(quantity).unwrap(),
            Money::parse(price).unwrap(),
        )
    }

    fn order(items: Vec<BulkOrderItem>) -> DomainResult<BulkOrder> {
        BulkOrder::new(
            JobId::new_v4(),
            OrderNumber::try_new("C0001").unwrap(),
            Branch::try_new("01").unwrap(),
            CustomerCode::try_new("000001").unwrap(),
            StoreCode::try_new("01").unwrap(),
            IssueDate::parse("2026-12-01").unwrap(),
            OrderStatus::try_new("Aprovado").unwrap(),
            items,
        )
    }

    #[test]
    fn new_bulk_job_validates_size_and_starts_pending() {
        let job = job();
        assert_eq!(job.status(), BulkJobStatus::Pending);
        assert_eq!(job.file_size_bytes(), 4);
        assert_eq!(job.content(), Some(b"data".as_slice()));
        assert!(job.started_at().is_none());
        assert!(job.finished_at().is_none());

        let negative = BulkJob::new(
            JobId::new_v4(),
            Uuid::new_v4(),
            FileName::try_new("a.csv").unwrap(),
            FileFormat::Csv,
            FileHash::try_new(&"a".repeat(64)).unwrap(),
            -1,
            b"a".to_vec(),
            ts(0),
        );
        assert!(negative.is_err());

        let mismatch = BulkJob::new(
            JobId::new_v4(),
            Uuid::new_v4(),
            FileName::try_new("a.csv").unwrap(),
            FileFormat::Csv,
            FileHash::try_new(&"a".repeat(64)).unwrap(),
            5,
            b"a".to_vec(),
            ts(0),
        );
        assert!(mismatch.is_err());
    }

    #[test]
    fn restore_preserves_all_fields() {
        let id = JobId::new_v4();
        let uploader = Uuid::new_v4();
        let job = BulkJob::restore(
            id,
            uploader,
            FileName::try_new("a.xml").unwrap(),
            FileFormat::Xml,
            FileHash::try_new(&"b".repeat(64)).unwrap(),
            2,
            Some(b"<>".to_vec()),
            BulkJobStatus::Completed,
            1,
            1,
            1,
            0,
            None,
            ts(0),
            Some(ts(1)),
            Some(ts(2)),
        );
        assert_eq!(*job.id(), id);
        assert_eq!(job.uploaded_by(), uploader);
        assert_eq!(job.file_name().as_str(), "a.xml");
        assert_eq!(job.format(), FileFormat::Xml);
        assert_eq!(job.file_sha256().as_str(), &"b".repeat(64));
        assert_eq!(job.status(), BulkJobStatus::Completed);
        assert_eq!(job.total_rows(), 1);
        assert_eq!(job.processed_rows(), 1);
        assert_eq!(job.success_rows(), 1);
        assert_eq!(job.error_rows(), 0);
        assert_eq!(job.failure_reason(), None);
        assert_eq!(job.created_at(), ts(0));
        assert_eq!(job.started_at(), Some(ts(1)));
        assert_eq!(job.finished_at(), Some(ts(2)));
        assert_eq!(Entity::id(&job), id.as_uuid());
    }

    #[test]
    fn start_requires_pending_and_resets_progress() {
        let mut job = job();
        job.start(ts(1)).unwrap();
        assert_eq!(job.status(), BulkJobStatus::Processing);
        assert_eq!(job.started_at(), Some(ts(1)));
        assert!(job.start(ts(2)).is_err());
    }

    #[test]
    fn record_progress_validates_status_and_counter_coherence() {
        let mut job = job();
        assert!(job.record_progress(1, 1, 1, 0).is_err());
        job.start(ts(1)).unwrap();
        job.record_progress(5, 3, 2, 1).unwrap();
        assert_eq!(job.total_rows(), 5);
        assert_eq!(job.processed_rows(), 3);
        assert_eq!(job.success_rows(), 2);
        assert_eq!(job.error_rows(), 1);

        assert!(job.record_progress(-1, 0, 0, 0).is_err());
        assert!(job.record_progress(5, 3, 1, 1).is_err());
        assert!(job.record_progress(2, 3, 3, 0).is_err());
    }

    #[test]
    fn finish_completed_requires_no_errors_and_complete_progress() {
        let mut job = job();
        job.start(ts(1)).unwrap();
        job.record_progress(1, 1, 1, 0).unwrap();
        assert!(job.finish(BulkJobStatus::Processing, ts(2)).is_err());
        job.finish(BulkJobStatus::Completed, ts(2)).unwrap();
        assert_eq!(job.status(), BulkJobStatus::Completed);
        assert_eq!(job.finished_at(), Some(ts(2)));
        assert_eq!(job.content(), None);

        assert!(job.finish(BulkJobStatus::Completed, ts(3)).is_err());
    }

    #[test]
    fn finish_completed_with_errors_requires_error_rows() {
        let mut with_errors = job();
        with_errors.start(ts(1)).unwrap();
        with_errors.record_progress(2, 2, 1, 1).unwrap();
        with_errors
            .finish(BulkJobStatus::CompletedWithErrors, ts(2))
            .unwrap();
        assert_eq!(with_errors.status(), BulkJobStatus::CompletedWithErrors);

        let mut no_errors = job();
        no_errors.start(ts(1)).unwrap();
        no_errors.record_progress(1, 1, 1, 0).unwrap();
        assert!(no_errors
            .finish(BulkJobStatus::CompletedWithErrors, ts(2))
            .is_err());

        let mut with_errors_done = job();
        with_errors_done.start(ts(1)).unwrap();
        with_errors_done.record_progress(1, 1, 0, 1).unwrap();
        assert!(with_errors_done
            .finish(BulkJobStatus::Completed, ts(2))
            .is_err());
    }

    #[test]
    fn finish_rejects_inconsistent_counters() {
        let mut job = job();
        job.start(ts(1)).unwrap();
        job.record_progress(2, 1, 1, 0).unwrap();
        assert!(job.finish(BulkJobStatus::Completed, ts(2)).is_err());
    }

    #[test]
    fn fail_sets_reason_and_content_null_and_rejects_invalid_states() {
        let mut job = job();
        assert!(job.fail("  ", ts(1)).is_err());
        job.fail("  CSV sem cabecalho  ", ts(1)).unwrap();
        assert_eq!(job.status(), BulkJobStatus::Failed);
        assert_eq!(job.failure_reason(), Some("CSV sem cabecalho"));
        assert_eq!(job.finished_at(), Some(ts(1)));
        assert_eq!(job.content(), None);
        assert!(job.fail("again", ts(2)).is_err());
    }

    #[test]
    fn bulk_order_computes_total_value_from_items() {
        let order = order(vec![item("2", "10.50"), item("1.5", "4")]).unwrap();
        assert_eq!(order.total_value().as_decimal(), Decimal::new(2700, 2));
        assert_eq!(order.items().len(), 2);
        assert_eq!(order.items()[0].product_code().as_str(), "PA1001");
        assert_eq!(order.items()[0].description().as_str(), "Plano mensal");
        assert_eq!(order.items()[0].quantity().as_decimal(), Decimal::new(2, 0));
        assert_eq!(
            order.items()[0].unit_price().as_decimal(),
            Decimal::new(1050, 2)
        );
        assert_eq!(order.branch().as_str(), "01");
        assert_eq!(order.customer_code().as_str(), "000001");
        assert_eq!(order.store_code().as_str(), "01");
        assert_eq!(order.issue_date(), IssueDate::parse("2026-12-01").unwrap());
        assert_eq!(order.order_status().as_str(), "Aprovado");
        assert!(order.id() != Uuid::nil());
        assert!(order.job_id().as_uuid() != &Uuid::nil());
    }

    #[test]
    fn bulk_order_requires_at_least_one_item_and_detects_overflow() {
        let err = order(vec![]).unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "order must have at least one item"
        );

        let huge_quantity = Quantity::parse("79228162514264337593543950335").unwrap();
        let huge_price = Money::parse("2").unwrap();
        let huge = BulkOrderItem::new(
            ProductCode::try_new("PA1001").unwrap(),
            Description::try_new("Plano mensal").unwrap(),
            huge_quantity,
            huge_price,
        );
        let err = order(vec![huge]).unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "order total overflow");
    }

    #[test]
    fn restore_order_and_item_preserve_fields() {
        let item = item("1", "2");
        let restored_item = BulkOrderItem::restore(
            item.id(),
            item.product_code().clone(),
            item.description().clone(),
            *item.quantity(),
            *item.unit_price(),
        );
        assert_eq!(restored_item, item);

        let order = order(vec![item.clone()]).unwrap();
        let restored = BulkOrder::restore(
            order.id(),
            *order.job_id(),
            order.order_number().clone(),
            order.branch().clone(),
            order.customer_code().clone(),
            order.store_code().clone(),
            order.issue_date(),
            order.order_status().clone(),
            *order.total_value(),
            vec![item],
        );
        assert_eq!(restored, order);
    }

    #[test]
    fn row_error_normalizes_field() {
        let job_id = JobId::new_v4();
        let row = RowNumber::try_new(2).unwrap();
        let with_field = BulkRowError::new(job_id, row, Some("  numero "), "blank");
        assert_eq!(*with_field.job_id(), job_id);
        assert_eq!(with_field.row_number(), row);
        assert_eq!(with_field.field(), Some("numero"));
        assert_eq!(with_field.message(), "blank");

        let no_field = BulkRowError::new(job_id, row, Some("  "), "bad");
        assert_eq!(no_field.field(), None);

        let restored = BulkRowError::restore(job_id, row, Some("  ".to_string()), "bad".into());
        assert_eq!(restored, no_field);

        let restored_with_field =
            BulkRowError::restore(job_id, row, Some("filial".to_string()), "blank".into());
        assert_eq!(restored_with_field.field(), Some("filial"));
    }
}
