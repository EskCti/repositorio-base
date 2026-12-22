//! Adapter HTTP de Feature Flags via `#[server]` (DEC-015).
//!
//! Mantém o envelope `ApiResponse<T>` para preservar `{ "errors": [...] }`
//! (RN-008) ao atravessar a fronteira server fn → browser.

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::flags::application::ports::IFlagsApi;
use crate::features::flags::domain::{
    CreateFlagForm, FeatureFlag, FeatureFlagPage, FlagAuditPage, FlagEvaluation, FlagFilter,
    UpdateFlagForm,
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
pub async fn list_flags_server(
    token: String,
    environment: Option<String>,
    status: Option<String>,
    q: Option<String>,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<FeatureFlagPage>, ServerFnError> {
    let mut params: Vec<(String, String)> = vec![
        ("page".into(), page.to_string()),
        ("per_page".into(), per_page.to_string()),
    ];
    if let Some(environment) = environment.filter(|value| !value.trim().is_empty()) {
        params.push(("environment".into(), environment));
    }
    if let Some(status) = status.filter(|value| !value.trim().is_empty()) {
        params.push(("status".into(), status));
    }
    if let Some(q) = q.filter(|value| !value.trim().is_empty()) {
        params.push(("q".into(), q));
    }
    let response = server::client()
        .get(server::url("/api/flags"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn get_flag_server(
    token: String,
    id: String,
) -> Result<ApiResponse<FeatureFlag>, ServerFnError> {
    let response = server::client()
        .get(server::url(&format!("/api/flags/{id}")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateFlagRequest {
    pub key: String,
    pub environment: String,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub rollout_percentage: i64,
    pub target_subjects: Vec<String>,
}

#[server]
pub async fn create_flag_server(
    token: String,
    form: CreateFlagRequest,
) -> Result<ApiResponse<FeatureFlag>, ServerFnError> {
    let payload = serde_json::json!({
        "key": form.key,
        "environment": form.environment,
        "name": form.name,
        "description": form.description,
        "enabled": form.enabled,
        "rollout_percentage": form.rollout_percentage,
        "target_subjects": form.target_subjects,
    });
    let response = server::client()
        .post(server::url("/api/flags"))
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn update_flag_server(
    token: String,
    id: String,
    name: Option<String>,
    description: Option<String>,
    enabled: Option<bool>,
    rollout_percentage: Option<i64>,
    target_subjects: Option<Vec<String>>,
) -> Result<ApiResponse<FeatureFlag>, ServerFnError> {
    let mut payload = serde_json::Map::new();
    if let Some(name) = name {
        payload.insert("name".into(), serde_json::Value::String(name));
    }
    if let Some(description) = description {
        payload.insert("description".into(), serde_json::Value::String(description));
    }
    if let Some(enabled) = enabled {
        payload.insert("enabled".into(), serde_json::Value::Bool(enabled));
    }
    if let Some(rollout_percentage) = rollout_percentage {
        payload.insert(
            "rollout_percentage".into(),
            serde_json::Value::from(rollout_percentage),
        );
    }
    if let Some(target_subjects) = target_subjects {
        payload.insert("target_subjects".into(), serde_json::json!(target_subjects));
    }
    let response = server::client()
        .put(server::url(&format!("/api/flags/{id}")))
        .bearer_auth(token)
        .json(&serde_json::Value::Object(payload))
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn archive_flag_server(
    token: String,
    id: String,
) -> Result<ApiResponse<FeatureFlag>, ServerFnError> {
    let response = server::client()
        .post(server::url(&format!("/api/flags/{id}/archive")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn list_flag_history_server(
    token: String,
    id: String,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<FlagAuditPage>, ServerFnError> {
    let params = [
        ("page".to_string(), page.to_string()),
        ("per_page".to_string(), per_page.to_string()),
    ];
    let response = server::client()
        .get(server::url(&format!("/api/flags/{id}/history")))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn evaluate_flag_server(
    token: String,
    environment: String,
    key: String,
    subject: Option<String>,
) -> Result<ApiResponse<FlagEvaluation>, ServerFnError> {
    let mut params: Vec<(String, String)> = Vec::new();
    if let Some(subject) = subject.filter(|value| !value.trim().is_empty()) {
        params.push(("subject".into(), subject));
    }
    let response = server::client()
        .get(server::url(&format!(
            "/api/flags/evaluate/{environment}/{key}"
        )))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[derive(Clone, Default)]
pub struct HttpFlagsApi;

impl HttpFlagsApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IFlagsApi for HttpFlagsApi {
    async fn list(&self, token: &str, filter: FlagFilter) -> DomainResult<FeatureFlagPage> {
        list_flags_server(
            token.to_string(),
            filter.environment,
            filter.status,
            filter.q,
            filter.page,
            filter.per_page,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn get(&self, token: &str, id: &str) -> DomainResult<FeatureFlag> {
        get_flag_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn create(&self, token: &str, form: CreateFlagForm) -> DomainResult<FeatureFlag> {
        create_flag_server(
            token.to_string(),
            CreateFlagRequest {
                key: form.key,
                environment: form.environment,
                name: form.name,
                description: form.description,
                enabled: form.enabled,
                rollout_percentage: form.rollout_percentage,
                target_subjects: form.target_subjects,
            },
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn update(
        &self,
        token: &str,
        id: &str,
        form: UpdateFlagForm,
    ) -> DomainResult<FeatureFlag> {
        update_flag_server(
            token.to_string(),
            id.to_string(),
            form.name,
            form.description,
            form.enabled,
            form.rollout_percentage,
            form.target_subjects,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn archive(&self, token: &str, id: &str) -> DomainResult<FeatureFlag> {
        archive_flag_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn history(
        &self,
        token: &str,
        id: &str,
        page: u32,
        per_page: u32,
    ) -> DomainResult<FlagAuditPage> {
        list_flag_history_server(token.to_string(), id.to_string(), page, per_page)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn evaluate(
        &self,
        token: &str,
        environment: &str,
        key: &str,
        subject: Option<String>,
    ) -> DomainResult<FlagEvaluation> {
        evaluate_flag_server(
            token.to_string(),
            environment.to_string(),
            key.to_string(),
            subject,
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

        let err: ApiResponse<u8> = ApiResponse::err(409, vec!["a".into(), "b".into()]);
        assert!(err.data.is_none());
        assert_eq!(err.status, 409);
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

        let empty: ApiResponse<u8> = ApiResponse::err(500, vec![]);
        assert_eq!(
            into_result(empty).unwrap_err().as_slice()[0].message(),
            "HTTP 500"
        );

        let success: ApiResponse<u8> = ApiResponse::ok(9, 200);
        assert_eq!(into_result(success).unwrap(), 9);
    }
}
