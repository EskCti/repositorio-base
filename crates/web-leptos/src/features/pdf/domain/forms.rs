//! Filtros e formulários do módulo PDF no cliente.
//!
//! Os parsers transformam o texto digitado na UI em payloads JSON aceitos pela
//! API: parágrafos separados por linha em branco; tabela com `|` como separador
//! de colunas e uma linha por registro.

use serde::{Deserialize, Serialize};

/// Filtro opcional do relatório do portfólio.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortfolioPdfFilter {
    pub status: Option<String>,
}

impl PortfolioPdfFilter {
    pub fn new(status: Option<String>) -> Self {
        Self {
            status: status
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
        }
    }
}

/// Tabela do payload customizado.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TablePayload {
    pub headers: Vec<String>,
    #[serde(default)]
    pub rows: Vec<Vec<String>>,
}

/// Seção do payload customizado.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionPayload {
    pub heading: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub table: Option<TablePayload>,
}

/// Payload enviado a `POST /api/pdf/reports/custom`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomReportPayload {
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    pub sections: Vec<SectionPayload>,
}

/// Formulário editável de uma seção.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportSectionForm {
    pub heading: String,
    pub paragraphs_text: String,
    pub table_enabled: bool,
    pub headers_text: String,
    pub rows_text: String,
}

impl ReportSectionForm {
    /// Divide o texto em parágrafos separados por linha(s) em branco.
    pub fn paragraphs(&self) -> Vec<String> {
        let mut paragraphs = Vec::new();
        let mut current: Vec<String> = Vec::new();
        for line in self.paragraphs_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                if !current.is_empty() {
                    paragraphs.push(current.join(" "));
                    current.clear();
                }
            } else {
                current.push(trimmed.to_string());
            }
        }
        if !current.is_empty() {
            paragraphs.push(current.join(" "));
        }
        paragraphs
    }

    /// Cabeçalhos separados por `|` (vazios descartados).
    pub fn headers(&self) -> Vec<String> {
        self.headers_text
            .split('|')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// Linhas (uma por linha de texto) com células separadas por `|`.
    pub fn rows(&self) -> Vec<Vec<String>> {
        self.rows_text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.split('|')
                    .map(|cell| cell.trim().to_string())
                    .collect()
            })
            .collect()
    }

    pub fn to_payload(&self) -> SectionPayload {
        SectionPayload {
            heading: self.heading.trim().to_string(),
            paragraphs: self.paragraphs(),
            table: if self.table_enabled {
                Some(TablePayload {
                    headers: self.headers(),
                    rows: self.rows(),
                })
            } else {
                None
            },
        }
    }
}

/// Formulário completo do relatório customizado.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomReportForm {
    pub title: String,
    pub subtitle: Option<String>,
    pub sections: Vec<ReportSectionForm>,
}

impl CustomReportForm {
    pub fn with_initial_section() -> Self {
        Self {
            title: String::new(),
            subtitle: None,
            sections: vec![ReportSectionForm::default()],
        }
    }

    pub fn build_payload(&self) -> CustomReportPayload {
        let subtitle = self
            .subtitle
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        CustomReportPayload {
            title: self.title.trim().to_string(),
            subtitle,
            sections: self
                .sections
                .iter()
                .map(ReportSectionForm::to_payload)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portfolio_filter_trims_and_discards_blank() {
        assert_eq!(PortfolioPdfFilter::new(None).status, None);
        assert_eq!(PortfolioPdfFilter::new(Some("   ".into())).status, None);
        assert_eq!(
            PortfolioPdfFilter::new(Some(" Completed ".into())).status,
            Some("Completed".to_string())
        );
    }

    #[test]
    fn section_form_parses_paragraphs_by_blank_lines() {
        let form = ReportSectionForm {
            paragraphs_text: "Primeira linha\ncontinuação.\n\nSegundo parágrafo.\n\n\nTerceiro."
                .into(),
            ..Default::default()
        };
        assert_eq!(
            form.paragraphs(),
            vec![
                "Primeira linha continuação.",
                "Segundo parágrafo.",
                "Terceiro."
            ]
        );
        assert!(ReportSectionForm::default().paragraphs().is_empty());
    }

    #[test]
    fn section_form_parses_pipe_table() {
        let form = ReportSectionForm {
            headers_text: " Nome | Status | ".to_string(),
            rows_text: "Alpha | Completed\n\n Beta | Planned \n".into(),
            table_enabled: true,
            ..Default::default()
        };
        assert_eq!(form.headers(), vec!["Nome", "Status"]);
        assert_eq!(
            form.rows(),
            vec![
                vec!["Alpha".to_string(), "Completed".to_string()],
                vec!["Beta".to_string(), "Planned".to_string()]
            ]
        );
        let payload = form.to_payload();
        assert_eq!(payload.table.expect("table").rows.len(), 2);
    }

    #[test]
    fn section_form_omits_table_when_disabled() {
        let form = ReportSectionForm {
            heading: "  Seção  ".into(),
            paragraphs_text: "Texto".into(),
            table_enabled: false,
            headers_text: "A|B".into(),
            rows_text: "1|2".into(),
        };
        let payload = form.to_payload();
        assert_eq!(payload.heading, "Seção");
        assert!(payload.table.is_none());
        assert_eq!(payload.paragraphs, vec!["Texto"]);
    }

    #[test]
    fn custom_report_form_builds_payload() {
        let form = CustomReportForm {
            title: "  Relatório  ".into(),
            subtitle: Some("   ".into()),
            sections: vec![
                ReportSectionForm {
                    heading: "Um".into(),
                    paragraphs_text: "Texto".into(),
                    ..Default::default()
                },
                ReportSectionForm {
                    heading: "Dois".into(),
                    paragraphs_text: "Outro".into(),
                    table_enabled: true,
                    headers_text: "H".into(),
                    rows_text: "C".into(),
                },
            ],
        };
        let payload = form.build_payload();
        assert_eq!(payload.title, "Relatório");
        assert!(payload.subtitle.is_none());
        assert_eq!(payload.sections.len(), 2);
        assert!(payload.sections[0].table.is_none());
        assert_eq!(payload.sections[1].table.as_ref().unwrap().rows[0][0], "C");

        let with_subtitle = CustomReportForm {
            subtitle: Some("  Resumo  ".into()),
            ..CustomReportForm::with_initial_section()
        };
        assert_eq!(
            with_subtitle.build_payload().subtitle,
            Some("Resumo".to_string())
        );
        assert_eq!(with_subtitle.sections.len(), 1);
    }
}
