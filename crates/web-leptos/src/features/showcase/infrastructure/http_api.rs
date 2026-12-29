//! Adapter HTTP do Showcase via `#[server]` (DEC-015).
//!
//! Mantém o envelope `ApiResponse<T>` para preservar `{ "errors": [...] }`
//! (RN-008) ao atravessar a fronteira server fn → browser.

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::showcase::application::ports::IShowcaseApi;
use crate::features::showcase::domain::{
    ShowcaseDetail, ShowcaseFilter, ShowcaseForm, ShowcasePage,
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

    async fn read_errors(response: reqwest::Response) -> Vec<String> {
        match response.json::<ErrorEnvelope>().await {
            Ok(envelope) if !envelope.errors.is_empty() => envelope.errors,
            _ => vec!["Erro inesperado da API".to_string()],
        }
    }
}

#[server]
pub async fn list_showcase_server(
    release: Option<String>,
    status: Option<String>,
    track: Option<String>,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<ShowcasePage>, ServerFnError> {
    let mut params: Vec<(String, String)> = vec![
        ("page".into(), page.to_string()),
        ("per_page".into(), per_page.to_string()),
    ];
    for (key, value) in [("release", release), ("status", status), ("track", track)] {
        if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
            params.push((key.into(), value));
        }
    }
    let response = server::client()
        .get(server::url("/api/showcase"))
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn get_showcase_entry_server(
    idea: u32,
) -> Result<ApiResponse<ShowcaseDetail>, ServerFnError> {
    let response = server::client()
        .get(server::url(&format!("/api/showcase/{idea}")))
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn update_showcase_entry_server(
    token: String,
    idea: u32,
    status: String,
    demo_link: String,
    readme_md: String,
) -> Result<ApiResponse<ShowcaseDetail>, ServerFnError> {
    let body = serde_json::json!({
        "status": status,
        "demo_link": demo_link,
        "readme_md": readme_md,
    });
    let response = server::client()
        .put(server::url(&format!("/api/showcase/{idea}")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[derive(Clone, Default)]
pub struct HttpShowcaseApi;

impl HttpShowcaseApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IShowcaseApi for HttpShowcaseApi {
    async fn list(&self, filter: ShowcaseFilter) -> DomainResult<ShowcasePage> {
        list_showcase_server(
            filter.release,
            filter.status,
            filter.track,
            filter.page,
            filter.per_page,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn get_entry(&self, idea: u32) -> DomainResult<ShowcaseDetail> {
        get_showcase_entry_server(idea)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn update_entry(
        &self,
        token: &str,
        idea: u32,
        form: ShowcaseForm,
    ) -> DomainResult<ShowcaseDetail> {
        update_showcase_entry_server(
            token.to_string(),
            idea,
            form.status,
            form.demo_link,
            form.readme_md,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_response_helpers() {
        let ok: ApiResponse<u8> = ApiResponse::ok(1, 200);
        assert_eq!(ok.data, Some(1));
        assert!(ok.errors.is_empty());

        let err: ApiResponse<u8> = ApiResponse::err(400, vec!["a".into(), "b".into()]);
        assert!(err.data.is_none());
        assert_eq!(err.status, 400);
    }

    #[test]
    fn into_result_preserves_full_error_list() {
        let response: ApiResponse<u8> = ApiResponse::err(400, vec!["e1".into(), "e2".into()]);
        let errors = into_result(response).unwrap_err();
        let messages: Vec<String> = errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect();
        assert_eq!(messages, vec!["e1", "e2"]);
    }

    #[test]
    fn empty_errors_fall_back_to_status() {
        let errors = api_error(500, Vec::new());
        assert_eq!(errors.as_slice()[0].message(), "HTTP 500");
    }
}
