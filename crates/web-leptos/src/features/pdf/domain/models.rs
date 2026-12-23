//! Modelos de resposta do módulo PDF no cliente.

use serde::{Deserialize, Serialize};

/// PDF retornado pela API codificado em base64 para atravessar o server fn.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfDownload {
    pub filename: String,
    pub content_type: String,
    pub bytes_base64: String,
}

impl PdfDownload {
    pub fn is_pdf(&self) -> bool {
        self.content_type
            .trim()
            .eq_ignore_ascii_case("application/pdf")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_download_detects_content_type_and_defaults() {
        let download = PdfDownload::default();
        assert!(!download.is_pdf());

        let download = PdfDownload {
            filename: "custom-report.pdf".into(),
            content_type: "application/pdf".into(),
            bytes_base64: "JVBERi0=".into(),
        };
        assert!(download.is_pdf());
        assert_eq!(download.filename, "custom-report.pdf");
    }
}
