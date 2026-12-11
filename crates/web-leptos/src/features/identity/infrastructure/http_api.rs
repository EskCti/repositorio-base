//! Adaptadores HTTP (`IAuthApi`/`IUserApi`/`IProfileApi`) via `#[server]`.
//!
//! Cada server fn devolve um envelope serializável (`ApiResponse<T>`) que
//! carrega **ou** o dado **ou** a lista completa de erros + status. Isso
//! preserva `{ "errors": [...] }` (RN-008) mesmo atravessando a fronteira
//! server fn → browser (o `ServerFnError` padrão só carrega uma string).

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::identity::application::ports::{IAuthApi, IProfileApi, IUserApi};
use crate::features::identity::domain::{
    ApiError, AuthSession, ChangePasswordForm, LoginForm, ProfileForm, Role, UserForm, UserPage,
    UserStatus, UserSummary,
};

// ---------------------------------------------------------------------------
// DTOs de transporte (espelho do backend)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserOutDto {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthTokenDto {
    pub token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserOutDto,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserPageDto {
    pub items: Vec<UserOutDto>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

/// Envelope serializável que atravessa a fronteira da server fn.
///
/// `data = Some(..)` em sucesso; `errors` + `status` em falha de API. Nunca
/// descarta mensagens (RN-008).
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

impl UserOutDto {
    pub fn into_summary(self) -> UserSummary {
        UserSummary {
            id: self.id,
            name: self.name,
            email: self.email,
            role: Role::parse(&self.role),
            status: UserStatus::parse(&self.status),
        }
    }
}

impl AuthTokenDto {
    pub fn into_session(self) -> AuthSession {
        AuthSession::new(
            self.token,
            self.user.id,
            self.user.name,
            Role::parse(&self.user.role),
        )
    }
}

impl From<UserPageDto> for UserPage {
    fn from(dto: UserPageDto) -> Self {
        Self {
            items: dto
                .items
                .into_iter()
                .map(UserOutDto::into_summary)
                .collect(),
            page: dto.page,
            per_page: dto.per_page,
            total: dto.total,
        }
    }
}

// ---------------------------------------------------------------------------
// Utilitários de erro (sempre preservando a lista completa)
// ---------------------------------------------------------------------------

fn api_error(status: u16, errors: Vec<String>) -> DomainErrors {
    ApiError::new(status, errors).into_domain_errors()
}

fn transport_error(error: ServerFnError) -> DomainErrors {
    DomainErrors::from(vec![DomainError::external(error.to_string())])
}

// ---------------------------------------------------------------------------
// Server support (reqwest) — compilado apenas no SSR
// ---------------------------------------------------------------------------

#[cfg(feature = "ssr")]
mod server {
    use super::ApiResponse;
    use serde::de::DeserializeOwned;

    /// Envelope de erro do backend (`{ "errors": [...] }`).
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

    /// Converte a resposta HTTP (ou falha de transporte) em `ApiResponse<T>`.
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

    /// Variante para respostas `204 No Content` (ex.: logout).
    pub async fn decode_no_content(
        response: Result<reqwest::Response, reqwest::Error>,
    ) -> ApiResponse<bool> {
        match response {
            Err(error) => ApiResponse::err(0, vec![format!("Falha ao contatar a API: {error}")]),
            Ok(response) => {
                let status = response.status().as_u16();
                if response.status().is_success() {
                    ApiResponse::ok(true, status)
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

// ---------------------------------------------------------------------------
// Server functions
// ---------------------------------------------------------------------------

#[server]
pub async fn login_server(
    email: String,
    password: String,
) -> Result<ApiResponse<AuthTokenDto>, ServerFnError> {
    let body = serde_json::json!({ "email": email, "password": password });
    let response = server::client()
        .post(server::url("/api/auth/login"))
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn logout_server() -> Result<ApiResponse<bool>, ServerFnError> {
    let response = server::client()
        .post(server::url("/api/auth/logout"))
        .send()
        .await;
    Ok(server::decode_no_content(response).await)
}

#[server]
pub async fn list_users_server(
    token: String,
    page: u32,
    per_page: u32,
) -> Result<ApiResponse<UserPageDto>, ServerFnError> {
    let params = [
        ("page", page.to_string()),
        ("per_page", per_page.to_string()),
    ];
    let response = server::client()
        .get(server::url("/api/users"))
        .bearer_auth(token)
        .query(&params)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn create_user_server(
    token: String,
    name: String,
    email: String,
    password: String,
    role: String,
) -> Result<ApiResponse<UserOutDto>, ServerFnError> {
    let body = serde_json::json!({
        "name": name,
        "email": email,
        "password": password,
        "role": role,
    });
    let response = server::client()
        .post(server::url("/api/users"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn assign_role_server(
    token: String,
    user_id: String,
    role: String,
) -> Result<ApiResponse<UserOutDto>, ServerFnError> {
    let body = serde_json::json!({ "role": role });
    let response = server::client()
        .put(server::url(&format!("/api/users/{user_id}/role")))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn get_profile_server(token: String) -> Result<ApiResponse<UserOutDto>, ServerFnError> {
    let response = server::client()
        .get(server::url("/api/me"))
        .bearer_auth(token)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn update_profile_server(
    token: String,
    name: String,
    email: String,
) -> Result<ApiResponse<UserOutDto>, ServerFnError> {
    let body = serde_json::json!({ "name": name, "email": email });
    let response = server::client()
        .put(server::url("/api/me"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

#[server]
pub async fn change_password_server(
    token: String,
    current_password: String,
    new_password: String,
) -> Result<ApiResponse<UserOutDto>, ServerFnError> {
    let body = serde_json::json!({
        "current_password": current_password,
        "new_password": new_password,
    });
    let response = server::client()
        .put(server::url("/api/me/password"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await;
    Ok(server::decode(response).await)
}

// ---------------------------------------------------------------------------
// Adapters (implementações das portas)
// ---------------------------------------------------------------------------

/// Adapter de `IAuthApi`.
#[derive(Clone, Default)]
pub struct HttpAuthApi;

impl HttpAuthApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IAuthApi for HttpAuthApi {
    async fn login(&self, form: LoginForm) -> DomainResult<AuthSession> {
        match login_server(form.email, form.password).await {
            Ok(response) => match response.data {
                Some(token) => Ok(token.into_session()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }

    async fn logout(&self, _token: &str) -> DomainResult<()> {
        match logout_server().await {
            Ok(response) => match response.data {
                Some(_) => Ok(()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }
}

/// Adapter de `IUserApi`.
#[derive(Clone, Default)]
pub struct HttpUserApi;

impl HttpUserApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IUserApi for HttpUserApi {
    async fn list(&self, token: &str, page: u32, per_page: u32) -> DomainResult<UserPage> {
        match list_users_server(token.to_string(), page, per_page).await {
            Ok(response) => match response.data {
                Some(page) => Ok(page.into()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }

    async fn create(&self, token: &str, form: UserForm) -> DomainResult<UserSummary> {
        match create_user_server(
            token.to_string(),
            form.name,
            form.email,
            form.password,
            form.role,
        )
        .await
        {
            Ok(response) => match response.data {
                Some(user) => Ok(user.into_summary()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }

    async fn assign_role(
        &self,
        token: &str,
        user_id: &str,
        role: Role,
    ) -> DomainResult<UserSummary> {
        match assign_role_server(
            token.to_string(),
            user_id.to_string(),
            role.as_str().to_string(),
        )
        .await
        {
            Ok(response) => match response.data {
                Some(user) => Ok(user.into_summary()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }
}

/// Adapter de `IProfileApi`.
#[derive(Clone, Default)]
pub struct HttpProfileApi;

impl HttpProfileApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IProfileApi for HttpProfileApi {
    async fn load(&self, token: &str) -> DomainResult<UserSummary> {
        match get_profile_server(token.to_string()).await {
            Ok(response) => match response.data {
                Some(user) => Ok(user.into_summary()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }

    async fn update(&self, token: &str, form: ProfileForm) -> DomainResult<UserSummary> {
        match update_profile_server(token.to_string(), form.name, form.email).await {
            Ok(response) => match response.data {
                Some(user) => Ok(user.into_summary()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }

    async fn change_password(&self, token: &str, form: ChangePasswordForm) -> DomainResult<()> {
        match change_password_server(token.to_string(), form.current_password, form.new_password)
            .await
        {
            Ok(response) => match response.data {
                Some(_) => Ok(()),
                None => Err(api_error(response.status, response.errors)),
            },
            Err(error) => Err(transport_error(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto(role: &str, status: &str) -> UserOutDto {
        UserOutDto {
            id: "u-1".into(),
            name: "Ana".into(),
            email: "ana@example.com".into(),
            role: role.into(),
            status: status.into(),
            created_at: String::new(),
        }
    }

    #[test]
    fn user_dto_maps_role_and_status() {
        let summary = dto("Admin", "Inactive").into_summary();
        assert_eq!(summary.role, Role::Admin);
        assert_eq!(summary.status, UserStatus::Inactive);
        assert_eq!(summary.id, "u-1");
    }

    #[test]
    fn auth_token_maps_to_session() {
        let token = AuthTokenDto {
            token: "jwt".into(),
            token_type: "Bearer".into(),
            expires_in: 3600,
            user: dto("Admin", "Active"),
        };
        let session = token.into_session();
        assert_eq!(session.token, "jwt");
        assert_eq!(session.user_id, "u-1");
        assert_eq!(session.name, "Ana");
        assert!(session.is_admin());
    }

    #[test]
    fn user_page_dto_maps_items() {
        let page = UserPageDto {
            items: vec![dto("Member", "Active")],
            page: 1,
            per_page: 20,
            total: 1,
        };
        let summary: UserPage = page.into();
        assert_eq!(summary.items.len(), 1);
        assert_eq!(summary.items[0].role, Role::Member);
        assert_eq!(summary.total, 1);
    }

    #[test]
    fn api_response_helpers() {
        let ok: ApiResponse<u8> = ApiResponse::ok(7, 200);
        assert_eq!(ok.data, Some(7));
        assert!(ok.errors.is_empty());

        let err: ApiResponse<u8> = ApiResponse::err(422, vec!["a".into(), "b".into()]);
        assert!(err.data.is_none());
        assert_eq!(err.status, 422);
        assert_eq!(err.errors.len(), 2);
    }

    #[test]
    fn api_error_preserves_full_list_through_domain_errors() {
        let errors = api_error(400, vec!["e1".into(), "e2".into()]);
        let messages: Vec<String> = errors
            .into_iter()
            .map(|e| e.message().to_string())
            .collect();
        assert_eq!(messages, vec!["e1", "e2"]);
    }

    #[test]
    fn transport_error_is_single_message() {
        let errors = transport_error(ServerFnError::new("offline"));
        assert_eq!(errors.as_slice().len(), 1);
    }
}
