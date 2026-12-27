use std::sync::Arc;
use std::time::Duration;

use rand::Rng;
use reqwest::{Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use shared_kernel::{DomainError, DomainErrors};
use thiserror::Error;

use crate::features::identity::domain::ports::{SessionInvalidatorPort, TokenProvider};

pub const DEFAULT_BASE_URL: &str = "http://localhost:4000";
const DEFAULT_TIMEOUT_SECONDS: u64 = 10;

/// URL base configurada em tempo de compilação via `DUX_API_BASE_URL`.
pub fn configured_base_url() -> String {
    option_env!("DUX_API_BASE_URL")
        .unwrap_or(DEFAULT_BASE_URL)
        .trim_end_matches('/')
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApiError {
    #[error("network error: {0}")]
    Network(String),
    #[error("request timeout")]
    Timeout,
    #[error("invalid response")]
    Parse,
    #[error("unauthorized")]
    Unauthorized(Vec<String>),
    #[error("external error")]
    External(Vec<String>),
}

impl From<ApiError> for DomainErrors {
    fn from(error: ApiError) -> Self {
        let messages = match error {
            ApiError::Network(message) => vec![format!("Falha de conexão: {message}")],
            ApiError::Timeout => vec!["Tempo de resposta esgotado. Tente novamente.".into()],
            ApiError::Parse => vec!["Resposta inválida da API.".into()],
            ApiError::Unauthorized(errors) | ApiError::External(errors) => errors,
        };
        DomainErrors::from(
            messages
                .into_iter()
                .map(DomainError::new)
                .collect::<Vec<_>>(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub base_delay: Duration,
    pub jitter: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 2,
            base_delay: Duration::from_millis(200),
            jitter: true,
        }
    }
}

impl RetryPolicy {
    /// Retry rápido e sem jitter para testes.
    pub fn fast() -> Self {
        Self {
            max_retries: 2,
            base_delay: Duration::ZERO,
            jitter: false,
        }
    }

    pub fn none() -> Self {
        Self {
            max_retries: 0,
            base_delay: Duration::ZERO,
            jitter: false,
        }
    }

    fn delay_for_attempt(&self, attempt: u32) -> Duration {
        if self.base_delay.is_zero() {
            return Duration::ZERO;
        }
        let factor = 1u32
            .checked_shl(attempt.saturating_sub(1))
            .unwrap_or(u32::MAX);
        let base = self.base_delay.saturating_mul(factor);
        if !self.jitter {
            return base;
        }
        let max_jitter_ms = (base.as_millis() / 4).max(1) as u64;
        let jitter_ms = rand::thread_rng().gen_range(0..=max_jitter_ms);
        base + Duration::from_millis(jitter_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    None,
    Bearer,
}

struct HttpOutcome {
    status: StatusCode,
    body: String,
    authenticated: bool,
}

#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
    http: Client,
    token_provider: Option<Arc<dyn TokenProvider>>,
    session_invalidator: Option<Arc<dyn SessionInvalidatorPort>>,
    retry_policy: RetryPolicy,
}

impl ApiClient {
    pub fn new(
        base_url: impl Into<String>,
        token_provider: Option<Arc<dyn TokenProvider>>,
        session_invalidator: Option<Arc<dyn SessionInvalidatorPort>>,
        retry_policy: RetryPolicy,
    ) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECONDS))
            .build()
            .expect("http client");
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http,
            token_provider,
            session_invalidator,
            retry_policy,
        }
    }

    pub fn from_env(
        token_provider: Option<Arc<dyn TokenProvider>>,
        session_invalidator: Option<Arc<dyn SessionInvalidatorPort>>,
    ) -> Self {
        Self::new(
            configured_base_url(),
            token_provider,
            session_invalidator,
            RetryPolicy::default(),
        )
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn get_public<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.get_public_query(path, &[]).await
    }

    pub async fn get_public_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ApiError> {
        self.request(Method::GET, path, query, None, AuthMode::None)
            .await
    }

    pub async fn get_authenticated<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.request(Method::GET, path, &[], None, AuthMode::Bearer)
            .await
    }

    pub async fn get_authenticated_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ApiError> {
        self.request(Method::GET, path, query, None, AuthMode::Bearer)
            .await
    }

    pub async fn post_public<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let body = serialize_body(body)?;
        self.request(Method::POST, path, &[], Some(body), AuthMode::None)
            .await
    }

    pub async fn post_authenticated<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let body = serialize_body(body)?;
        self.request(Method::POST, path, &[], Some(body), AuthMode::Bearer)
            .await
    }

    pub async fn put_authenticated<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let body = serialize_body(body)?;
        self.request(Method::PUT, path, &[], Some(body), AuthMode::Bearer)
            .await
    }

    pub async fn post_authenticated_no_content(&self, path: &str) -> Result<(), ApiError> {
        self.execute_with_retry(&Method::POST, path, &[], None, AuthMode::Bearer)
            .await
            .map(|_| ())
    }

    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
        mode: AuthMode,
    ) -> Result<T, ApiError> {
        let outcome = self
            .execute_with_retry(&method, path, query, body.as_ref(), mode)
            .await?;
        serde_json::from_str::<T>(&outcome.body).map_err(|_| ApiError::Parse)
    }

    async fn execute_with_retry(
        &self,
        method: &Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
        mode: AuthMode,
    ) -> Result<HttpOutcome, ApiError> {
        let max_attempts = if *method == Method::GET {
            self.retry_policy.max_retries.saturating_add(1)
        } else {
            1
        };
        let mut attempt = 0u32;

        loop {
            attempt += 1;
            match self.send_once(method, path, query, body, mode).await {
                Ok(outcome) => {
                    let retryable = *method == Method::GET
                        && outcome.status.is_server_error()
                        && attempt < max_attempts;
                    if retryable {
                        self.sleep_before_retry(attempt).await;
                        continue;
                    }
                    return self.finish(outcome);
                }
                Err(error) => {
                    let retryable = *method == Method::GET
                        && matches!(error, ApiError::Timeout | ApiError::Network(_))
                        && attempt < max_attempts;
                    if retryable {
                        self.sleep_before_retry(attempt).await;
                        continue;
                    }
                    return Err(error);
                }
            }
        }
    }

    async fn sleep_before_retry(&self, attempt: u32) {
        let delay = self.retry_policy.delay_for_attempt(attempt);
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
    }

    async fn send_once(
        &self,
        method: &Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
        mode: AuthMode,
    ) -> Result<HttpOutcome, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.http.request(method.clone(), &url);
        if !query.is_empty() {
            request = request.query(query);
        }

        let mut authenticated = false;
        if mode == AuthMode::Bearer {
            if let Some(token) = self.token_provider.as_ref().and_then(|p| p.token()) {
                request = request.bearer_auth(token);
                authenticated = true;
            }
        }
        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await.map_err(map_reqwest_error)?;
        let status = response.status();
        let body = response.text().await.map_err(map_reqwest_error)?;
        Ok(HttpOutcome {
            status,
            body,
            authenticated,
        })
    }

    fn finish(&self, outcome: HttpOutcome) -> Result<HttpOutcome, ApiError> {
        if outcome.status.is_success() {
            return Ok(outcome);
        }

        let errors = parse_error_body(&outcome.body)
            .unwrap_or_else(|| vec![format!("HTTP {}", outcome.status.as_u16())]);

        if outcome.status == StatusCode::UNAUTHORIZED {
            if outcome.authenticated {
                if let Some(invalidator) = &self.session_invalidator {
                    invalidator.invalidate();
                }
            }
            return Err(ApiError::Unauthorized(errors));
        }

        Err(ApiError::External(errors))
    }
}

fn serialize_body<B: Serialize + ?Sized>(body: &B) -> Result<Value, ApiError> {
    serde_json::to_value(body).map_err(|_| ApiError::Parse)
}

fn parse_error_body(body: &str) -> Option<Vec<String>> {
    let value = serde_json::from_str::<Value>(body).ok()?;
    let errors: Vec<String> = value
        .get("errors")?
        .as_array()?
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect();
    if errors.is_empty() {
        None
    } else {
        Some(errors)
    }
}

fn map_reqwest_error(error: reqwest::Error) -> ApiError {
    if error.is_timeout() {
        ApiError::Timeout
    } else {
        ApiError::Network(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use axum::http::{HeaderMap, StatusCode as AxumStatus};
    use axum::response::IntoResponse;
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use serde_json::json;

    struct TokenSpy(String);

    impl TokenProvider for TokenSpy {
        fn token(&self) -> Option<String> {
            Some(self.0.clone())
        }
    }

    struct InvalidatorSpy {
        called: AtomicBool,
    }

    impl InvalidatorSpy {
        fn new() -> Self {
            Self {
                called: AtomicBool::new(false),
            }
        }

        fn was_called(&self) -> bool {
            self.called.load(Ordering::SeqCst)
        }
    }

    impl SessionInvalidatorPort for InvalidatorSpy {
        fn invalidate(&self) {
            self.called.store(true, Ordering::SeqCst);
        }
    }

    struct StubState {
        retry_attempts: AtomicUsize,
        plain_attempts: AtomicUsize,
    }

    async fn spawn_stub() -> String {
        let state = Arc::new(StubState {
            retry_attempts: AtomicUsize::new(0),
            plain_attempts: AtomicUsize::new(0),
        });
        let retry_state = state.clone();
        let plain_state = state.clone();
        let app = Router::new()
            .route(
                "/login",
                post(|| async {
                    (
                        AxumStatus::UNAUTHORIZED,
                        Json(json!({ "errors": ["invalid credentials"] })),
                    )
                }),
            )
            .route(
                "/me",
                get(|headers: HeaderMap| async move {
                    if headers.get("authorization").and_then(|v| v.to_str().ok())
                        == Some("Bearer token-123")
                    {
                        (
                            AxumStatus::OK,
                            Json(json!({
                                "id": "u1",
                                "name": "Ana",
                                "email": "ana@example.com",
                                "role": "Member",
                                "status": "Active",
                                "created_at": "2026-01-01T00:00:00Z"
                            })),
                        )
                            .into_response()
                    } else {
                        (
                            AxumStatus::UNAUTHORIZED,
                            Json(json!({ "errors": ["unauthorized"] })),
                        )
                            .into_response()
                    }
                }),
            )
            .route("/logout", post(|| async { AxumStatus::NO_CONTENT }))
            .route("/text", get(|| async { "plain text" }))
            .route(
                "/public",
                get(|headers: HeaderMap| async move {
                    let has_auth = headers.contains_key("authorization");
                    Json(json!({ "auth": has_auth }))
                }),
            )
            .route(
                "/retry",
                get(move || {
                    let state = retry_state.clone();
                    async move {
                        let attempt = state.retry_attempts.fetch_add(1, Ordering::SeqCst);
                        if attempt == 0 {
                            (AxumStatus::SERVICE_UNAVAILABLE, "down").into_response()
                        } else {
                            (AxumStatus::OK, Json(json!({ "ok": true }))).into_response()
                        }
                    }
                }),
            )
            .route(
                "/plain",
                get(move || {
                    let state = plain_state.clone();
                    async move {
                        state.plain_attempts.fetch_add(1, Ordering::SeqCst);
                        (AxumStatus::INTERNAL_SERVER_ERROR, "boom").into_response()
                    }
                }),
            )
            .route(
                "/bad",
                get(|| async {
                    (
                        AxumStatus::BAD_REQUEST,
                        Json(json!({ "errors": ["a", "b"] })),
                    )
                }),
            );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind stub");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{addr}")
    }

    fn authenticated_client(
        base_url: &str,
        token: Option<&str>,
        invalidator: Option<Arc<InvalidatorSpy>>,
    ) -> ApiClient {
        let token_provider =
            token.map(|value| Arc::new(TokenSpy(value.into())) as Arc<dyn TokenProvider>);
        let session_invalidator = invalidator.map(|value| value as Arc<dyn SessionInvalidatorPort>);
        ApiClient::new(
            base_url,
            token_provider,
            session_invalidator,
            RetryPolicy::fast(),
        )
    }

    #[test]
    fn parse_error_body_and_fallbacks() {
        assert_eq!(
            parse_error_body(r#"{"errors":["a","b"]}"#),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(parse_error_body(r#"{"errors":[]}"#), None);
        assert_eq!(parse_error_body("not-json"), None);
        assert_eq!(parse_error_body(r#"{"other":1}"#), None);
    }

    #[test]
    fn retry_delay_is_exponential_without_jitter_and_zero_when_fast() {
        let policy = RetryPolicy {
            max_retries: 2,
            base_delay: Duration::from_millis(10),
            jitter: false,
        };
        assert_eq!(policy.delay_for_attempt(1), Duration::from_millis(10));
        assert_eq!(policy.delay_for_attempt(2), Duration::from_millis(20));
        assert_eq!(policy.delay_for_attempt(3), Duration::from_millis(40));
        assert_eq!(RetryPolicy::fast().delay_for_attempt(1), Duration::ZERO);
        assert_eq!(RetryPolicy::none().max_retries, 0);
    }

    #[test]
    fn retry_delay_with_jitter_stays_within_bounds() {
        let policy = RetryPolicy {
            max_retries: 2,
            base_delay: Duration::from_millis(8),
            jitter: true,
        };
        let delay = policy.delay_for_attempt(1);
        assert!(delay >= Duration::from_millis(8));
        assert!(delay <= Duration::from_millis(10));
    }

    #[test]
    fn api_error_converts_to_domain_errors_preserving_list() {
        let errors: DomainErrors =
            ApiError::Unauthorized(vec!["invalid credentials".into()]).into();
        assert_eq!(errors.as_slice()[0].message(), "invalid credentials");

        let network: DomainErrors = ApiError::Network("offline".into()).into();
        assert!(network.as_slice()[0].message().contains("offline"));
        let timeout: DomainErrors = ApiError::Timeout.into();
        assert!(timeout.as_slice()[0].message().contains("Tempo"));
        let parse: DomainErrors = ApiError::Parse.into();
        assert!(parse.as_slice()[0].message().contains("Resposta"));
        let external: DomainErrors = ApiError::External(vec!["e1".into(), "e2".into()]).into();
        assert_eq!(external.as_slice().len(), 2);
    }

    #[test]
    fn configured_base_url_has_no_trailing_slash() {
        assert!(!configured_base_url().ends_with('/'));
        let client = ApiClient::new("http://example.test/", None, None, RetryPolicy::fast());
        assert_eq!(client.base_url(), "http://example.test");
    }

    #[tokio::test]
    async fn login_401_preserves_errors_without_invalidating() {
        let base = spawn_stub().await;
        let invalidator = Arc::new(InvalidatorSpy::new());
        let client = authenticated_client(&base, Some("token-123"), Some(invalidator.clone()));

        let result: Result<Value, ApiError> = client
            .post_public("/login", &json!({"email":"a@b.com","password":"x"}))
            .await;
        assert_eq!(
            result.unwrap_err(),
            ApiError::Unauthorized(vec!["invalid credentials".into()])
        );
        assert!(!invalidator.was_called());
    }

    #[tokio::test]
    async fn authenticated_401_invalidates_session() {
        let base = spawn_stub().await;
        let invalidator = Arc::new(InvalidatorSpy::new());
        let client = authenticated_client(&base, Some("wrong"), Some(invalidator.clone()));

        let result: Result<Value, ApiError> = client.get_authenticated("/me").await;
        assert_eq!(
            result.unwrap_err(),
            ApiError::Unauthorized(vec!["unauthorized".into()])
        );
        assert!(invalidator.was_called());
    }

    #[tokio::test]
    async fn public_request_never_attaches_bearer_token() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, Some("token-123"), None);

        let public: Value = client.get_public("/public").await.unwrap();
        assert_eq!(public["auth"], false);

        let authenticated: Value = client.get_authenticated("/public").await.unwrap();
        assert_eq!(authenticated["auth"], true);
    }

    #[tokio::test]
    async fn logout_204_is_ok_without_body_parse() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, Some("token-123"), None);
        client
            .post_authenticated_no_content("/logout")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn get_retries_503_and_succeeds() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, None, None);
        let value: Value = client.get_public("/retry").await.unwrap();
        assert_eq!(value["ok"], true);
    }

    #[tokio::test]
    async fn get_returns_external_errors_without_retry_on_400() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, None, None);
        let result: Result<Value, ApiError> = client.get_public("/bad").await;
        assert_eq!(
            result.unwrap_err(),
            ApiError::External(vec!["a".into(), "b".into()])
        );
    }

    #[tokio::test]
    async fn get_falls_back_to_http_status_after_retries() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, None, None);
        let result: Result<Value, ApiError> = client.get_public("/plain").await;
        assert_eq!(
            result.unwrap_err(),
            ApiError::External(vec!["HTTP 500".into()])
        );
    }

    #[tokio::test]
    async fn parse_error_is_returned_for_invalid_json_success() {
        let base = spawn_stub().await;
        let client = authenticated_client(&base, None, None);
        let result: Result<Value, ApiError> = client.get_public("/text").await;
        assert_eq!(result.unwrap_err(), ApiError::Parse);
    }
}
