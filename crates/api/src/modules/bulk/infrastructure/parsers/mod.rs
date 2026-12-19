//! Parsers de arquivos de pedidos (CSV e XML).

mod csv_parser;
mod xml_parser;

pub use csv_parser::CsvOrderParser;
pub use xml_parser::XmlOrderParser;

use shared_kernel::DomainResult;

use crate::modules::bulk::domain::{
    Branch, BulkOrderItem, BulkRowError, CustomerCode, Description, IssueDate, JobId, Money,
    OrderNumber, OrderStatus, ProductCode, Quantity, RowNumber, StoreCode,
};

const EXPECTED_HEADERS: [&str; 10] = [
    "numero",
    "filial",
    "cliente",
    "loja",
    "data_emissao",
    "status",
    "produto",
    "descricao",
    "quantidade",
    "preco_unitario",
];

#[derive(Debug, Clone)]
pub(crate) struct ValidOrderHeader {
    pub order_number: OrderNumber,
    pub branch: Branch,
    pub customer_code: CustomerCode,
    pub store_code: StoreCode,
    pub issue_date: IssueDate,
    pub order_status: OrderStatus,
}

pub(crate) struct RawOrderFields<'a> {
    pub numero: &'a str,
    pub filial: &'a str,
    pub cliente: &'a str,
    pub loja: &'a str,
    pub data_emissao: &'a str,
    pub status: &'a str,
}

pub(crate) struct RawItemFields<'a> {
    pub produto: &'a str,
    pub descricao: &'a str,
    pub quantidade: &'a str,
    pub preco_unitario: &'a str,
}

pub(crate) fn validate_order_header(
    job_id: &JobId,
    row_number: RowNumber,
    raw: &RawOrderFields<'_>,
    errors: &mut Vec<BulkRowError>,
) -> Option<ValidOrderHeader> {
    let order_number = validate_field(
        job_id,
        row_number,
        "numero",
        OrderNumber::try_new(raw.numero),
        errors,
    );
    let branch = validate_field(
        job_id,
        row_number,
        "filial",
        Branch::try_new(raw.filial),
        errors,
    );
    let customer_code = validate_field(
        job_id,
        row_number,
        "cliente",
        CustomerCode::try_new(raw.cliente),
        errors,
    );
    let store_code = validate_field(
        job_id,
        row_number,
        "loja",
        StoreCode::try_new(raw.loja),
        errors,
    );
    let issue_date = validate_field(
        job_id,
        row_number,
        "data_emissao",
        IssueDate::parse(raw.data_emissao),
        errors,
    );
    let order_status = validate_field(
        job_id,
        row_number,
        "status",
        OrderStatus::try_new(raw.status),
        errors,
    );

    Some(ValidOrderHeader {
        order_number: order_number?,
        branch: branch?,
        customer_code: customer_code?,
        store_code: store_code?,
        issue_date: issue_date?,
        order_status: order_status?,
    })
}

pub(crate) fn validate_order_item(
    job_id: &JobId,
    row_number: RowNumber,
    raw: &RawItemFields<'_>,
    errors: &mut Vec<BulkRowError>,
) -> Option<BulkOrderItem> {
    let product_code = validate_field(
        job_id,
        row_number,
        "produto",
        ProductCode::try_new(raw.produto),
        errors,
    );
    let description = validate_field(
        job_id,
        row_number,
        "descricao",
        Description::try_new(raw.descricao),
        errors,
    );
    let quantity = validate_field(
        job_id,
        row_number,
        "quantidade",
        Quantity::parse(raw.quantidade),
        errors,
    );
    let unit_price = validate_field(
        job_id,
        row_number,
        "preco_unitario",
        Money::parse(raw.preco_unitario),
        errors,
    );

    Some(BulkOrderItem::new(
        product_code?,
        description?,
        quantity?,
        unit_price?,
    ))
}

pub(crate) fn validate_field<T>(
    job_id: &JobId,
    row_number: RowNumber,
    field: &str,
    result: DomainResult<T>,
    errors: &mut Vec<BulkRowError>,
) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(domain_errors) => {
            for error in domain_errors.iter() {
                errors.push(BulkRowError::new(
                    *job_id,
                    row_number,
                    Some(field),
                    error.message(),
                ));
            }
            None
        }
    }
}

pub(crate) fn decode_utf8<'a>(content: &'a [u8], label: &str) -> DomainResult<&'a str> {
    std::str::from_utf8(content).map_err(|_| {
        shared_kernel::DomainErrors::single(format!("{label} file content must be UTF-8"))
    })
}

pub(crate) fn row_limit_error(max_rows: usize) -> shared_kernel::DomainErrors {
    shared_kernel::DomainErrors::single(format!("row limit exceeded: maximum is {max_rows}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::bulk::domain::JobId;

    #[test]
    fn validate_order_header_accumulates_all_errors() {
        let job_id = JobId::new_v4();
        let row = RowNumber::try_new(2).unwrap();
        let raw = RawOrderFields {
            numero: "",
            filial: " ",
            cliente: "C1",
            loja: "01",
            data_emissao: "2026-13-40",
            status: "A",
        };
        let mut errors = Vec::new();
        let header = validate_order_header(&job_id, row, &raw, &mut errors);
        assert!(header.is_none());
        let fields: Vec<_> = errors.iter().filter_map(|e| e.field()).collect();
        assert_eq!(fields, vec!["numero", "filial", "data_emissao"]);
        assert!(errors.iter().all(|e| e.row_number() == row));
    }

    #[test]
    fn validate_order_header_returns_valid_header() {
        let job_id = JobId::new_v4();
        let row = RowNumber::try_new(2).unwrap();
        let raw = RawOrderFields {
            numero: " C1 ",
            filial: "01",
            cliente: "0001",
            loja: "01",
            data_emissao: "2026-12-01",
            status: "Aprovado",
        };
        let mut errors = Vec::new();
        let header = validate_order_header(&job_id, row, &raw, &mut errors).unwrap();
        assert!(errors.is_empty());
        assert_eq!(header.order_number.as_str(), "C1");
        assert_eq!(header.branch.as_str(), "01");
        assert_eq!(header.customer_code.as_str(), "0001");
        assert_eq!(header.store_code.as_str(), "01");
        assert_eq!(header.issue_date.to_string(), "2026-12-01");
        assert_eq!(header.order_status.as_str(), "Aprovado");
    }

    #[test]
    fn validate_order_item_collects_errors_and_accepts_valid() {
        let job_id = JobId::new_v4();
        let row = RowNumber::try_new(3).unwrap();
        let mut errors = Vec::new();
        let invalid = RawItemFields {
            produto: "",
            descricao: "x",
            quantidade: "0",
            preco_unitario: "-1",
        };
        assert!(validate_order_item(&job_id, row, &invalid, &mut errors).is_none());
        assert_eq!(errors.len(), 3);
        assert_eq!(errors[0].field(), Some("produto"));
        assert_eq!(errors[1].field(), Some("quantidade"));
        assert_eq!(errors[2].field(), Some("preco_unitario"));

        let valid = RawItemFields {
            produto: "PA1",
            descricao: "Plano",
            quantidade: "1.5",
            preco_unitario: "10.50",
        };
        let mut errors = Vec::new();
        let item = validate_order_item(&job_id, row, &valid, &mut errors).unwrap();
        assert!(errors.is_empty());
        assert_eq!(item.product_code().as_str(), "PA1");
    }

    #[test]
    fn helpers_decode_utf8_and_format_errors() {
        assert_eq!(decode_utf8(b"abc", "CSV").unwrap(), "abc");
        assert!(decode_utf8(&[0xff], "CSV").is_err());
        assert_eq!(
            row_limit_error(10).as_slice()[0].message(),
            "row limit exceeded: maximum is 10"
        );
        assert_eq!(EXPECTED_HEADERS.len(), 10);
    }
}
