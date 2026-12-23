//! Porta que isola a aplicação do transporte HTTP do módulo PDF.

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::pdf::domain::{CustomReportForm, PdfDownload, PortfolioPdfFilter};

#[async_trait]
pub trait IPdfApi: Send + Sync {
    async fn generate_portfolio(
        &self,
        token: &str,
        filter: PortfolioPdfFilter,
    ) -> DomainResult<PdfDownload>;
    async fn generate_custom(
        &self,
        token: &str,
        form: CustomReportForm,
    ) -> DomainResult<PdfDownload>;
}
