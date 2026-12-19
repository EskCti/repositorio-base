use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use shared_kernel::{DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

/// Identidade do job de processamento em lote (`bulk_jobs.id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(Uuid);

impl JobId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid bulk job id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for JobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for JobId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for JobId {}

/// Nome do arquivo enviado no upload (trim + 1..=255 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileName(String);

impl FileName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "file name", 255).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for FileName {}

/// Formato suportado de arquivo de pedidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileFormat {
    Csv,
    Xml,
}

impl FileFormat {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "csv" => Ok(Self::Csv),
            "xml" => Ok(Self::Xml),
            _ => Err(DomainErrors::single("unsupported file format")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Xml => "xml",
        }
    }
}

impl ValueObject for FileFormat {}

/// SHA-256 do conteúdo do arquivo em minúsculas (64 dígitos hexadecimais).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileHash(String);

impl FileHash {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let normalized = raw.trim().to_ascii_lowercase();
        if normalized.len() != 64
            || !normalized
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        {
            return Err(DomainErrors::single(
                "file hash must be a 64-character hexadecimal SHA-256",
            ));
        }
        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for FileHash {}

/// Número de linha/pedido 1-based no relatório de erros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowNumber(i64);

impl RowNumber {
    pub fn try_new(value: i64) -> DomainResult<Self> {
        if value <= 0 {
            return Err(DomainErrors::single("row number must be positive"));
        }
        Ok(Self(value))
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("row number must not be blank"));
        }
        let value = trimmed
            .parse::<i64>()
            .map_err(|_| DomainErrors::single("invalid row number"))?;
        Self::try_new(value)
    }

    pub fn as_i64(&self) -> i64 {
        self.0
    }
}

impl ValueObject for RowNumber {}

/// Status do ciclo de vida do job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BulkJobStatus {
    Pending,
    Processing,
    Completed,
    CompletedWithErrors,
    Failed,
}

impl BulkJobStatus {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pending" => Ok(Self::Pending),
            "processing" => Ok(Self::Processing),
            "completed" => Ok(Self::Completed),
            "completedwitherrors" => Ok(Self::CompletedWithErrors),
            "failed" => Ok(Self::Failed),
            _ => Err(DomainErrors::single("invalid bulk job status")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Processing => "Processing",
            Self::Completed => "Completed",
            Self::CompletedWithErrors => "CompletedWithErrors",
            Self::Failed => "Failed",
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CompletedWithErrors | Self::Failed
        )
    }

    pub fn is_unfinished(&self) -> bool {
        matches!(self, Self::Pending | Self::Processing)
    }
}

impl ValueObject for BulkJobStatus {}

/// Número do pedido (trim + 1..=30 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderNumber(String);

impl OrderNumber {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "order number", 30).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for OrderNumber {}

/// Filial do pedido (trim + 1..=10 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch(String);

impl Branch {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "branch", 10).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Branch {}

/// Código do cliente (trim + 1..=20 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerCode(String);

impl CustomerCode {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "customer code", 20).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for CustomerCode {}

/// Loja do pedido (trim + 1..=10 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCode(String);

impl StoreCode {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "store code", 10).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for StoreCode {}

/// Data de emissão no formato ISO `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IssueDate(NaiveDate);

impl IssueDate {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("issue date must not be blank"));
        }
        if trimmed.len() != 10 {
            return Err(invalid_issue_date());
        }
        let date =
            NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|_| invalid_issue_date())?;
        if date.format("%Y-%m-%d").to_string() != trimmed {
            return Err(invalid_issue_date());
        }
        Ok(Self(date))
    }

    pub fn as_naive_date(&self) -> NaiveDate {
        self.0
    }
}

impl fmt::Display for IssueDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

impl ValueObject for IssueDate {}

fn invalid_issue_date() -> DomainErrors {
    DomainErrors::single("issue date must be a valid ISO date (YYYY-MM-DD)")
}

/// Status do pedido no ERP (trim + 1..=30 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderStatus(String);

impl OrderStatus {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "order status", 30).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for OrderStatus {}

/// Código do produto (trim + 1..=30 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductCode(String);

impl ProductCode {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "product code", 30).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ProductCode {}

/// Descrição do item (trim + 1..=200 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description(String);

impl Description {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        required_limited(raw, "description", 200).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Description {}

/// Quantidade do item: decimal estritamente maior que zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity(Decimal);

impl Quantity {
    pub fn try_new(value: Decimal) -> DomainResult<Self> {
        if value <= Decimal::ZERO {
            return Err(DomainErrors::single("quantity must be greater than zero"));
        }
        Ok(Self(value))
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("quantity must not be blank"));
        }
        let value =
            Decimal::from_str(trimmed).map_err(|_| DomainErrors::single("invalid quantity"))?;
        Self::try_new(value)
    }

    pub fn as_decimal(&self) -> Decimal {
        self.0
    }
}

impl ValueObject for Quantity {}

/// Valor monetário/unitário: decimal maior ou igual a zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money(Decimal);

impl Money {
    pub fn try_new(value: Decimal) -> DomainResult<Self> {
        if value < Decimal::ZERO {
            return Err(DomainErrors::single(
                "unit price must be greater than or equal to zero",
            ));
        }
        Ok(Self(value))
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("unit price must not be blank"));
        }
        let value =
            Decimal::from_str(trimmed).map_err(|_| DomainErrors::single("invalid unit price"))?;
        Self::try_new(value)
    }

    pub fn as_decimal(&self) -> Decimal {
        self.0
    }
}

impl ValueObject for Money {}

fn required_limited(raw: &str, label: &str, max_chars: usize) -> DomainResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DomainErrors::single(format!("{label} must not be blank")));
    }
    if trimmed.chars().count() > max_chars {
        return Err(DomainErrors::single(format!(
            "{label} must have at most {max_chars} characters"
        )));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_id_round_trip_and_parse_errors() {
        let id = JobId::new_v4();
        assert_eq!(id, JobId::new(*id.as_uuid()));
        assert_eq!(id.into_inner(), *id.as_uuid());
        assert_eq!(JobId::parse(&id.to_string()).unwrap(), id);
        assert_eq!(id.to_string(), id.as_uuid().to_string());
        assert!(JobId::parse("not-a-uuid").is_err());
    }

    #[test]
    fn file_name_trims_and_validates_limits() {
        assert_eq!(
            FileName::try_new("  pedidos.csv  ").unwrap().as_str(),
            "pedidos.csv"
        );
        let blank = FileName::try_new("   ").unwrap_err();
        assert_eq!(blank.as_slice()[0].message(), "file name must not be blank");
        let long = FileName::try_new(&"a".repeat(256)).unwrap_err();
        assert!(long.as_slice()[0].message().contains("at most 255"));
        assert!(FileName::try_new(&"a".repeat(255)).is_ok());
    }

    #[test]
    fn file_format_parse_and_as_str() {
        assert_eq!(FileFormat::parse("CSV").unwrap(), FileFormat::Csv);
        assert_eq!(FileFormat::parse(" xml ").unwrap(), FileFormat::Xml);
        assert_eq!(FileFormat::Csv.as_str(), "csv");
        assert_eq!(FileFormat::Xml.as_str(), "xml");
        assert!(FileFormat::parse("json").is_err());
    }

    #[test]
    fn file_hash_accepts_only_sha256_hex() {
        let raw = "A".repeat(64);
        assert_eq!(FileHash::try_new(&raw).unwrap().as_str(), "a".repeat(64));
        assert!(FileHash::try_new(&"g".repeat(64)).is_err());
        assert!(FileHash::try_new("abc").is_err());
    }

    #[test]
    fn row_number_requires_positive_integer() {
        assert_eq!(RowNumber::try_new(1).unwrap().as_i64(), 1);
        assert!(RowNumber::try_new(0).is_err());
        assert_eq!(RowNumber::parse(" 42 ").unwrap().as_i64(), 42);
        assert_eq!(
            RowNumber::parse("  ").unwrap_err().as_slice()[0].message(),
            "row number must not be blank"
        );
        assert!(RowNumber::parse("abc").is_err());
        assert!(RowNumber::parse("-1").is_err());
    }

    #[test]
    fn bulk_job_status_parse_flags_and_format() {
        for (raw, expected) in [
            ("pending", BulkJobStatus::Pending),
            ("PROCESSING", BulkJobStatus::Processing),
            ("completed", BulkJobStatus::Completed),
            ("completedwitherrors", BulkJobStatus::CompletedWithErrors),
            (" failed ", BulkJobStatus::Failed),
        ] {
            assert_eq!(BulkJobStatus::parse(raw).unwrap(), expected);
        }
        assert!(BulkJobStatus::parse("unknown").is_err());
        assert_eq!(BulkJobStatus::Pending.as_str(), "Pending");
        assert_eq!(BulkJobStatus::Processing.as_str(), "Processing");
        assert_eq!(BulkJobStatus::Completed.as_str(), "Completed");
        assert_eq!(
            BulkJobStatus::CompletedWithErrors.as_str(),
            "CompletedWithErrors"
        );
        assert_eq!(BulkJobStatus::Failed.as_str(), "Failed");
        assert!(BulkJobStatus::Pending.is_unfinished());
        assert!(BulkJobStatus::Processing.is_unfinished());
        assert!(!BulkJobStatus::Completed.is_unfinished());
        assert!(BulkJobStatus::Completed.is_terminal());
        assert!(BulkJobStatus::CompletedWithErrors.is_terminal());
        assert!(BulkJobStatus::Failed.is_terminal());
    }

    #[test]
    fn string_value_objects_trim_and_enforce_limits() {
        assert_eq!(OrderNumber::try_new("  C0001 ").unwrap().as_str(), "C0001");
        assert_eq!(Branch::try_new(" 01 ").unwrap().as_str(), "01");
        assert_eq!(
            CustomerCode::try_new(" 000001 ").unwrap().as_str(),
            "000001"
        );
        assert_eq!(StoreCode::try_new(" 01 ").unwrap().as_str(), "01");
        assert_eq!(
            OrderStatus::try_new(" Aprovado ").unwrap().as_str(),
            "Aprovado"
        );
        assert_eq!(ProductCode::try_new(" PA1001 ").unwrap().as_str(), "PA1001");
        assert_eq!(
            Description::try_new("  Plano mensal  ").unwrap().as_str(),
            "Plano mensal"
        );

        assert!(OrderNumber::try_new(" ").is_err());
        assert!(Branch::try_new(" ").is_err());
        assert!(CustomerCode::try_new(" ").is_err());
        assert!(StoreCode::try_new(" ").is_err());
        assert!(OrderStatus::try_new(" ").is_err());
        assert!(ProductCode::try_new(" ").is_err());
        assert!(Description::try_new(" ").is_err());

        assert!(OrderNumber::try_new(&"a".repeat(31)).is_err());
        assert!(Branch::try_new(&"a".repeat(11)).is_err());
        assert!(CustomerCode::try_new(&"a".repeat(21)).is_err());
        assert!(StoreCode::try_new(&"a".repeat(11)).is_err());
        assert!(OrderStatus::try_new(&"a".repeat(31)).is_err());
        assert!(ProductCode::try_new(&"a".repeat(31)).is_err());
        assert!(Description::try_new(&"a".repeat(201)).is_err());

        assert!(OrderNumber::try_new(&"a".repeat(30)).is_ok());
        assert!(Branch::try_new(&"a".repeat(10)).is_ok());
        assert!(CustomerCode::try_new(&"a".repeat(20)).is_ok());
        assert!(StoreCode::try_new(&"a".repeat(10)).is_ok());
        assert!(OrderStatus::try_new(&"a".repeat(30)).is_ok());
        assert!(ProductCode::try_new(&"a".repeat(30)).is_ok());
        assert!(Description::try_new(&"a".repeat(200)).is_ok());
    }

    #[test]
    fn issue_date_accepts_only_strict_iso_date() {
        let date = IssueDate::parse(" 2026-12-01 ").unwrap();
        assert_eq!(
            date.as_naive_date(),
            NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
        );
        assert_eq!(date.to_string(), "2026-12-01");
        assert_eq!(
            IssueDate::parse(" ").unwrap_err().as_slice()[0].message(),
            "issue date must not be blank"
        );
        for raw in ["2026-2-1", "01/12/2026", "2026-13-01", "2026-02-30"] {
            assert!(IssueDate::parse(raw).is_err(), "expected error for {raw}");
        }
    }

    #[test]
    fn quantity_requires_positive_decimal() {
        let quantity = Quantity::parse(" 2.5 ").unwrap();
        assert_eq!(quantity.as_decimal(), Decimal::new(25, 1));
        assert_eq!(
            Quantity::parse(" ").unwrap_err().as_slice()[0].message(),
            "quantity must not be blank"
        );
        assert_eq!(
            Quantity::parse("abc").unwrap_err().as_slice()[0].message(),
            "invalid quantity"
        );
        assert!(Quantity::parse("0").is_err());
        assert!(Quantity::parse("-1").is_err());
        assert!(Quantity::try_new(Decimal::ZERO).is_err());
    }

    #[test]
    fn money_allows_zero_and_rejects_negative() {
        assert_eq!(
            Money::try_new(Decimal::ZERO).unwrap().as_decimal(),
            Decimal::ZERO
        );
        let money = Money::parse(" 10.50 ").unwrap();
        assert_eq!(money.as_decimal(), Decimal::new(1050, 2));
        assert_eq!(
            Money::parse(" ").unwrap_err().as_slice()[0].message(),
            "unit price must not be blank"
        );
        assert_eq!(
            Money::parse("abc").unwrap_err().as_slice()[0].message(),
            "invalid unit price"
        );
        assert!(Money::parse("-0.01").is_err());
    }
}
