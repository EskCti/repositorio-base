//! Adapter HTTP do precificador via `#[server]` (DEC-015).
//!
//! Mantém o envelope `ApiResponse<T>` para preservar `{ "errors": [...] }`
//! (RN-008) ao atravessar a fronteira server fn → browser.

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::ml_pricing::application::ports::IPricingApi;
use crate::features::ml_pricing::domain::{
    DivergenceFilter, DivergenceReport, ImportForm, ImportReport, OfferDetail, OfferFilter,
    OfferPage, OfferPayload, PricingSimulationOut, PricingSimulationPayload,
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
    use super::ApiResponse;
    use serde::de::DeserializeOwned;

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

    pub async fn decode<T>(response: Result<reqwest::Response, reqwest::Error>) -> ApiResponse<T>
    where
        T: DeserializeOwned,
    {
        match response {
            Err(error) => ApiResponse::err(0, vec![format!("Falha ao contatar a API: {error}")]),
            Ok(response) => {
                let status = response.status().as_u16();
                if response.status().is_success() {
                    match response.json::<T>().await {
                        Ok(data) => ApiResponse::ok(data, status),
                        Err(error) => ApiResponse::err(
                            status,
                            vec![format!("Resposta inválida da API: {error}")],
                        ),
                    }
                } else {
                    ApiResponse::err(status, read_errors(response).await)
                }
            }
        }
    }

    pub async fn read_errors(response: reqwest::Response) -> Vec<String> {
        match response.json::<ErrorEnvelope>().await {
            Ok(envelope) if !envelope.errors.is_empty() => envelope.errors,
            _ => vec!["Erro inesperado da API".to_string()],
        }
    }
}

#[server]
pub async fn list_offers_server(
    token: String,
    code: Option<String>,
    title: Option<String>,
    status: Option<String>,
    severity: Option<String>,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<OfferPage>, ServerFnError> {
    let mut params: Vec<(String, String)> = vec![
        ("page".into(), page.to_string()),
        ("per_page".into(), per_page.to_string()),
    ];
    if let Some(code) = code.filter(|value| !value.trim().is_empty()) {
        params.push(("code".into(), code));
    }
    if let Some(title) = title.filter(|value| !value.trim().is_empty()) {
        params.push(("title".into(), title));
    }
    if let Some(status) = status.filter(|value| !value.trim().is_empty()) {
        params.push(("status".into(), status));
    }
    if let Some(severity) = severity.filter(|value| !value.trim().is_empty()) {
        params.push(("severity".into(), severity));
    }
    let response = server::client()
        .get(server::url("/api/pricing/offers"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn get_offer_server(
    token: String,
    id: String,
) -> Result<ApiResponse<OfferDetail>, ServerFnError> {
    let response = server::client()
        .get(server::url(&format!("/api/pricing/offers/{id}")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn create_offer_server(
    token: String,
    payload: OfferPayload,
) -> Result<ApiResponse<OfferDetail>, ServerFnError> {
    let response = server::client()
        .post(server::url("/api/pricing/offers"))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn update_offer_server(
    token: String,
    id: String,
    payload: OfferPayload,
) -> Result<ApiResponse<OfferDetail>, ServerFnError> {
    let response = server::client()
        .put(server::url(&format!("/api/pricing/offers/{id}")))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn delete_offer_server(
    token: String,
    id: String,
) -> Result<ApiResponse<bool>, ServerFnError> {
    let response = server::client()
        .delete(server::url(&format!("/api/pricing/offers/{id}")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(match response {
        Err(error) => ApiResponse::err(0, vec![format!("Falha ao contatar a API: {error}")]),
        Ok(response) => {
            if response.status().is_success() {
                ApiResponse::ok(true, response.status().as_u16())
            } else {
                let status = response.status().as_u16();
                let errors = server::read_errors(response).await;
                ApiResponse::err(status, errors)
            }
        }
    })
}

#[server]
pub async fn simulate_pricing_server(
    token: String,
    payload: PricingSimulationPayload,
) -> Result<ApiResponse<PricingSimulationOut>, ServerFnError> {
    let response = server::client()
        .post(server::url("/api/pricing/simulate"))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn import_offers_server(
    token: String,
    file_name: String,
    content: String,
) -> Result<ApiResponse<ImportReport>, ServerFnError> {
    let part = reqwest::multipart::Part::bytes(content.into_bytes()).file_name(file_name);
    let form = reqwest::multipart::Form::new().part("file", part);
    let response = server::client()
        .post(server::url("/api/pricing/import"))
        .bearer_auth(token)
        .multipart(form)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn list_divergences_server(
    token: String,
    severity: Option<String>,
    kind: Option<String>,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<DivergenceReport>, ServerFnError> {
    let mut params: Vec<(String, String)> = vec![
        ("page".into(), page.to_string()),
        ("per_page".into(), per_page.to_string()),
    ];
    if let Some(severity) = severity.filter(|value| !value.trim().is_empty()) {
        params.push(("severity".into(), severity));
    }
    if let Some(kind) = kind.filter(|value| !value.trim().is_empty()) {
        params.push(("kind".into(), kind));
    }
    let response = server::client()
        .get(server::url("/api/pricing/divergences"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[derive(Clone, Default)]
pub struct HttpPricingApi;

impl HttpPricingApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IPricingApi for HttpPricingApi {
    async fn list_offers(&self, token: &str, filter: OfferFilter) -> DomainResult<OfferPage> {
        list_offers_server(
            token.to_string(),
            filter.code,
            filter.title,
            filter.status,
            filter.severity,
            filter.page,
            filter.per_page,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn get_offer(&self, token: &str, id: &str) -> DomainResult<OfferDetail> {
        get_offer_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn create_offer(&self, token: &str, payload: OfferPayload) -> DomainResult<OfferDetail> {
        create_offer_server(token.to_string(), payload)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn update_offer(
        &self,
        token: &str,
        id: &str,
        payload: OfferPayload,
    ) -> DomainResult<OfferDetail> {
        update_offer_server(token.to_string(), id.to_string(), payload)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn delete_offer(&self, token: &str, id: &str) -> DomainResult<()> {
        delete_offer_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
            .map(|_| ())
    }

    async fn simulate(
        &self,
        token: &str,
        payload: PricingSimulationPayload,
    ) -> DomainResult<PricingSimulationOut> {
        simulate_pricing_server(token.to_string(), payload)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn import(&self, token: &str, form: ImportForm) -> DomainResult<ImportReport> {
        import_offers_server(token.to_string(), form.file_name, form.content)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn list_divergences(
        &self,
        token: &str,
        filter: DivergenceFilter,
    ) -> DomainResult<DivergenceReport> {
        list_divergences_server(
            token.to_string(),
            filter.severity,
            filter.kind,
            filter.page,
            filter.per_page,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }
}
