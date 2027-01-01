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
    MediaAsset, ShowcaseDetail, ShowcaseFilter, ShowcaseForm, ShowcasePage,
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

#[cfg(not(target_arch = "wasm32"))]
fn update_payload(
    status: &str,
    demo_link: &str,
    readme_md: &str,
    details_md: &str,
    repo_link: &str,
    demo_link_label: &str,
    media: &[MediaAsset],
) -> serde_json::Value {
    let media: Vec<serde_json::Value> = media
        .iter()
        .map(|asset| {
            serde_json::json!({
                "kind": asset.kind.as_str(),
                "url": asset.url,
                "thumbnail_url": asset.thumbnail_url,
                "alt_text": asset.alt_text,
                "caption": asset.caption,
            })
        })
        .collect();
    serde_json::json!({
        "status": status,
        "demo_link": demo_link,
        "readme_md": readme_md,
        "details_md": details_md,
        "repo_link": repo_link,
        "demo_link_label": demo_link_label,
        "media": media,
    })
}

#[server]
#[allow(clippy::too_many_arguments)]
pub async fn update_showcase_entry_server(
    token: String,
    idea: u32,
    status: String,
    demo_link: String,
    readme_md: String,
    details_md: String,
    repo_link: String,
    demo_link_label: String,
    media: Vec<MediaAsset>,
) -> Result<ApiResponse<ShowcaseDetail>, ServerFnError> {
    let body = update_payload(
        &status,
        &demo_link,
        &readme_md,
        &details_md,
        &repo_link,
        &demo_link_label,
        &media,
    );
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
            form.details_md,
            form.repo_link,
            form.demo_link_label,
            form.media,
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

    #[test]
    fn update_payload_serializes_rich_fields_and_media() {
        let media = vec![
            MediaAsset::photo("/p.webp", "Foto"),
            MediaAsset::video(
                "https://cdn.example.com/v.mp4",
                "https://cdn.example.com/poster.webp",
                "Vídeo",
            ),
        ];
        let payload = update_payload(
            "Done",
            "https://demo.example.com",
            "# Why",
            "Detalhes",
            "https://github.com/acme/x",
            "Abrir demo",
            &media,
        );
        assert_eq!(payload["status"], "Done");
        assert_eq!(payload["details_md"], "Detalhes");
        assert_eq!(payload["repo_link"], "https://github.com/acme/x");
        assert_eq!(payload["demo_link_label"], "Abrir demo");
        assert_eq!(payload["media"].as_array().expect("media").len(), 2);
        assert_eq!(payload["media"][0]["kind"], "Photo");
        assert_eq!(payload["media"][0]["url"], "/p.webp");
        assert_eq!(payload["media"][1]["kind"], "Video");
        assert_eq!(
            payload["media"][1]["thumbnail_url"],
            "https://cdn.example.com/poster.webp"
        );
        assert!(payload["media"][1].get("id").is_none());
        assert!(payload["media"][1].get("position").is_none());
    }
}
