use async_trait::async_trait;
use csv::{ReaderBuilder, StringRecord};
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::ml_pricing::domain::ports::{
    ImportRow, ImportRowError, OfferDraft, OfferImportPort,
};

/// Cabeçalho canônico da importação assistida de ofertas.
pub const CANONICAL_HEADERS: [&str; 11] = [
    "code",
    "title",
    "supplier_cost",
    "marketplace_fee_percent",
    "marketplace_fee_fixed",
    "shipping_cost",
    "current_price",
    "target_margin",
    "ncm",
    "ean",
    "csosn",
];

/// ACL de importação CSV (somente leitura — RN-017/DEC-026).
///
/// Converte moeda BRL em centavos e percentual em basis points por parsing
/// decimal de string (sem `f64`), acumulando erros por linha/campo.
#[derive(Debug, Clone, Copy, Default)]
pub struct CsvOfferImportSource;

impl CsvOfferImportSource {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_sync(&self, bytes: &[u8]) -> DomainResult<Vec<ImportRow>> {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| DomainErrors::single("import file must be UTF-8"))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.trim().is_empty() {
            return Err(DomainErrors::single("import file is empty"));
        }
        let delimiter = if text
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|header| header.contains(';'))
            .unwrap_or(false)
        {
            b';'
        } else {
            b','
        };
        let mut reader = ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .delimiter(delimiter)
            .from_reader(text.as_bytes());
        let mut records = reader.records();
        let header = match records.next() {
            Some(Ok(record)) => record,
            Some(Err(_)) | None => return Err(DomainErrors::single("invalid import header")),
        };
        let headers: Vec<String> = header
            .iter()
            .map(|value| value.trim().to_ascii_lowercase())
            .collect();
        let expected: Vec<String> = CANONICAL_HEADERS
            .iter()
            .map(|value| (*value).to_string())
            .collect();
        if headers != expected {
            return Err(DomainErrors::single("invalid import header"));
        }

        let mut rows = Vec::new();
        for record in records {
            match record {
                Ok(record) => {
                    if record.iter().all(|value| value.trim().is_empty()) {
                        continue;
                    }
                    let line = record
                        .position()
                        .map(|position| position.line() as usize)
                        .unwrap_or(rows.len() + 2);
                    rows.push(parse_record(&record, line));
                }
                Err(error) => {
                    let line = error
                        .position()
                        .map(|position| position.line() as usize)
                        .unwrap_or(rows.len() + 2);
                    rows.push(ImportRow {
                        line,
                        result: Err(vec![row_error(line, "row", "invalid csv record")]),
                    });
                }
            }
        }
        Ok(rows)
    }
}

#[async_trait]
impl OfferImportPort for CsvOfferImportSource {
    async fn parse_csv(&self, bytes: &[u8]) -> DomainResult<Vec<ImportRow>> {
        self.parse_sync(bytes)
    }
}

fn row_error(line: usize, field: &str, message: &str) -> ImportRowError {
    ImportRowError {
        line,
        field: field.to_string(),
        message: format!("{field} {message}"),
    }
}

fn parse_record(record: &StringRecord, line: usize) -> ImportRow {
    if record.len() > CANONICAL_HEADERS.len() {
        return ImportRow {
            line,
            result: Err(vec![row_error(line, "row", "has too many columns")]),
        };
    }
    let mut errors = Vec::new();
    let get = |index: usize| record.get(index).map(str::trim).unwrap_or("");
    let supplier_cost_cents = parse_required_cents(get(2), "supplier_cost", line, &mut errors);
    let fee_percent_bps =
        parse_required_percent(get(3), "marketplace_fee_percent", line, &mut errors);
    let fee_fixed_cents = parse_required_cents(get(4), "marketplace_fee_fixed", line, &mut errors);
    let shipping_cost_cents = parse_required_cents(get(5), "shipping_cost", line, &mut errors);
    let current_price_cents = parse_required_cents(get(6), "current_price", line, &mut errors);
    let target_margin_bps = parse_required_percent(get(7), "target_margin", line, &mut errors);
    if !errors.is_empty() {
        return ImportRow {
            line,
            result: Err(errors),
        };
    }
    ImportRow {
        line,
        result: Ok(OfferDraft {
            code: get(0).to_string(),
            title: get(1).to_string(),
            supplier_cost_cents: supplier_cost_cents.expect("validated supplier cost"),
            fee_percent_bps: fee_percent_bps.expect("validated fee percent"),
            fee_fixed_cents: fee_fixed_cents.expect("validated fee fixed"),
            shipping_cost_cents: shipping_cost_cents.expect("validated shipping cost"),
            current_price_cents: current_price_cents.expect("validated current price"),
            target_margin_bps: target_margin_bps.expect("validated target margin"),
            ncm: optional_text(get(8)),
            ean: optional_text(get(9)),
            csosn: optional_text(get(10)),
            status: None,
        }),
    }
}

fn optional_text(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_required_cents(
    raw: &str,
    field: &str,
    line: usize,
    errors: &mut Vec<ImportRowError>,
) -> Option<i64> {
    if raw.trim().is_empty() {
        errors.push(row_error(line, field, "is required"));
        return None;
    }
    match parse_scaled_2(raw) {
        Ok(value) => Some(value),
        Err(message) => {
            errors.push(row_error(line, field, &message));
            None
        }
    }
}

fn parse_required_percent(
    raw: &str,
    field: &str,
    line: usize,
    errors: &mut Vec<ImportRowError>,
) -> Option<i64> {
    if raw.trim().is_empty() {
        errors.push(row_error(line, field, "is required"));
        return None;
    }
    match parse_scaled_2(raw) {
        Ok(value) => Some(value),
        Err(message) => {
            errors.push(row_error(line, field, &message));
            None
        }
    }
}

/// Converte um decimal em valor escalado por 100 (centavos ou basis points).
///
/// Aceita `100.00`, `100,00`, `1.234,56`, `1,234.56`, `R$ 176,47` e `12%`/`12,5`,
/// sempre com até 2 casas decimais; nunca usa ponto flutuante.
pub fn parse_scaled_2(raw: &str) -> Result<i64, String> {
    let compact = raw.trim().replace(' ', "");
    let without_currency = compact
        .strip_prefix("R$")
        .or_else(|| compact.strip_prefix("r$"))
        .unwrap_or(&compact)
        .trim();
    let without_percent = without_currency
        .strip_suffix('%')
        .unwrap_or(without_currency)
        .trim();
    if without_percent.is_empty() {
        return Err("is required".to_string());
    }
    if without_percent.starts_with('-') {
        return Err("must not be negative".to_string());
    }
    if without_percent.starts_with('+') {
        return Err("must be a valid number".to_string());
    }
    let (integer_digits, fraction_digits) = split_decimal(without_percent)?;
    if integer_digits.is_empty()
        || !integer_digits
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Err("must be a valid number".to_string());
    }
    if fraction_digits.len() > 2
        || !fraction_digits
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Err("must have at most 2 decimal places".to_string());
    }
    let padded = format!("{fraction_digits:0<2}");
    let combined = format!("{integer_digits}{padded}");
    let value: i128 = combined
        .parse()
        .map_err(|_| "number is too large".to_string())?;
    i64::try_from(value).map_err(|_| "number is too large".to_string())
}

fn split_decimal(cleaned: &str) -> Result<(String, String), String> {
    let comma_count = cleaned.matches(',').count();
    let dot_count = cleaned.matches('.').count();
    match (comma_count, dot_count) {
        (0, 0) => Ok((cleaned.to_string(), String::new())),
        (count, 0) => split_single_separator(cleaned, ',', count),
        (0, count) => split_single_separator(cleaned, '.', count),
        (_, _) => {
            let last_comma = cleaned.rfind(',').expect("comma present");
            let last_dot = cleaned.rfind('.').expect("dot present");
            if last_comma > last_dot {
                let (int_part, fraction) = cleaned.rsplit_once(',').expect("comma present");
                let integer_digits = int_part.replace('.', "");
                Ok((integer_digits, fraction.to_string()))
            } else {
                let (int_part, fraction) = cleaned.rsplit_once('.').expect("dot present");
                let integer_digits = int_part.replace(',', "");
                Ok((integer_digits, fraction.to_string()))
            }
        }
    }
}

fn split_single_separator(
    cleaned: &str,
    separator: char,
    count: usize,
) -> Result<(String, String), String> {
    if count == 1 {
        let (int_part, fraction) = cleaned.rsplit_once(separator).expect("separator present");
        if fraction.len() <= 2 {
            return Ok((int_part.to_string(), fraction.to_string()));
        }
    }
    if is_valid_thousands(cleaned, separator) {
        return Ok((cleaned.replace(separator, ""), String::new()));
    }
    Err("must be a valid number".to_string())
}

fn is_valid_thousands(cleaned: &str, separator: char) -> bool {
    let groups: Vec<&str> = cleaned.split(separator).collect();
    if groups.len() < 2 {
        return false;
    }
    let first_ok = !groups[0].is_empty()
        && groups[0].len() <= 3
        && groups[0]
            .chars()
            .all(|character| character.is_ascii_digit());
    let rest_ok = groups[1..]
        .iter()
        .all(|group| group.len() == 3 && group.chars().all(|character| character.is_ascii_digit()));
    first_ok && rest_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_CSV: &str = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-001,Organizador de Gaveta 4 Divisões,100.00,12,0,20.00,200.00,20,39249000,7891234567895,102\nSKU-002,Suporte de Celular Ajustável,50.00,0,4.00,10.00,71.11,10,,,102\nSKU-003,Kit Cabos USB-C 3un,0.00,10,0,0,100.00,20,123,123,12\nSKU-004,Caneca Térmica 500ml,40.00,10,0,0,130.00,20,39241000,7891234567895,\n";

    fn draft(rows: &[ImportRow], line: usize) -> &OfferDraft {
        rows.iter()
            .find(|row| row.line == line)
            .and_then(|row| row.result.as_ref().ok())
            .expect("valid draft")
    }

    #[test]
    fn parses_sample_csv_into_drafts() {
        let rows = CsvOfferImportSource::new()
            .parse_sync(SAMPLE_CSV.as_bytes())
            .unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].line, 2);
        let first = draft(&rows, 2);
        assert_eq!(first.code, "SKU-001");
        assert_eq!(first.supplier_cost_cents, 10_000);
        assert_eq!(first.fee_percent_bps, 1_200);
        assert_eq!(first.shipping_cost_cents, 2_000);
        assert_eq!(first.current_price_cents, 20_000);
        assert_eq!(first.target_margin_bps, 2_000);
        assert_eq!(first.ncm.as_deref(), Some("39249000"));
        let second = draft(&rows, 3);
        assert_eq!(second.fee_fixed_cents, 400);
        assert_eq!(second.ncm, None);
        assert_eq!(second.ean, None);
        assert_eq!(second.csosn.as_deref(), Some("102"));
        let third = draft(&rows, 4);
        assert_eq!(third.ncm.as_deref(), Some("123"));
        let fourth = draft(&rows, 5);
        assert_eq!(fourth.csosn, None);
    }

    #[test]
    fn accepts_semicolon_bom_and_decimal_comma() {
        let csv = "\u{feff}code;title;supplier_cost;marketplace_fee_percent;marketplace_fee_fixed;shipping_cost;current_price;target_margin;ncm;ean;csosn\nSKU-001;Oferta;R$ 176,47;12,5;0,00;1.234,56;200,00;20;;;\n";
        let rows = CsvOfferImportSource::new()
            .parse_sync(csv.as_bytes())
            .unwrap();
        let parsed = draft(&rows, 2);
        assert_eq!(parsed.supplier_cost_cents, 17_647);
        assert_eq!(parsed.fee_percent_bps, 1_250);
        assert_eq!(parsed.shipping_cost_cents, 123_456);
        assert_eq!(parsed.current_price_cents, 20_000);
        assert_eq!(parsed.ncm, None);
        assert_eq!(parsed.ean, None);
        assert_eq!(parsed.csosn, None);
    }

    #[test]
    fn skips_empty_lines_and_accepts_header_only() {
        let csv = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\n\n   \n";
        let rows = CsvOfferImportSource::new()
            .parse_sync(csv.as_bytes())
            .unwrap();
        assert!(rows.is_empty());
    }

    #[test]
    fn rejects_empty_invalid_header_and_non_utf8() {
        assert!(CsvOfferImportSource::new().parse_sync(b"").is_err());
        assert!(CsvOfferImportSource::new()
            .parse_sync(b"wrong,header\n1,2\n")
            .is_err());
        assert!(CsvOfferImportSource::new()
            .parse_sync(&[0xff, 0xfe, 0xfd])
            .is_err());
    }

    #[test]
    fn accumulates_row_errors_for_invalid_numbers_and_columns() {
        let csv = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-001,Oferta,abc,12,-1,1.2.3,10,20,,,\nSKU-002,Oferta com colunas demais,10,10,0,0,10,20,,,102,extra\n";
        let rows = CsvOfferImportSource::new()
            .parse_sync(csv.as_bytes())
            .unwrap();
        let first = rows[0].result.as_ref().unwrap_err();
        assert_eq!(first.len(), 3);
        assert_eq!(first[0].field, "supplier_cost");
        assert_eq!(first[1].field, "marketplace_fee_fixed");
        assert_eq!(first[2].field, "shipping_cost");
        let second = rows[1].result.as_ref().unwrap_err();
        assert_eq!(second[0].field, "row");
    }

    #[test]
    fn rejects_missing_required_fields() {
        let csv = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-001,Oferta,,,,,,\n";
        let rows = CsvOfferImportSource::new()
            .parse_sync(csv.as_bytes())
            .unwrap();
        let errors = rows[0].result.as_ref().unwrap_err();
        assert_eq!(errors.len(), 6);
    }

    #[test]
    fn parse_scaled_2_handles_currency_and_percent_formats() {
        assert_eq!(parse_scaled_2("100.00").unwrap(), 10_000);
        assert_eq!(parse_scaled_2("100,00").unwrap(), 10_000);
        assert_eq!(parse_scaled_2("R$ 176,47").unwrap(), 17_647);
        assert_eq!(parse_scaled_2("1.234,56").unwrap(), 123_456);
        assert_eq!(parse_scaled_2("1,234.56").unwrap(), 123_456);
        assert_eq!(parse_scaled_2("1.234").unwrap(), 123_400);
        assert_eq!(parse_scaled_2("12").unwrap(), 1_200);
        assert_eq!(parse_scaled_2("12,5").unwrap(), 1_250);
        assert_eq!(parse_scaled_2("12.5%").unwrap(), 1_250);
        assert_eq!(parse_scaled_2("0").unwrap(), 0);
        assert!(parse_scaled_2("-1").is_err());
        assert!(parse_scaled_2("1,2345").is_err());
        assert!(parse_scaled_2("abc").is_err());
    }
}
