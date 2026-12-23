use shared_kernel::{DomainErrors, DomainResult, ValueObject};

/// Título do relatório (`trim`, 2..=120 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReportTitle(String);

impl ReportTitle {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        let length = trimmed.chars().count();
        if !(2..=120).contains(&length) {
            return Err(DomainErrors::single(
                "report title must be between 2 and 120 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ReportTitle {}

/// Subtítulo opcional do relatório (`trim`, 1..=200 caracteres quando presente).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReportSubtitle(String);

impl ReportSubtitle {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single(
                "report subtitle must not be blank when provided",
            ));
        }
        if trimmed.chars().count() > 200 {
            return Err(DomainErrors::single(
                "report subtitle must be at most 200 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ReportSubtitle {}

/// Título de seção (`trim`, 1..=120 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SectionHeading(String);

impl SectionHeading {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("section heading is required"));
        }
        if trimmed.chars().count() > 120 {
            return Err(DomainErrors::single(
                "section heading must be at most 120 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for SectionHeading {}

/// Texto de parágrafo (`trim`, 1..=2000 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParagraphText(String);

impl ParagraphText {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("paragraph text must not be blank"));
        }
        if trimmed.chars().count() > 2000 {
            return Err(DomainErrors::single(
                "paragraph text must be at most 2000 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ParagraphText {}

/// Cabeçalho de coluna de tabela (`trim`, 1..=60 caracteres).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TableHeader(String);

impl TableHeader {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("table header is required"));
        }
        if trimmed.chars().count() > 60 {
            return Err(DomainErrors::single(
                "table header must be at most 60 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TableHeader {}

/// Célula de tabela (`trim`, até 200 caracteres; vazia permitida).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TableCell(String);

impl TableCell {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.chars().count() > 200 {
            return Err(DomainErrors::single(
                "table cell must be at most 200 characters",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for TableCell {}

/// Limites máximos de cabeçalhos por tabela.
pub const MAX_TABLE_HEADERS: usize = 6;

/// Tabela validada com cabeçalhos e linhas de células.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportTable {
    headers: Vec<TableHeader>,
    rows: Vec<Vec<TableCell>>,
}

impl ReportTable {
    /// Valida cabeçalhos e linhas acumulando todos os erros (RN-008).
    pub fn try_new(headers: &[String], rows: &[Vec<String>]) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();

        if headers.is_empty() {
            errors.extend(DomainErrors::single("table must have at least one header"));
        }
        if headers.len() > MAX_TABLE_HEADERS {
            errors.extend(DomainErrors::single(format!(
                "table must have at most {MAX_TABLE_HEADERS} headers"
            )));
        }

        let mut parsed_headers = Vec::with_capacity(headers.len());
        for (index, raw) in headers.iter().enumerate() {
            match TableHeader::try_new(raw) {
                Ok(header) => parsed_headers.push(header),
                Err(found) => {
                    push_prefixed(&mut errors, &format!("table header {}", index + 1), &found)
                }
            }
        }

        let expected_cells = headers.len();
        let mut parsed_rows = Vec::with_capacity(rows.len());
        for (row_index, row) in rows.iter().enumerate() {
            if row.len() != expected_cells {
                errors.extend(DomainErrors::single(format!(
                    "table row {}: expected {} cells, found {}",
                    row_index + 1,
                    expected_cells,
                    row.len()
                )));
            }
            let mut parsed_cells = Vec::with_capacity(row.len());
            for (cell_index, raw) in row.iter().enumerate() {
                match TableCell::try_new(raw) {
                    Ok(cell) => parsed_cells.push(cell),
                    Err(found) => push_prefixed(
                        &mut errors,
                        &format!("table row {} cell {}", row_index + 1, cell_index + 1),
                        &found,
                    ),
                }
            }
            parsed_rows.push(parsed_cells);
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(Self {
            headers: parsed_headers,
            rows: parsed_rows,
        })
    }

    pub fn headers(&self) -> &[TableHeader] {
        &self.headers
    }

    pub fn rows(&self) -> &[Vec<TableCell>] {
        &self.rows
    }
}

fn push_prefixed(errors: &mut DomainErrors, prefix: &str, found: &DomainErrors) {
    for error in found.as_slice() {
        errors.extend(DomainErrors::single(format!(
            "{prefix}: {}",
            error.message()
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(errors: &DomainErrors) -> Vec<String> {
        errors
            .as_slice()
            .iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    #[test]
    fn report_title_validates_bounds_and_trims() {
        assert_eq!(
            ReportTitle::try_new("  Relatório  ").unwrap().as_str(),
            "Relatório"
        );
        assert_eq!(
            ReportTitle::try_new("x").unwrap_err().as_slice()[0].message(),
            "report title must be between 2 and 120 characters"
        );
        assert!(ReportTitle::try_new(&"a".repeat(121)).is_err());
        assert!(ReportTitle::try_new(&"a".repeat(120)).is_ok());
        assert!(ReportTitle::try_new("   ").is_err());
    }

    #[test]
    fn subtitle_validates_optional_text() {
        assert_eq!(
            ReportSubtitle::try_new("  Resumo  ").unwrap().as_str(),
            "Resumo"
        );
        assert!(ReportSubtitle::try_new("   ").is_err());
        assert!(ReportSubtitle::try_new(&"a".repeat(200)).is_ok());
        assert!(ReportSubtitle::try_new(&"a".repeat(201)).is_err());
    }

    #[test]
    fn heading_validates_bounds() {
        assert_eq!(
            SectionHeading::try_new("  Projetos  ").unwrap().as_str(),
            "Projetos"
        );
        assert!(SectionHeading::try_new("").is_err());
        assert!(SectionHeading::try_new(&"a".repeat(120)).is_ok());
        assert!(SectionHeading::try_new(&"a".repeat(121)).is_err());
    }

    #[test]
    fn paragraph_validates_bounds() {
        assert!(ParagraphText::try_new("  texto  ").is_ok());
        assert!(ParagraphText::try_new("   ").is_err());
        assert!(ParagraphText::try_new(&"a".repeat(2000)).is_ok());
        assert!(ParagraphText::try_new(&"a".repeat(2001)).is_err());
    }

    #[test]
    fn table_header_and_cell_validate_bounds() {
        assert_eq!(TableHeader::try_new("  Nome ").unwrap().as_str(), "Nome");
        assert!(TableHeader::try_new("  ").is_err());
        assert!(TableHeader::try_new(&"a".repeat(60)).is_ok());
        assert!(TableHeader::try_new(&"a".repeat(61)).is_err());

        assert_eq!(TableCell::try_new("  valor ").unwrap().as_str(), "valor");
        assert_eq!(TableCell::try_new("   ").unwrap().as_str(), "");
        assert!(TableCell::try_new(&"a".repeat(200)).is_ok());
        assert!(TableCell::try_new(&"a".repeat(201)).is_err());
    }

    #[test]
    fn table_validates_headers_and_rows() {
        let table = ReportTable::try_new(
            &["Nome".into(), "Status".into()],
            &[vec!["Alpha".into(), "Planned".into()]],
        )
        .unwrap();
        assert_eq!(table.headers().len(), 2);
        assert_eq!(table.rows().len(), 1);
        assert_eq!(table.rows()[0][0].as_str(), "Alpha");
    }

    #[test]
    fn table_accumulates_all_errors() {
        let errors = ReportTable::try_new(
            &["".into(), "b".repeat(61)],
            &[vec!["ok".into()], vec!["ok".into(), "c".repeat(201)]],
        )
        .unwrap_err();
        let messages = messages(&errors);
        assert_eq!(messages.len(), 4);
        assert!(messages
            .iter()
            .any(|msg| msg.contains("table header 1: table header is required")));
        assert!(messages.iter().any(|msg| msg.contains("table header 2:")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("table row 1: expected 2 cells, found 1")));
        assert!(messages.iter().any(
            |msg| msg.contains("table row 2 cell 2: table cell must be at most 200 characters")
        ));
    }

    #[test]
    fn table_enforces_header_bounds() {
        let empty = messages(&ReportTable::try_new(&[], &[]).unwrap_err());
        assert!(empty.contains(&"table must have at least one header".to_string()));

        let headers: Vec<String> = (0..7).map(|i| format!("H{i}")).collect();
        let too_many = messages(&ReportTable::try_new(&headers, &[]).unwrap_err());
        assert!(too_many.contains(&"table must have at most 6 headers".to_string()));
    }
}
