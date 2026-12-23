use chrono::Utc;
use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::config::PdfSettings;
use crate::modules::pdf::domain::{
    PdfReport, ReportInput, ReportMetadata, ReportTemplate, SectionInput, TableInput,
};

use super::dto::CustomReportInDTO;

/// Converte o DTO HTTP no modelo de domínio e valida com os limites dados.
pub fn build_custom_report(
    input: CustomReportInDTO,
    metadata: ReportMetadata,
    settings: &PdfSettings,
) -> DomainResult<PdfReport> {
    let sections = input
        .sections
        .into_iter()
        .map(|section| SectionInput {
            heading: section.heading,
            paragraphs: section.paragraphs,
            table: section.table.map(|table| TableInput {
                headers: table.headers,
                rows: table.rows,
            }),
        })
        .collect();
    let report_input = ReportInput {
        title: input.title,
        subtitle: input.subtitle,
        sections,
    };
    PdfReport::create_with_limits(
        report_input,
        ReportTemplate::Custom,
        metadata,
        settings.max_sections,
        settings.max_rows,
    )
}

/// Use case de geração de relatório customizado.
pub struct GenerateCustomReportUseCase {
    settings: PdfSettings,
}

impl GenerateCustomReportUseCase {
    pub fn new(settings: PdfSettings) -> Self {
        Self { settings }
    }

    pub async fn execute(
        &self,
        actor_id: Uuid,
        input: CustomReportInDTO,
    ) -> DomainResult<PdfReport> {
        let metadata = ReportMetadata {
            generated_by: actor_id,
            generated_at: Utc::now(),
        };
        build_custom_report(input, metadata, &self.settings)
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    use super::*;
    use crate::modules::pdf::application::dto::{SectionInDTO, TableInDTO};

    fn metadata() -> ReportMetadata {
        ReportMetadata {
            generated_by: Uuid::nil(),
            generated_at: Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap(),
        }
    }

    fn valid_input() -> CustomReportInDTO {
        CustomReportInDTO {
            title: "Relatório Custom".into(),
            subtitle: Some("Subtítulo".into()),
            sections: vec![SectionInDTO {
                heading: "Seção".into(),
                paragraphs: vec!["Texto".into()],
                table: Some(TableInDTO {
                    headers: vec!["Coluna".into()],
                    rows: vec![vec!["Valor".into()]],
                }),
            }],
        }
    }

    #[test]
    fn build_custom_report_maps_dto_to_domain() {
        let settings = PdfSettings::default();
        let report = build_custom_report(valid_input(), metadata(), &settings).unwrap();
        assert_eq!(report.title().as_str(), "Relatório Custom");
        assert_eq!(report.template(), ReportTemplate::Custom);
        assert_eq!(report.metadata(), &metadata());
        assert_eq!(report.sections().len(), 1);
        assert_eq!(report.sections()[0].table().unwrap().rows().len(), 1);
    }

    #[test]
    fn build_custom_report_accumulates_validation_errors() {
        let input = CustomReportInDTO {
            title: "".into(),
            subtitle: None,
            sections: vec![
                SectionInDTO {
                    heading: "".into(),
                    paragraphs: vec![],
                    table: None,
                },
                SectionInDTO {
                    heading: "Tabela".into(),
                    paragraphs: vec![],
                    table: Some(TableInDTO {
                        headers: vec!["A".into(), "B".into()],
                        rows: vec![vec!["1".into()]],
                    }),
                },
            ],
        };
        let errors = build_custom_report(input, metadata(), &PdfSettings::default()).unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert_eq!(messages.len(), 4);
        assert!(messages
            .iter()
            .any(|message| message.contains("report title")));
        assert!(messages
            .iter()
            .any(|message| message.contains("section heading is required")));
        assert!(messages
            .iter()
            .any(|message| message.contains("at least one paragraph or table")));
        assert!(messages
            .iter()
            .any(|message| message.contains("expected 2 cells, found 1")));
    }

    #[test]
    fn build_custom_report_applies_settings_limits() {
        let settings = PdfSettings {
            max_sections: 1,
            max_rows: 1,
            chunk_bytes: 128,
        };
        let mut input = valid_input();
        input.sections[0].table = Some(TableInDTO {
            headers: vec!["A".into()],
            rows: vec![vec!["1".into()], vec!["2".into()]],
        });
        input.sections.push(SectionInDTO {
            heading: "Outra".into(),
            paragraphs: vec!["x".into()],
            table: None,
        });
        let errors = build_custom_report(input, metadata(), &settings).unwrap_err();
        let messages: Vec<&str> = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect();
        assert!(messages.contains(&"report must contain at most 1 sections"));
        assert!(messages.contains(&"report must contain at most 1 table rows"));
    }

    #[test]
    fn dto_defaults_missing_optional_fields() {
        let dto: CustomReportInDTO = serde_json::from_value(serde_json::json!({
            "title": "Relatório",
            "sections": [{"heading": "Seção"}]
        }))
        .unwrap();
        assert!(dto.subtitle.is_none());
        assert!(dto.sections[0].paragraphs.is_empty());
        assert!(dto.sections[0].table.is_none());
    }

    #[tokio::test]
    async fn execute_uses_actor_and_current_time() {
        let use_case = GenerateCustomReportUseCase::new(PdfSettings::default());
        let actor = Uuid::new_v4();
        let report = use_case.execute(actor, valid_input()).await.unwrap();
        assert_eq!(report.metadata().generated_by, actor);
        assert_eq!(report.template(), ReportTemplate::Custom);
    }
}
