use std::sync::Arc;

use chrono::Utc;
use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::config::PdfSettings;
use crate::modules::catalog::domain::ProjectStatus;
use crate::modules::pdf::domain::ports::{PortfolioReportSource, PortfolioSnapshot};
use crate::modules::pdf::domain::{
    PdfReport, ReportInput, ReportMetadata, ReportTemplate, SectionInput, TableInput,
};

use super::dto::PortfolioReportParams;

const PROJECT_HEADERS: [&str; 6] = [
    "Projeto",
    "Status",
    "Início",
    "Término",
    "Equipes",
    "Tecnologias",
];

/// Monta o relatório do portfólio a partir do snapshot e do filtro canônico.
pub fn build_portfolio_report(
    snapshot: PortfolioSnapshot,
    filter_status: Option<&str>,
    metadata: ReportMetadata,
    settings: &PdfSettings,
) -> DomainResult<PdfReport> {
    let title = match filter_status {
        Some(status) => format!("Relatório do Portfólio - {status}"),
        None => "Relatório do Portfólio".to_string(),
    };
    let subtitle = format!(
        "Gerado em {}",
        metadata.generated_at.format("%Y-%m-%d %H:%M UTC")
    );

    let mut health_paragraphs = vec![format!("Total de projetos: {}", snapshot.total_projects)];
    if snapshot.status_counts.is_empty() {
        health_paragraphs.push("Nenhum projeto por status.".to_string());
    } else {
        for entry in &snapshot.status_counts {
            health_paragraphs.push(format!("{}: {}", entry.status, entry.total));
        }
    }

    let mut project_paragraphs = Vec::new();
    let table = if snapshot.projects.is_empty() {
        let message = match filter_status {
            Some(status) => format!("Nenhum projeto encontrado para o status {status}."),
            None => "Nenhum projeto encontrado.".to_string(),
        };
        project_paragraphs.push(message);
        None
    } else {
        if snapshot.filtered_total > snapshot.projects.len() as i64 {
            project_paragraphs.push(format!(
                "Exibindo os primeiros {} de {} projetos (limite de {} linhas).",
                snapshot.projects.len(),
                snapshot.filtered_total,
                settings.max_rows
            ));
        }
        let rows = snapshot
            .projects
            .iter()
            .map(|project| {
                vec![
                    project.name.clone(),
                    project.status.clone(),
                    format_date(project.start),
                    format_date(project.end),
                    project.team_count.to_string(),
                    project.tech_count.to_string(),
                ]
            })
            .collect();
        Some(TableInput {
            headers: PROJECT_HEADERS
                .iter()
                .map(|value| value.to_string())
                .collect(),
            rows,
        })
    };

    let input = ReportInput {
        title,
        subtitle: Some(subtitle),
        sections: vec![
            SectionInput {
                heading: "Resumo de saúde".into(),
                paragraphs: health_paragraphs,
                table: None,
            },
            SectionInput {
                heading: "Projetos".into(),
                paragraphs: project_paragraphs,
                table,
            },
        ],
    };

    PdfReport::create_with_limits(
        input,
        ReportTemplate::Portfolio,
        metadata,
        settings.max_sections.max(2),
        settings.max_rows,
    )
}

fn format_date(date: Option<chrono::NaiveDate>) -> String {
    match date {
        Some(date) => date.format("%Y-%m-%d").to_string(),
        None => "-".to_string(),
    }
}

/// Use case de geração do relatório do portfólio.
pub struct GeneratePortfolioReportUseCase {
    source: Arc<dyn PortfolioReportSource>,
    settings: PdfSettings,
}

impl GeneratePortfolioReportUseCase {
    pub fn new(source: Arc<dyn PortfolioReportSource>, settings: PdfSettings) -> Self {
        Self { source, settings }
    }

    pub async fn execute(
        &self,
        actor_id: Uuid,
        params: PortfolioReportParams,
    ) -> DomainResult<PdfReport> {
        let raw_status = params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let canonical_status = match raw_status {
            Some(raw) => Some(ProjectStatus::parse(raw)?.as_str().to_string()),
            None => None,
        };
        let snapshot = self
            .source
            .fetch(canonical_status.as_deref(), self.settings.max_rows)
            .await?;
        let metadata = ReportMetadata {
            generated_by: actor_id,
            generated_at: Utc::now(),
        };
        build_portfolio_report(
            snapshot,
            canonical_status.as_deref(),
            metadata,
            &self.settings,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::{NaiveDate, TimeZone};
    use shared_kernel::DomainErrors;

    use crate::modules::pdf::domain::ports::{
        PortfolioProject, PortfolioReportSource, StatusCount,
    };

    fn metadata() -> ReportMetadata {
        ReportMetadata {
            generated_by: Uuid::nil(),
            generated_at: Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap(),
        }
    }

    fn snapshot() -> PortfolioSnapshot {
        PortfolioSnapshot {
            total_projects: 3,
            status_counts: vec![
                StatusCount {
                    status: "Completed".into(),
                    total: 2,
                },
                StatusCount {
                    status: "Planned".into(),
                    total: 1,
                },
            ],
            projects: vec![
                PortfolioProject {
                    name: "Alpha".into(),
                    status: "Completed".into(),
                    start: Some(NaiveDate::from_ymd_opt(2026, 1, 10).unwrap()),
                    end: Some(NaiveDate::from_ymd_opt(2026, 2, 20).unwrap()),
                    team_count: 2,
                    tech_count: 3,
                },
                PortfolioProject {
                    name: "Beta".into(),
                    status: "Planned".into(),
                    start: None,
                    end: None,
                    team_count: 1,
                    tech_count: 0,
                },
            ],
            filtered_total: 2,
        }
    }

    #[test]
    fn builds_report_with_health_summary_and_projects_table() {
        let report =
            build_portfolio_report(snapshot(), None, metadata(), &PdfSettings::default()).unwrap();
        assert_eq!(report.title().as_str(), "Relatório do Portfólio");
        assert_eq!(report.template(), ReportTemplate::Portfolio);
        assert_eq!(report.sections().len(), 2);

        let health = &report.sections()[0];
        assert_eq!(health.heading().as_str(), "Resumo de saúde");
        let health_texts: Vec<&str> = health
            .paragraphs()
            .iter()
            .map(|paragraph| paragraph.as_str())
            .collect();
        assert_eq!(
            health_texts,
            vec!["Total de projetos: 3", "Completed: 2", "Planned: 1"]
        );

        let projects = &report.sections()[1];
        assert_eq!(projects.heading().as_str(), "Projetos");
        assert!(projects.paragraphs().is_empty());
        let table = projects.table().expect("projects table");
        assert_eq!(table.headers().len(), 6);
        assert_eq!(table.rows().len(), 2);
        let first: Vec<&str> = table.rows()[0].iter().map(|cell| cell.as_str()).collect();
        assert_eq!(
            first,
            vec!["Alpha", "Completed", "2026-01-10", "2026-02-20", "2", "3"]
        );
        let second: Vec<&str> = table.rows()[1].iter().map(|cell| cell.as_str()).collect();
        assert_eq!(second, vec!["Beta", "Planned", "-", "-", "1", "0"]);
    }

    #[test]
    fn uses_filter_in_title_and_empty_message() {
        let mut empty = snapshot();
        empty.projects.clear();
        empty.filtered_total = 0;
        let report = build_portfolio_report(
            empty,
            Some("Cancelled"),
            metadata(),
            &PdfSettings::default(),
        )
        .unwrap();
        assert_eq!(
            report.title().as_str(),
            "Relatório do Portfólio - Cancelled"
        );
        let projects = &report.sections()[1];
        assert!(projects.table().is_none());
        assert_eq!(
            projects.paragraphs()[0].as_str(),
            "Nenhum projeto encontrado para o status Cancelled."
        );
    }

    #[test]
    fn adds_truncation_note_when_filtered_total_exceeds_rows() {
        let mut truncated = snapshot();
        truncated.filtered_total = 10;
        let settings = PdfSettings {
            max_sections: 50,
            max_rows: 2,
            chunk_bytes: 1024,
        };
        let report = build_portfolio_report(truncated, None, metadata(), &settings).unwrap();
        let projects = &report.sections()[1];
        assert_eq!(
            projects.paragraphs()[0].as_str(),
            "Exibindo os primeiros 2 de 10 projetos (limite de 2 linhas)."
        );
    }

    #[test]
    fn reports_empty_status_counts() {
        let mut without_status = snapshot();
        without_status.status_counts.clear();
        let report =
            build_portfolio_report(without_status, None, metadata(), &PdfSettings::default())
                .unwrap();
        let texts: Vec<&str> = report.sections()[0]
            .paragraphs()
            .iter()
            .map(|paragraph| paragraph.as_str())
            .collect();
        assert_eq!(
            texts,
            vec!["Total de projetos: 3", "Nenhum projeto por status."]
        );
    }

    struct FakeSource {
        calls: std::sync::Mutex<Vec<(Option<String>, usize)>>,
        result: Result<PortfolioSnapshot, DomainErrors>,
    }

    impl FakeSource {
        fn ok(snapshot: PortfolioSnapshot) -> Self {
            Self {
                calls: std::sync::Mutex::new(Vec::new()),
                result: Ok(snapshot),
            }
        }

        fn err() -> Self {
            Self {
                calls: std::sync::Mutex::new(Vec::new()),
                result: Err(DomainErrors::single("database error")),
            }
        }
    }

    #[async_trait]
    impl PortfolioReportSource for FakeSource {
        async fn fetch(
            &self,
            status: Option<&str>,
            limit: usize,
        ) -> DomainResult<PortfolioSnapshot> {
            self.calls
                .lock()
                .unwrap()
                .push((status.map(str::to_string), limit));
            match &self.result {
                Ok(snapshot) => Ok(snapshot.clone()),
                Err(errors) => Err(errors.clone()),
            }
        }
    }

    #[tokio::test]
    async fn use_case_validates_status_and_forwards_canonical_filter() {
        let source = Arc::new(FakeSource::ok(snapshot()));
        let settings = PdfSettings {
            max_sections: 50,
            max_rows: 7,
            chunk_bytes: 1024,
        };
        let use_case = GeneratePortfolioReportUseCase::new(source.clone(), settings);
        let report = use_case
            .execute(
                Uuid::nil(),
                PortfolioReportParams {
                    status: Some(" completed ".into()),
                },
            )
            .await
            .unwrap();
        assert_eq!(report.template(), ReportTemplate::Portfolio);
        assert_eq!(
            *source.calls.lock().unwrap(),
            vec![(Some("Completed".to_string()), 7)]
        );

        let errors = use_case
            .execute(
                Uuid::nil(),
                PortfolioReportParams {
                    status: Some("Unknown".into()),
                },
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid project status");
        assert_eq!(source.calls.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn use_case_treats_blank_status_as_none_and_propagates_source_error() {
        let source = Arc::new(FakeSource::ok(snapshot()));
        let use_case = GeneratePortfolioReportUseCase::new(source.clone(), PdfSettings::default());
        use_case
            .execute(
                Uuid::nil(),
                PortfolioReportParams {
                    status: Some("   ".into()),
                },
            )
            .await
            .unwrap();
        assert_eq!(*source.calls.lock().unwrap(), vec![(None, 1000)]);

        let failing = Arc::new(FakeSource::err());
        let failing_use_case = GeneratePortfolioReportUseCase::new(failing, PdfSettings::default());
        let errors = failing_use_case
            .execute(Uuid::nil(), PortfolioReportParams::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
