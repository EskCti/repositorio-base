//! Adapter HTTP do módulo PDF via `#[server]` (DEC-015).
//!
//! Mantém o envelope `ApiResponse<T>` para preservar `{ "errors": [...] }`
//! (RN-008) ao atravessar a fronteira server fn → browser; o sucesso carrega o
//! PDF em base64 para o download via `Blob` no wasm.

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::pdf::application::ports::IPdfApi;
use crate::features::pdf::domain::{
    CustomReportForm, CustomReportPayload, PdfDownload, PortfolioPdfFilter,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: Option<T>,
    pub errors: Vec<String>,
    pub status: u16,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T, status: u16) -> Self {
        Self {
            data: Some(data),
            errors: Vec::new(),
            status,
        }
    }

    pub fn err(status: u16, errors: Vec<String>) -> Self {
        Self {
            data: None,
            errors,
            status,
        }
    }
}

fn into_result<T>(response: ApiResponse<T>) -> DomainResult<T> {
    match response.data {
        Some(data) => Ok(data),
        None => Err(api_error(response.status, response.errors)),
    }
}

fn api_error(status: u16, errors: Vec<String>) -> DomainErrors {
    if errors.is_empty() {
        DomainErrors::single(format!("HTTP {status}"))
    } else {
        errors
            .into_iter()
            .map(DomainError::external)
            .collect::<Vec<_>>()
            .into()
    }
}

fn transport_error(error: ServerFnError) -> DomainErrors {
    DomainErrors::from(vec![DomainError::external(error.to_string())])
}

#[cfg(feature = "ssr")]
mod server {
    use base64::Engine;

    use super::ApiResponse;
    use crate::features::pdf::domain::PdfDownload;

    #[derive(serde::Deserialize)]
    pub struct ErrorEnvelope {
        pub errors: Vec<String>,
    }

    pub fn url(path: &str) -> String {
        format!("{}{}", crate::shared::config::api_base_url(), path)
    }

    pub fn client() -> reqwest::Client {
        reqwest::Client::new()
    }

    fn filename_from_headers(headers: &reqwest::header::HeaderMap) -> String {
        let header = headers
            .get(reqwest::header::CONTENT_DISPOSITION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        header
            .split("filename=")
            .nth(1)
            .map(|value| value.trim().trim_matches('"').to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "report.pdf".to_string())
    }

    pub async fn decode_pdf(
        response: Result<reqwest::Response, reqwest::Error>,
    ) -> ApiResponse<PdfDownload> {
        match response {
            Err(error) => ApiResponse::err(0, vec![format!("Falha ao contatar a API: {error}")]),
            Ok(response) => {
                let status = response.status().as_u16();
                if response.status().is_success() {
                    let headers = response.headers().clone();
                    let content_type = headers
                        .get(reqwest::header::CONTENT_TYPE)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("application/pdf")
                        .to_string();
                    let filename = filename_from_headers(&headers);
                    match response.bytes().await {
                        Ok(bytes) => {
                            let bytes_base64 =
                                base64::engine::general_purpose::STANDARD.encode(&bytes);
                            ApiResponse::ok(
                                PdfDownload {
                                    filename,
                                    content_type,
                                    bytes_base64,
                                },
                                status,
                            )
                        }
                        Err(error) => ApiResponse::err(
                            status,
                            vec![format!("Falha ao ler o PDF da API: {error}")],
                        ),
                    }
                } else {
                    let errors = match response.json::<ErrorEnvelope>().await {
                        Ok(envelope) if !envelope.errors.is_empty() => envelope.errors,
                        _ => vec!["Erro inesperado da API".to_string()],
                    };
                    ApiResponse::err(status, errors)
                }
            }
        }
    }
}

#[server]
pub async fn generate_portfolio_pdf_server(
    token: String,
    status: Option<String>,
) -> Result<ApiResponse<PdfDownload>, ServerFnError> {
    let mut params: Vec<(String, String)> = Vec::new();
    if let Some(status) = status.filter(|value| !value.trim().is_empty()) {
        params.push(("status".into(), status));
    }
    let response = server::client()
        .get(server::url("/api/pdf/reports/portfolio"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode_pdf(response).await)
}

#[server]
pub async fn generate_custom_pdf_server(
    token: String,
    payload: CustomReportPayload,
) -> Result<ApiResponse<PdfDownload>, ServerFnError> {
    let response = server::client()
        .post(server::url("/api/pdf/reports/custom"))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await;
    Ok(server::decode_pdf(response).await)
}

#[derive(Clone, Default)]
pub struct HttpPdfApi;

impl HttpPdfApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IPdfApi for HttpPdfApi {
    async fn generate_portfolio(
        &self,
        token: &str,
        filter: PortfolioPdfFilter,
    ) -> DomainResult<PdfDownload> {
        generate_portfolio_pdf_server(token.to_string(), filter.status)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn generate_custom(
        &self,
        token: &str,
        form: CustomReportForm,
    ) -> DomainResult<PdfDownload> {
        generate_custom_pdf_server(token.to_string(), form.build_payload())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_response_ok_and_err_convert_to_domain_result() {
        let ok = into_result(ApiResponse::ok(
            PdfDownload {
                filename: "report.pdf".into(),
                content_type: "application/pdf".into(),
                bytes_base64: "JVBERi0=".into(),
            },
            200,
        ))
        .unwrap();
        assert_eq!(ok.filename, "report.pdf");

        let errors = into_result::<PdfDownload>(ApiResponse::err(
            400,
            vec!["erro 1".into(), "erro 2".into()],
        ))
        .unwrap_err();
        let messages: Vec<String> = errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect();
        assert_eq!(messages, vec!["erro 1", "erro 2"]);

        let empty = into_result::<PdfDownload>(ApiResponse::err(500, vec![])).unwrap_err();
        assert_eq!(empty.as_slice()[0].message(), "HTTP 500");
    }

    #[test]
    fn transport_error_keeps_message() {
        let error = transport_error(ServerFnError::new("sem rede"));
        assert!(error.as_slice()[0].message().contains("sem rede"));
    }
}
