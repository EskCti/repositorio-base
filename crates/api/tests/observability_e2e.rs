//! E2E dos enablers EP-004: OpenAPI/Swagger UI e observabilidade HTTP.
//!
//! Não exige Postgres (usa pool lazy e rotas que não tocam o banco).

use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

fn test_app() -> Router {
    let db =
        sqlx::PgPool::connect_lazy("postgres://postgres:postgres@localhost:5432/portfolio_base")
            .expect("lazy pool");
    api::router(api::AppState {
        db,
        auth: api::config::AuthConfig {
            jwt_secret: "test-secret".into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
    })
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, String, String) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    (
        status,
        content_type,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String, String) {
    send(
        app,
        Request::builder()
            .method(Method::GET)
            .uri(uri)
            .body(Body::empty())
            .expect("request"),
    )
    .await
}

#[derive(Clone, Default)]
struct SharedBuffer {
    data: Arc<Mutex<Vec<u8>>>,
}

impl SharedBuffer {
    fn contents(&self) -> String {
        String::from_utf8_lossy(&self.data.lock().expect("buffer lock")).into_owned()
    }
}

struct SharedWriter {
    data: Arc<Mutex<Vec<u8>>>,
}

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.data
            .lock()
            .map_err(|_| io::Error::other("poisoned buffer"))?
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for SharedBuffer {
    type Writer = SharedWriter;

    fn make_writer(&'a self) -> Self::Writer {
        SharedWriter {
            data: Arc::clone(&self.data),
        }
    }
}

#[tokio::test]
async fn openapi_docs_available_without_token() {
    let app = test_app();

    let (status, content_type, html) = get(&app, "/docs").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        content_type.contains("text/html"),
        "content-type: {content_type}"
    );
    assert!(html.contains("swagger"), "docs html missing swagger ui");
    assert!(
        html.contains("/docs/"),
        "docs html must rewrite relative assets"
    );

    let (status, _, initializer) = get(&app, "/docs/swagger-initializer.js").await;
    assert_eq!(status, StatusCode::OK);
    assert!(initializer.contains("/api-docs/openapi.json"));

    let (status, content_type, body) = get(&app, "/api-docs/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.contains("application/json"));
    let doc: Value = serde_json::from_str(&body).expect("openapi json");
    let paths = doc["paths"].as_object().expect("paths");
    for expected in [
        "/api/auth/login",
        "/api/projects",
        "/api/teams",
        "/api/health-dashboard",
        "/api/showcase",
        "/api/showcase/{idea}",
    ] {
        assert!(paths.contains_key(expected), "missing {expected}");
    }
    assert_eq!(
        doc["components"]["securitySchemes"]["bearer_auth"]["scheme"],
        "bearer"
    );
    assert_eq!(
        doc["components"]["securitySchemes"]["bearer_auth"]["bearerFormat"],
        "JWT"
    );
}

#[tokio::test]
async fn health_metrics_and_trace_artifacts_work() {
    api::telemetry::metrics::reset();
    let app = test_app();

    let buffer = SharedBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .json()
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);

    let started = Instant::now();
    let (status, _, body) = get(&app, "/health").await;
    let elapsed = started.elapsed();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
    assert!(
        elapsed.as_millis() < 200,
        "health check too slow: {elapsed:?}"
    );

    let (status, _, docs_html) = get(&app, "/docs").await;
    assert_eq!(status, StatusCode::OK);
    assert!(docs_html.contains("swagger"));

    let (status, _, _) = get(&app, "/does-not-exist").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, content_type, metrics) = get(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        content_type.starts_with("text/plain"),
        "metrics content-type: {content_type}"
    );
    assert!(metrics.contains("# TYPE http_requests_total counter"));
    for labels in [
        "method=\"GET\",route=\"/health\",status=\"200\"",
        "method=\"GET\",route=\"/docs\",status=\"200\"",
    ] {
        let prefix = format!("http_requests_total{{{labels}}} ");
        let line = metrics
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("missing counter {labels}:\n{metrics}"));
        let count: u64 = line[prefix.len()..].trim().parse().expect("counter value");
        assert!(count >= 1, "expected counter {labels} >= 1");
    }
    assert!(
        metrics.contains("route=\"/does-not-exist\"") || metrics.contains("route=\"unmatched\""),
        "missing unmatched route counter:\n{metrics}"
    );
    assert!(metrics.contains("http_request_duration_seconds_count"));

    drop(guard);
    let captured = buffer.contents();
    assert!(
        captured.contains("http request completed"),
        "missing trace event:\n{captured}"
    );
    assert!(
        captured.contains("\"route\":\"/health\""),
        "missing route span/event"
    );

    let artifact_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-artifacts");
    std::fs::create_dir_all(&artifact_dir).expect("create artifact dir");
    std::fs::write(artifact_dir.join("observability-trace.jsonl"), captured)
        .expect("write trace artifact");
}
