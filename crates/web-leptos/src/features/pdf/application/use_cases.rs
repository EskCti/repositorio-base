//! Casos de uso de apresentação do módulo PDF.

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::pdf::application::ports::IPdfApi;
use crate::features::pdf::domain::{CustomReportForm, PdfDownload, PortfolioPdfFilter};

pub struct GeneratePortfolioPdfUseCase {
    api: Arc<dyn IPdfApi>,
}

impl GeneratePortfolioPdfUseCase {
    pub fn new(api: Arc<dyn IPdfApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        filter: PortfolioPdfFilter,
    ) -> DomainResult<PdfDownload> {
        self.api.generate_portfolio(token, filter).await
    }
}

pub struct GenerateCustomPdfUseCase {
    api: Arc<dyn IPdfApi>,
}

impl GenerateCustomPdfUseCase {
    pub fn new(api: Arc<dyn IPdfApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: CustomReportForm) -> DomainResult<PdfDownload> {
        self.api.generate_custom(token, form).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::pdf::domain::ReportSectionForm;

    fn sample_download() -> PdfDownload {
        PdfDownload {
            filename: "custom-report.pdf".into(),
            content_type: "application/pdf".into(),
            bytes_base64: "JVBERi0=".into(),
        }
    }

    fn errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("primeiro erro"),
            DomainError::validation("segundo erro"),
        ])
    }

    struct FakePdfApi {
        ok: bool,
    }

    #[async_trait]
    impl IPdfApi for FakePdfApi {
        async fn generate_portfolio(
            &self,
            _token: &str,
            filter: PortfolioPdfFilter,
        ) -> DomainResult<PdfDownload> {
            if self.ok {
                let mut download = sample_download();
                download.filename = format!(
                    "portfolio-report-{}.pdf",
                    filter.status.unwrap_or_else(|| "all".into())
                );
                Ok(download)
            } else {
                Err(errors())
            }
        }

        async fn generate_custom(
            &self,
            _token: &str,
            form: CustomReportForm,
        ) -> DomainResult<PdfDownload> {
            if self.ok {
                let mut download = sample_download();
                download.filename = format!("{}-report.pdf", form.title);
                Ok(download)
            } else {
                Err(errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn IPdfApi> {
        Arc::new(FakePdfApi { ok })
    }

    fn messages(found: DomainErrors) -> Vec<String> {
        found
            .into_iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    #[tokio::test]
    async fn generate_portfolio_success_and_error() {
        let download = GeneratePortfolioPdfUseCase::new(api(true))
            .execute("jwt", PortfolioPdfFilter::new(Some("Completed".into())))
            .await
            .unwrap();
        assert_eq!(download.filename, "portfolio-report-Completed.pdf");
        assert!(download.is_pdf());

        let found = GeneratePortfolioPdfUseCase::new(api(false))
            .execute("jwt", PortfolioPdfFilter::default())
            .await
            .unwrap_err();
        assert_eq!(messages(found), vec!["primeiro erro", "segundo erro"]);
    }

    #[tokio::test]
    async fn generate_custom_builds_payload_and_maps_errors() {
        let form = CustomReportForm {
            title: "Meu".into(),
            subtitle: None,
            sections: vec![ReportSectionForm {
                heading: "Seção".into(),
                paragraphs_text: "Texto".into(),
                ..Default::default()
            }],
        };
        let download = GenerateCustomPdfUseCase::new(api(true))
            .execute("jwt", form.clone())
            .await
            .unwrap();
        assert_eq!(download.filename, "Meu-report.pdf");

        let found = GenerateCustomPdfUseCase::new(api(false))
            .execute("jwt", form)
            .await
            .unwrap_err();
        assert_eq!(messages(found), vec!["primeiro erro", "segundo erro"]);
    }
}
