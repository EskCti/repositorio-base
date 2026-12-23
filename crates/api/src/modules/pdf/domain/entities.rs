use chrono::{DateTime, Utc};
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use super::value_objects::{
    ParagraphText, ReportSubtitle, ReportTable, ReportTitle, SectionHeading,
};

/// Limites default do domínio (espelham `PdfSettings::default`).
pub const DEFAULT_MAX_SECTIONS: usize = 50;
pub const DEFAULT_MAX_ROWS: usize = 1000;

/// Template de origem do relatório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReportTemplate {
    Portfolio,
    Custom,
}

impl ReportTemplate {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Portfolio => "portfolio",
            Self::Custom => "custom",
        }
    }
}

/// Metadados do relatório usados no PDF (autor e data de geração).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportMetadata {
    pub generated_by: Uuid,
    pub generated_at: DateTime<Utc>,
}

/// Entrada bruta de tabela (strings ainda não validadas).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TableInput {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Entrada bruta de uma seção.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SectionInput {
    pub heading: String,
    pub paragraphs: Vec<String>,
    pub table: Option<TableInput>,
}

/// Entrada bruta do relatório (independente de serde/HTTP).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportInput {
    pub title: String,
    pub subtitle: Option<String>,
    pub sections: Vec<SectionInput>,
}

/// Seção validada do relatório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportSection {
    heading: SectionHeading,
    paragraphs: Vec<ParagraphText>,
    table: Option<ReportTable>,
}

impl ReportSection {
    pub fn heading(&self) -> &SectionHeading {
        &self.heading
    }

    pub fn paragraphs(&self) -> &[ParagraphText] {
        &self.paragraphs
    }

    pub fn table(&self) -> Option<&ReportTable> {
        self.table.as_ref()
    }
}

/// Aggregate do relatório PDF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfReport {
    title: ReportTitle,
    subtitle: Option<ReportSubtitle>,
    sections: Vec<ReportSection>,
    template: ReportTemplate,
    metadata: ReportMetadata,
}

impl PdfReport {
    /// Cria com os limites default (50 seções, 1000 linhas de tabela).
    pub fn create(
        input: ReportInput,
        template: ReportTemplate,
        metadata: ReportMetadata,
    ) -> DomainResult<Self> {
        Self::create_with_limits(
            input,
            template,
            metadata,
            DEFAULT_MAX_SECTIONS,
            DEFAULT_MAX_ROWS,
        )
    }

    /// Valida o relatório acumulando **todos** os erros (RN-008).
    pub fn create_with_limits(
        input: ReportInput,
        template: ReportTemplate,
        metadata: ReportMetadata,
        max_sections: usize,
        max_rows: usize,
    ) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();

        let title = match ReportTitle::try_new(&input.title) {
            Ok(title) => Some(title),
            Err(found) => {
                errors.extend(found);
                None
            }
        };

        let subtitle = match input.subtitle.as_deref().map(str::trim) {
            Some(raw) if !raw.is_empty() => match ReportSubtitle::try_new(raw) {
                Ok(subtitle) => Some(subtitle),
                Err(found) => {
                    errors.extend(found);
                    None
                }
            },
            _ => None,
        };

        if input.sections.is_empty() {
            errors.extend(DomainErrors::single(
                "report must contain at least one section",
            ));
        }
        if input.sections.len() > max_sections {
            errors.extend(DomainErrors::single(format!(
                "report must contain at most {max_sections} sections"
            )));
        }

        let mut sections = Vec::with_capacity(input.sections.len());
        let mut total_rows = 0usize;
        for (section_index, section) in input.sections.iter().enumerate() {
            let number = section_index + 1;
            let heading = match SectionHeading::try_new(&section.heading) {
                Ok(heading) => Some(heading),
                Err(found) => {
                    errors.extend(prefix_errors(&format!("section {number}"), &found));
                    None
                }
            };

            let mut paragraphs = Vec::with_capacity(section.paragraphs.len());
            for (paragraph_index, paragraph) in section.paragraphs.iter().enumerate() {
                match ParagraphText::try_new(paragraph) {
                    Ok(paragraph) => paragraphs.push(paragraph),
                    Err(found) => errors.extend(prefix_errors(
                        &format!("section {number} paragraph {}", paragraph_index + 1),
                        &found,
                    )),
                }
            }

            let table = match &section.table {
                Some(table_input) => {
                    total_rows += table_input.rows.len();
                    match ReportTable::try_new(&table_input.headers, &table_input.rows) {
                        Ok(table) => Some(table),
                        Err(found) => {
                            errors.extend(prefix_errors(&format!("section {number}"), &found));
                            None
                        }
                    }
                }
                None => None,
            };

            if section.paragraphs.is_empty() && section.table.is_none() {
                errors.extend(DomainErrors::single(format!(
                    "section {number}: section must contain at least one paragraph or table"
                )));
            }

            if let Some(heading) = heading {
                sections.push(ReportSection {
                    heading,
                    paragraphs,
                    table,
                });
            }
        }

        if total_rows > max_rows {
            errors.extend(DomainErrors::single(format!(
                "report must contain at most {max_rows} table rows"
            )));
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(Self {
            title: title.expect("title validated when no errors"),
            subtitle,
            sections,
            template,
            metadata,
        })
    }

    pub fn title(&self) -> &ReportTitle {
        &self.title
    }

    pub fn subtitle(&self) -> Option<&ReportSubtitle> {
        self.subtitle.as_ref()
    }

    pub fn sections(&self) -> &[ReportSection] {
        &self.sections
    }

    pub fn template(&self) -> ReportTemplate {
        self.template
    }

    pub fn metadata(&self) -> &ReportMetadata {
        &self.metadata
    }
}

fn prefix_errors(prefix: &str, found: &DomainErrors) -> DomainErrors {
    let mut output = DomainErrors::new();
    for error in found.as_slice() {
        output.extend(DomainErrors::single(format!(
            "{prefix}: {}",
            error.message()
        )));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use shared_kernel::DomainError;

    fn metadata() -> ReportMetadata {
        ReportMetadata {
            generated_by: Uuid::nil(),
            generated_at: Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap(),
        }
    }

    fn valid_input() -> ReportInput {
        ReportInput {
            title: "Relatório do Portfólio".into(),
            subtitle: Some("Resumo executivo".into()),
            sections: vec![SectionInput {
                heading: "Projetos".into(),
                paragraphs: vec!["Total de 2 projetos ativos.".into()],
                table: Some(TableInput {
                    headers: vec!["Nome".into(), "Status".into()],
                    rows: vec![vec!["Alpha".into(), "Planned".into()]],
                }),
            }],
        }
    }

    fn messages(errors: &DomainErrors) -> Vec<String> {
        errors
            .as_slice()
            .iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    #[test]
    fn creates_valid_report_and_exposes_accessors() {
        let report = PdfReport::create(valid_input(), ReportTemplate::Custom, metadata()).unwrap();
        assert_eq!(report.title().as_str(), "Relatório do Portfólio");
        assert_eq!(
            report.subtitle().map(ReportSubtitle::as_str),
            Some("Resumo executivo")
        );
        assert_eq!(report.sections().len(), 1);
        assert_eq!(report.sections()[0].heading().as_str(), "Projetos");
        assert_eq!(report.sections()[0].paragraphs().len(), 1);
        assert_eq!(report.sections()[0].table().unwrap().rows().len(), 1);
        assert_eq!(report.template(), ReportTemplate::Custom);
        assert_eq!(report.template().as_str(), "custom");
        assert_eq!(ReportTemplate::Portfolio.as_str(), "portfolio");
        assert_eq!(report.metadata(), &metadata());
    }

    #[test]
    fn blank_subtitle_becomes_none() {
        let mut input = valid_input();
        input.subtitle = Some("   ".into());
        let report = PdfReport::create(input, ReportTemplate::Custom, metadata()).unwrap();
        assert!(report.subtitle().is_none());
    }

    #[test]
    fn accumulates_all_errors_with_indexes() {
        let input = ReportInput {
            title: "x".into(),
            subtitle: Some("s".repeat(201)),
            sections: vec![
                SectionInput {
                    heading: "".into(),
                    paragraphs: vec!["   ".into()],
                    table: None,
                },
                SectionInput {
                    heading: "Tabela".into(),
                    paragraphs: vec![],
                    table: Some(TableInput {
                        headers: vec!["A".into(), "B".into()],
                        rows: vec![vec!["only-one".into()]],
                    }),
                },
            ],
        };
        let errors = PdfReport::create(input, ReportTemplate::Custom, metadata()).unwrap_err();
        let messages = messages(&errors);
        assert!(messages
            .iter()
            .any(|msg| msg.contains("report title must be between 2 and 120")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("report subtitle must be at most 200")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("section 1: section heading is required")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("section 1 paragraph 1: paragraph text must not be blank")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("section 2: table row 1: expected 2 cells, found 1")));
        // seção 1 tem parágrafo (inválido) => não conta como vazia; o erro de
        // conteúdo ausente só é emitido quando ambos estão vazios.
        assert!(!messages
            .iter()
            .any(|msg| msg.contains("section 1: section must contain")));
    }

    #[test]
    fn empty_sections_and_section_without_content_are_rejected() {
        let no_sections = PdfReport::create(
            ReportInput {
                title: "Relatório".into(),
                subtitle: None,
                sections: vec![],
            },
            ReportTemplate::Custom,
            metadata(),
        )
        .unwrap_err();
        assert_eq!(
            messages(&no_sections),
            vec!["report must contain at least one section"]
        );

        let empty_section = PdfReport::create(
            ReportInput {
                title: "Relatório".into(),
                subtitle: None,
                sections: vec![SectionInput {
                    heading: "Vazia".into(),
                    paragraphs: vec![],
                    table: None,
                }],
            },
            ReportTemplate::Custom,
            metadata(),
        )
        .unwrap_err();
        assert_eq!(
            messages(&empty_section),
            vec!["section 1: section must contain at least one paragraph or table"]
        );
    }

    #[test]
    fn enforces_section_and_row_limits() {
        let mut input = valid_input();
        input.sections[0].table = Some(TableInput {
            headers: vec!["Nome".into()],
            rows: vec![vec!["A".into()], vec!["B".into()], vec!["C".into()]],
        });
        let row_errors =
            PdfReport::create_with_limits(input.clone(), ReportTemplate::Custom, metadata(), 50, 2)
                .unwrap_err();
        assert_eq!(
            messages(&row_errors),
            vec!["report must contain at most 2 table rows"]
        );

        let mut two_sections = input.clone();
        two_sections.sections.push(input.sections[0].clone());
        let section_errors = PdfReport::create_with_limits(
            two_sections,
            ReportTemplate::Custom,
            metadata(),
            1,
            1000,
        )
        .unwrap_err();
        assert_eq!(
            messages(&section_errors),
            vec!["report must contain at most 1 sections"]
        );
    }

    #[test]
    fn prefix_errors_keeps_domain_error_messages() {
        let found = DomainErrors::from(vec![
            DomainError::validation("first"),
            DomainError::validation("second"),
        ]);
        let prefixed = prefix_errors("section 1", &found);
        assert_eq!(
            messages(&prefixed),
            vec!["section 1: first", "section 1: second"]
        );
    }
}
