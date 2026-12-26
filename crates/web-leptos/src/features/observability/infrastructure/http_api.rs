//! Adapter HTTP do painel de observabilidade via `#[server]` (EP-105).
//!
//! Consulta `/health` e `/metrics` (endpoints públicos da API) e preserva o
//! envelope `ApiResponse<T>` com a lista completa de erros (RN-008).

use async_trait::async_trait;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::features::observability::application::ports::IObservabilityApi;
use crate::features::observability::domain::ObservabilityRaw;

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
    use crate::features::observability::domain::ObservabilityRaw;

    #[derive(serde::Deserialize)]
    pub struct ErrorEnvelope {
        pub errors: Vec<String>,
    }

    pub fn parse_health_body(body: &str) -> Result<String, String> {
        let value: serde_json::Value =
            serde_json::from_str(body).map_err(|_| "Resposta inválida de /health".to_string())?;
        value
            .get("status")
            .and_then(|status| status.as_str())
            .map(str::trim)
            .filter(|status| !status.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "Resposta inválida de /health".to_string())
    }

    pub fn error_messages(status: u16, body: &str, endpoint: &str) -> Vec<String> {
        if let Ok(envelope) = serde_json::from_str::<ErrorEnvelope>(body) {
            if !envelope.errors.is_empty() {
                return envelope.errors;
            }
        }
        vec![format!("HTTP {status} ao consultar {endpoint}")]
    }

    async fn fetch_text(
        client: &reqwest::Client,
        url: String,
        endpoint: &str,
    ) -> Result<String, (u16, Vec<String>)> {
        let response = client.get(url).send().await.map_err(|error| {
            (
                0,
                vec![format!("Falha ao contatar a API ({endpoint}): {error}")],
            )
        })?;
        let status = response.status().as_u16();
        let body = response
            .text()
            .await
            .map_err(|error| (status, vec![format!("Falha ao ler {endpoint}: {error}")]))?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err((status, error_messages(status, &body, endpoint)))
        }
    }

    pub async fn fetch_raw(base_url: &str) -> ApiResponse<ObservabilityRaw> {
        let client = reqwest::Client::new();
        let base = base_url.trim_end_matches('/');
        let health_result = fetch_text(&client, format!("{base}/health"), "/health").await;
        let metrics_result = fetch_text(&client, format!("{base}/metrics"), "/metrics").await;
        match (health_result, metrics_result) {
            (Ok(health_body), Ok(metrics_text)) => match parse_health_body(&health_body) {
                Ok(health_status) => ApiResponse::ok(
                    ObservabilityRaw {
                        health_status,
                        metrics_text,
                    },
                    200,
                ),
                Err(message) => ApiResponse::err(200, vec![message]),
            },
            (Err((status, errors)), Ok(_)) => ApiResponse::err(status, errors),
            (Ok(_), Err((status, errors))) => ApiResponse::err(status, errors),
            (Err((health_status, mut health_errors)), Err((metrics_status, metrics_errors))) => {
                health_errors.extend(metrics_errors);
                let status = if health_status != 0 {
                    health_status
                } else {
                    metrics_status
                };
                ApiResponse::err(status, health_errors)
            }
        }
    }
}

#[server]
pub async fn fetch_observability_server() -> Result<ApiResponse<ObservabilityRaw>, ServerFnError> {
    Ok(server::fetch_raw(&crate::shared::config::api_base_url()).await)
}

#[derive(Clone, Default)]
pub struct HttpObservabilityApi;

impl HttpObservabilityApi {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl IObservabilityApi for HttpObservabilityApi {
    async fn fetch_raw(&self) -> DomainResult<ObservabilityRaw> {
        fetch_observability_server()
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
            ObservabilityRaw {
                health_status: "ok".into(),
                metrics_text: "m 1".into(),
            },
            200,
        ))
        .unwrap();
        assert_eq!(ok.health_status, "ok");
        assert_eq!(ok.metrics_text, "m 1");

        let errors = into_result::<ObservabilityRaw>(ApiResponse::err(
            500,
            vec!["erro 1".into(), "erro 2".into()],
        ))
        .unwrap_err();
        let messages: Vec<String> = errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect();
        assert_eq!(messages, vec!["erro 1", "erro 2"]);

        let empty = into_result::<ObservabilityRaw>(ApiResponse::err(503, vec![])).unwrap_err();
        assert_eq!(empty.as_slice()[0].message(), "HTTP 503");
    }

    #[cfg(feature = "ssr")]
    mod server_tests {
        use super::super::server;
        use axum::http::StatusCode;
        use axum::routing::get;
        use axum::Router;

        async fn spawn_server(app: Router) -> (String, tokio::task::JoinHandle<()>) {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind");
            let addr = listener.local_addr().expect("addr");
            let handle = tokio::spawn(async move {
                let _ = axum::serve(listener, app).await;
            });
            (format!("http://{addr}"), handle)
        }

        #[test]
        fn health_and_error_parsers_are_strict_and_collect_messages() {
            assert_eq!(
                server::parse_health_body(r#"{"status":"ok"}"#).unwrap(),
                "ok"
            );
            assert!(server::parse_health_body(r#"{"status":"  "}"#).is_err());
            assert!(server::parse_health_body("not json").is_err());

            assert_eq!(
                server::error_messages(400, r#"{"errors":["a","b"]}"#, "/x"),
                vec!["a", "b"]
            );
            assert_eq!(
                server::error_messages(502, "gateway down", "/metrics"),
                vec!["HTTP 502 ao consultar /metrics"]
            );
        }

        #[tokio::test]
        async fn fetch_raw_reads_health_and_metrics() {
            let app = Router::new()
                .route("/health", get(|| async { r#"{"status":"ok"}"# }))
                .route(
                    "/metrics",
                    get(|| async { "http_requests_total{route=\"/health\",status=\"200\"} 1\n" }),
                );
            let (base, handle) = spawn_server(app).await;
            let response = server::fetch_raw(&base).await;
            handle.abort();
            let data = response.data.expect("data");
            assert_eq!(data.health_status, "ok");
            assert!(data.metrics_text.contains("http_requests_total"));
            assert!(response.errors.is_empty());
        }

        #[tokio::test]
        async fn fetch_raw_collects_errors_from_both_endpoints() {
            let app = Router::new()
                .route(
                    "/health",
                    get(|| async {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            r#"{"errors":["health fail"]}"#,
                        )
                    }),
                )
                .route(
                    "/metrics",
                    get(|| async { (StatusCode::BAD_GATEWAY, "metrics fail") }),
                );
            let (base, handle) = spawn_server(app).await;
            let response = server::fetch_raw(&base).await;
            handle.abort();
            assert!(response.data.is_none());
            assert_eq!(response.status, 500);
            assert_eq!(
                response.errors,
                vec!["health fail", "HTTP 502 ao consultar /metrics"]
            );
        }

        #[tokio::test]
        async fn fetch_raw_reports_invalid_health_body() {
            let app = Router::new()
                .route("/health", get(|| async { "not-json" }))
                .route("/metrics", get(|| async { "m 1" }));
            let (base, handle) = spawn_server(app).await;
            let response = server::fetch_raw(&base).await;
            handle.abort();
            assert!(response.data.is_none());
            assert_eq!(response.errors, vec!["Resposta inválida de /health"]);
        }
    }
}
