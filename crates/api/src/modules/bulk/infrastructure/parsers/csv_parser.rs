use std::collections::HashMap;

use shared_kernel::{DomainErrors, DomainResult};

use super::{
    decode_utf8, row_limit_error, validate_order_header, validate_order_item, RawItemFields,
    RawOrderFields, ValidOrderHeader, EXPECTED_HEADERS,
};
use crate::modules::bulk::domain::{
    BulkOrder, BulkOrderItem, BulkRowError, FileFormat, JobId, OrderFileParser, ParsedOrderFile,
    RowNumber,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct CsvOrderParser;

struct CsvOrderDraft {
    header: ValidOrderHeader,
    items: Vec<BulkOrderItem>,
    rows: Vec<RowNumber>,
}

impl OrderFileParser for CsvOrderParser {
    fn format(&self) -> FileFormat {
        FileFormat::Csv
    }

    fn parse(
        &self,
        job_id: &JobId,
        content: &[u8],
        max_rows: usize,
    ) -> DomainResult<ParsedOrderFile> {
        if content.is_empty() {
            return Err(DomainErrors::single("CSV file is empty"));
        }
        let text = decode_utf8(content, "CSV")?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.trim().is_empty() {
            return Err(DomainErrors::single("CSV file is empty"));
        }

        let delimiter = detect_delimiter(text);
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(true)
            .flexible(true)
            .trim(csv::Trim::All)
            .from_reader(text.as_bytes());

        let headers = reader
            .headers()
            .map_err(|error| DomainErrors::single(format!("invalid CSV header: {error}")))?;
        let normalized: Vec<String> = headers
            .iter()
            .map(|header| header.trim().to_ascii_lowercase())
            .collect();
        if normalized.len() != EXPECTED_HEADERS.len()
            || normalized
                .iter()
                .zip(EXPECTED_HEADERS.iter())
                .any(|(actual, expected)| actual != expected)
        {
            return Err(DomainErrors::single(format!(
                "CSV header must be exactly: {}",
                EXPECTED_HEADERS.join(",")
            )));
        }

        let mut total_rows = 0_i64;
        let mut success_rows = 0_i64;
        let mut errors: Vec<BulkRowError> = Vec::new();
        let mut drafts: Vec<CsvOrderDraft> = Vec::new();
        let mut index_by_key: HashMap<(String, String), usize> = HashMap::new();
        let mut record_count = 0_usize;

        for record in reader.records() {
            let record =
                record.map_err(|error| DomainErrors::single(format!("invalid CSV: {error}")))?;
            record_count += 1;
            if record_count > max_rows {
                return Err(row_limit_error(max_rows));
            }
            total_rows += 1;

            let line = record
                .position()
                .map(|position| position.line())
                .unwrap_or(record_count as u64 + 1);
            let row_number = RowNumber::try_new(i64::try_from(line).unwrap_or(i64::MAX))?;

            if record.len() != EXPECTED_HEADERS.len() {
                errors.push(BulkRowError::new(
                    *job_id,
                    row_number,
                    None,
                    format!(
                        "row must have {} columns, found {}",
                        EXPECTED_HEADERS.len(),
                        record.len()
                    ),
                ));
                continue;
            }

            let header_raw = RawOrderFields {
                numero: record.get(0).unwrap_or(""),
                filial: record.get(1).unwrap_or(""),
                cliente: record.get(2).unwrap_or(""),
                loja: record.get(3).unwrap_or(""),
                data_emissao: record.get(4).unwrap_or(""),
                status: record.get(5).unwrap_or(""),
            };
            let item_raw = RawItemFields {
                produto: record.get(6).unwrap_or(""),
                descricao: record.get(7).unwrap_or(""),
                quantidade: record.get(8).unwrap_or(""),
                preco_unitario: record.get(9).unwrap_or(""),
            };

            let mut row_errors = Vec::new();
            let header = validate_order_header(job_id, row_number, &header_raw, &mut row_errors);
            let item = validate_order_item(job_id, row_number, &item_raw, &mut row_errors);
            let (Some(header), Some(item)) = (header, item) else {
                errors.extend(row_errors);
                continue;
            };

            let key = (
                header.order_number.as_str().to_string(),
                header.branch.as_str().to_string(),
            );
            if let Some(&draft_index) = index_by_key.get(&key) {
                let draft = &mut drafts[draft_index];
                let conflicts = header_conflicts(&draft.header, &header);
                if conflicts.is_empty() {
                    draft.items.push(item);
                    draft.rows.push(row_number);
                    success_rows += 1;
                } else {
                    for field in conflicts {
                        errors.push(BulkRowError::new(
                            *job_id,
                            row_number,
                            Some(field),
                            "header field differs from previous row for the same numero and filial",
                        ));
                    }
                }
            } else {
                let draft_index = drafts.len();
                index_by_key.insert(key, draft_index);
                drafts.push(CsvOrderDraft {
                    header,
                    items: vec![item],
                    rows: vec![row_number],
                });
                success_rows += 1;
            }
        }

        let mut orders = Vec::new();
        for draft in drafts {
            let CsvOrderDraft {
                header,
                items,
                rows,
            } = draft;
            let row_count = rows.len() as i64;
            match BulkOrder::new(
                *job_id,
                header.order_number,
                header.branch,
                header.customer_code,
                header.store_code,
                header.issue_date,
                header.order_status,
                items,
            ) {
                Ok(order) => orders.push(order),
                Err(domain_errors) => {
                    success_rows -= row_count;
                    for row_number in rows {
                        for error in domain_errors.iter() {
                            errors.push(BulkRowError::new(
                                *job_id,
                                row_number,
                                None,
                                error.message(),
                            ));
                        }
                    }
                }
            }
        }

        errors.sort_by_key(|error| error.row_number().as_i64());
        Ok(ParsedOrderFile {
            total_rows,
            success_rows,
            orders,
            errors,
        })
    }
}

fn detect_delimiter(text: &str) -> u8 {
    let first_line = text.lines().next().unwrap_or("");
    let commas = first_line
        .chars()
        .filter(|character| *character == ',')
        .count();
    let semicolons = first_line
        .chars()
        .filter(|character| *character == ';')
        .count();
    if semicolons > commas {
        b';'
    } else {
        b','
    }
}

fn header_conflicts(
    existing: &ValidOrderHeader,
    candidate: &ValidOrderHeader,
) -> Vec<&'static str> {
    let mut conflicts = Vec::new();
    if existing.customer_code != candidate.customer_code {
        conflicts.push("cliente");
    }
    if existing.store_code != candidate.store_code {
        conflicts.push("loja");
    }
    if existing.issue_date != candidate.issue_date {
        conflicts.push("data_emissao");
    }
    if existing.order_status != candidate.order_status {
        conflicts.push("status");
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    const HEADER: &str =
        "numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario";

    fn job_id() -> JobId {
        JobId::new_v4()
    }

    fn parse(content: &str, max_rows: usize) -> DomainResult<ParsedOrderFile> {
        CsvOrderParser.parse(&job_id(), content.as_bytes(), max_rows)
    }

    #[test]
    fn parser_exposes_csv_format() {
        assert_eq!(CsvOrderParser.format(), FileFormat::Csv);
    }

    #[test]
    fn valid_csv_groups_rows_by_numero_and_filial() {
        let parsed = parse(
            &format!(
                "{HEADER}\nC0001,01,0001,01,2026-12-01,Aprovado,PA1,Plano,2,10.50\nC0001,01,0001,01,2026-12-01,Aprovado,PA2,Suporte,1.5,4\nC0002,02,0002,02,2026-12-02,Aprovado,PA1,Plano,1,9\n"
            ),
            100,
        )
        .unwrap();
        assert_eq!(parsed.total_rows, 3);
        assert_eq!(parsed.success_rows, 3);
        assert_eq!(parsed.error_rows(), 0);
        assert!(parsed.errors.is_empty());
        assert_eq!(parsed.orders.len(), 2);

        let first = &parsed.orders[0];
        assert_eq!(first.order_number().as_str(), "C0001");
        assert_eq!(first.items().len(), 2);
        assert_eq!(first.total_value().as_decimal(), Decimal::new(2700, 2));
        let second = &parsed.orders[1];
        assert_eq!(second.order_number().as_str(), "C0002");
        assert_eq!(second.items().len(), 1);
    }

    #[test]
    fn semicolon_delimiter_and_bom_and_case_insensitive_header() {
        let header = HEADER.replace(',', ";").to_uppercase();
        let content =
            format!("\u{feff}{header}\n C0001 ; 01 ;0001;01;2026-12-01;Aprovado;PA1;Plano;1;10\n");
        let parsed = parse(&content, 10).unwrap();
        assert_eq!(parsed.orders.len(), 1);
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(
            parsed.orders[0].items()[0].quantity().as_decimal(),
            Decimal::ONE
        );
    }

    #[test]
    fn invalid_row_accumulates_all_field_errors_with_physical_line_number() {
        let parsed = parse(
            &format!(
                "{HEADER}\nC0001,01,0001,01,2026-12-01,Aprovado,PA1,Plano,1,10\nC0002,02,,02,2026-02-30,Aprovado,PA2,Suporte,0,-1\n"
            ),
            10,
        )
        .unwrap();
        assert_eq!(parsed.total_rows, 2);
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.orders.len(), 1);
        let row_errors: Vec<_> = parsed
            .errors
            .iter()
            .filter(|error| error.row_number().as_i64() == 3)
            .collect();
        let fields: Vec<_> = row_errors
            .iter()
            .filter_map(|error| error.field())
            .collect();
        assert_eq!(
            fields,
            vec!["cliente", "data_emissao", "quantidade", "preco_unitario"]
        );
    }

    #[test]
    fn wrong_column_count_is_reported_as_row_error() {
        let parsed = parse(&format!("{HEADER}\nC0001,01,only\n"), 10).unwrap();
        assert_eq!(parsed.total_rows, 1);
        assert_eq!(parsed.success_rows, 0);
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0].row_number().as_i64(), 2);
        assert_eq!(parsed.errors[0].field(), None);
        assert!(parsed.errors[0].message().contains("10 columns"));
    }

    #[test]
    fn conflicting_header_for_same_key_is_reported_and_row_not_grouped() {
        let parsed = parse(
            &format!(
                "{HEADER}\nC0001,01,0001,01,2026-12-01,Aprovado,PA1,Plano,1,10\nC0001,01,9999,02,2026-12-02,Aprovado,PA2,Suporte,1,5\n"
            ),
            10,
        )
        .unwrap();
        assert_eq!(parsed.total_rows, 2);
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.orders.len(), 1);
        assert_eq!(parsed.orders[0].items().len(), 1);
        let fields: Vec<_> = parsed.errors.iter().filter_map(|e| e.field()).collect();
        assert_eq!(fields, vec!["cliente", "loja", "data_emissao"]);
    }

    #[test]
    fn order_total_overflow_turns_group_lines_into_errors() {
        let huge = "79228162514264337593543950335";
        let parsed = parse(
            &format!(
                "{HEADER}\nC0001,01,0001,01,2026-12-01,Aprovado,PA1,Plano,{huge},2\nC0001,01,0001,01,2026-12-01,Aprovado,PA2,Suporte,1,1\n"
            ),
            10,
        )
        .unwrap();
        assert_eq!(parsed.total_rows, 2);
        assert_eq!(parsed.success_rows, 0);
        assert_eq!(parsed.error_rows(), 2);
        assert!(parsed.orders.is_empty());
        assert_eq!(parsed.errors.len(), 2);
        assert!(parsed
            .errors
            .iter()
            .all(|error| error.message() == "order total overflow"));
    }

    #[test]
    fn enforces_max_rows_and_accepts_exact_limit() {
        let content = format!(
            "{HEADER}\nC1,01,1,01,2026-12-01,A,PA1,D,1,1\nC2,01,1,01,2026-12-01,A,PA1,D,1,1\n"
        );
        assert!(parse(&content, 2).is_ok());
        let err = parse(&content, 1).unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "row limit exceeded: maximum is 1"
        );
    }

    #[test]
    fn rejects_empty_non_utf8_and_invalid_header() {
        assert_eq!(
            parse("", 10).unwrap_err().as_slice()[0].message(),
            "CSV file is empty"
        );
        assert_eq!(
            parse("   \n ", 10).unwrap_err().as_slice()[0].message(),
            "CSV file is empty"
        );
        let parser = CsvOrderParser;
        let err = parser.parse(&job_id(), &[0xff, 0xfe], 10).unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "CSV file content must be UTF-8"
        );

        let missing = parse("numero,filial\nC1,01\n", 10).unwrap_err();
        assert!(missing.as_slice()[0]
            .message()
            .contains("CSV header must be"));
        let extra = parse(&format!("{HEADER},extra\n"), 10).unwrap_err();
        assert!(extra.as_slice()[0].message().contains("CSV header must be"));
    }

    #[test]
    fn header_without_data_returns_empty_completed_result() {
        let parsed = parse(HEADER, 10).unwrap();
        assert_eq!(parsed.total_rows, 0);
        assert_eq!(parsed.success_rows, 0);
        assert!(parsed.orders.is_empty());
        assert!(parsed.errors.is_empty());
    }
}
