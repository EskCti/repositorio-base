//! Adapter HTTP do Catalog via `#[server]` (DEC-015).
//!
//! Mantém o envelope `ApiResponse<T>` para preservar `{ "errors": [...] }`
//! (RN-008) ao atravessar a fronteira server fn → browser.

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::catalog::application::ports::ICatalogApi;
use crate::features::catalog::domain::{
    HealthDashboard, Project, ProjectEditForm, ProjectFilter, ProjectForm, ProjectPage, Team,
    TeamForm, TeamSummary, Technology, TechnologyForm,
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

/// Membro enviado na criação de equipe.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemberInput {
    pub name: String,
    pub email: String,
    pub role: String,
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
pub async fn list_projects_server(
    token: String,
    status: Option<String>,
    team: Option<String>,
    tech: Option<String>,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<ProjectPage>, ServerFnError> {
    let mut params: Vec<(String, String)> = vec![
        ("page".into(), page.to_string()),
        ("per_page".into(), per_page.to_string()),
    ];
    for (key, value) in [("status", status), ("team", team), ("tech", tech)] {
        if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
            params.push((key.into(), value));
        }
    }
    let response = server::client()
        .get(server::url("/api/projects"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
#[allow(clippy::too_many_arguments)]
pub async fn create_project_server(
    token: String,
    name: String,
    description: String,
    start: String,
    end: String,
    owner_id: String,
    team_ids: Vec<String>,
    tech_ids: Vec<String>,
) -> Result<ApiResponse<Project>, ServerFnError> {
    let opt = |value: String| {
        if value.trim().is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::Value::String(value)
        }
    };
    let body = serde_json::json!({
        "name": name,
        "description": opt(description),
        "start": opt(start),
        "end": opt(end),
        "owner_id": owner_id,
        "team_ids": team_ids,
        "tech_ids": tech_ids,
    });
    let response = server::client()
        .post(server::url("/api/projects"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
#[allow(clippy::too_many_arguments)]
pub async fn update_project_server(
    token: String,
    id: String,
    name: String,
    description: String,
    start: String,
    end: String,
    status: String,
) -> Result<ApiResponse<Project>, ServerFnError> {
    let opt = |value: String| {
        if value.trim().is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::Value::String(value)
        }
    };
    let body = serde_json::json!({
        "name": name,
        "description": description,
        "start": opt(start),
        "end": opt(end),
        "status": opt(status),
    });
    let response = server::client()
        .put(server::url(&format!("/api/projects/{id}")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn archive_project_server(
    token: String,
    id: String,
) -> Result<ApiResponse<Project>, ServerFnError> {
    let response = server::client()
        .post(server::url(&format!("/api/projects/{id}/archive")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn list_teams_server(
    token: String,
) -> Result<ApiResponse<Vec<TeamSummary>>, ServerFnError> {
    let response = server::client()
        .get(server::url("/api/teams"))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn get_team_server(
    token: String,
    id: String,
) -> Result<ApiResponse<Team>, ServerFnError> {
    let response = server::client()
        .get(server::url(&format!("/api/teams/{id}")))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn create_team_server(
    token: String,
    name: String,
    members: Vec<MemberInput>,
) -> Result<ApiResponse<Team>, ServerFnError> {
    let body = serde_json::json!({ "name": name, "members": members });
    let response = server::client()
        .post(server::url("/api/teams"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn update_team_server(
    token: String,
    id: String,
    name: String,
) -> Result<ApiResponse<Team>, ServerFnError> {
    let body = serde_json::json!({ "name": name });
    let response = server::client()
        .put(server::url(&format!("/api/teams/{id}")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn list_technologies_server(
    token: String,
) -> Result<ApiResponse<Vec<Technology>>, ServerFnError> {
    let response = server::client()
        .get(server::url("/api/technologies"))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn create_technology_server(
    token: String,
    tag: String,
    category: Option<String>,
) -> Result<ApiResponse<Technology>, ServerFnError> {
    let body = serde_json::json!({ "tag": tag, "category": category });
    let response = server::client()
        .post(server::url("/api/technologies"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn dashboard_server(
    token: String,
) -> Result<ApiResponse<HealthDashboard>, ServerFnError> {
    let response = server::client()
        .get(server::url("/api/health-dashboard"))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[derive(Clone, Default)]
pub struct HttpCatalogApi;

impl HttpCatalogApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ICatalogApi for HttpCatalogApi {
    async fn list_projects(&self, token: &str, filter: ProjectFilter) -> DomainResult<ProjectPage> {
        list_projects_server(
            token.to_string(),
            filter.status,
            filter.team,
            filter.tech,
            filter.page,
            filter.per_page,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn create_project(&self, token: &str, form: ProjectForm) -> DomainResult<Project> {
        create_project_server(
            token.to_string(),
            form.name,
            form.description,
            form.start,
            form.end,
            form.owner_id,
            form.team_ids,
            form.tech_ids,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn update_project(
        &self,
        token: &str,
        id: &str,
        form: ProjectEditForm,
    ) -> DomainResult<Project> {
        update_project_server(
            token.to_string(),
            id.to_string(),
            form.name,
            form.description,
            form.start,
            form.end,
            form.status,
        )
        .await
        .map_err(transport_error)
        .and_then(into_result)
    }

    async fn archive_project(&self, token: &str, id: &str) -> DomainResult<Project> {
        archive_project_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn list_teams(&self, token: &str) -> DomainResult<Vec<TeamSummary>> {
        list_teams_server(token.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn get_team(&self, token: &str, id: &str) -> DomainResult<Team> {
        get_team_server(token.to_string(), id.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn create_team(&self, token: &str, form: TeamForm) -> DomainResult<Team> {
        let members = form
            .members
            .into_iter()
            .map(|member| MemberInput {
                name: member.name,
                email: member.email,
                role: member.role,
            })
            .collect();
        create_team_server(token.to_string(), form.name, members)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn update_team(&self, token: &str, id: &str, name: &str) -> DomainResult<Team> {
        update_team_server(token.to_string(), id.to_string(), name.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn list_technologies(&self, token: &str) -> DomainResult<Vec<Technology>> {
        list_technologies_server(token.to_string())
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn create_technology(
        &self,
        token: &str,
        form: TechnologyForm,
    ) -> DomainResult<Technology> {
        let category = if form.category.trim().is_empty() {
            None
        } else {
            Some(form.category)
        };
        create_technology_server(token.to_string(), form.tag, category)
            .await
            .map_err(transport_error)
            .and_then(into_result)
    }

    async fn dashboard(&self, token: &str) -> DomainResult<HealthDashboard> {
        dashboard_server(token.to_string())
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
            .map(|e| e.message().to_string())
            .collect();
        assert_eq!(messages, vec!["e1", "e2"]);
    }

    #[test]
    fn empty_errors_fall_back_to_status() {
        let errors = api_error(500, Vec::new());
        assert_eq!(errors.as_slice()[0].message(), "HTTP 500");
    }
}
