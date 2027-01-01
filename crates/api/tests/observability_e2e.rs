//! E2E dos enablers EP-004: OpenAPI/Swagger UI e observabilidade HTTP.
//!
//! Não exige Postgres (usa pool lazy e rotas que não tocam o banco).

use std::io::{self, Write};
use std::sync::{Arc, LazyLock, Mutex, Once};
use std::time::Instant;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static GLOBAL_BUFFER: LazyLock<SharedBuffer> = LazyLock::new(SharedBuffer::default);
static SUBSCRIBER_INIT: Once = Once::new();

fn global_buffer() -> &'static SharedBuffer {
    SUBSCRIBER_INIT.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_writer(GLOBAL_BUFFER.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .json()
            .with_current_span(true)
            .with_span_list(true)
            .finish();
        let _ = tracing::subscriber::set_global_default(subscriber);
    });
    &GLOBAL_BUFFER
}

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
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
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

async fn get_with_traceparent(
    app: &Router,
    uri: &str,
    traceparent: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if let Some(value) = traceparent {
        builder = builder.header("traceparent", value);
    }
    let response = app
        .clone()
        .oneshot(builder.body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn parse_json_lines(captured: &str) -> Vec<Value> {
    captured
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("valid json log line"))
        .collect()
}

fn is_valid_trace_id(value: &str) -> bool {
    value.len() == 32
        && value.bytes().all(|byte| byte.is_ascii_hexdigit())
        && value.bytes().any(|byte| byte != b'0')
}

#[derive(Clone, Default)]
struct SharedBuffer {
    data: Arc<Mutex<Vec<u8>>>,
}

impl SharedBuffer {
    fn contents(&self) -> String {
        String::from_utf8_lossy(&self.data.lock().expect("buffer lock")).into_owned()
    }

    fn clear(&self) {
        self.data.lock().expect("buffer lock").clear();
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
    let _test_guard = TEST_LOCK.lock().await;
    let _ = global_buffer();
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
    let _test_guard = TEST_LOCK.lock().await;
    let buffer = global_buffer();
    buffer.clear();
    api::telemetry::metrics::reset();
    let app = test_app();

    let incoming_traceparent = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
    let started = Instant::now();
    let (status, headers, body) =
        get_with_traceparent(&app, "/health", Some(incoming_traceparent)).await;
    let elapsed = started.elapsed();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
    assert_eq!(
        headers
            .get("x-trace-id")
            .and_then(|value| value.to_str().ok()),
        Some("4bf92f3577b34da6a3ce929d0e0e4736")
    );
    assert!(
        elapsed.as_millis() < 200,
        "health check too slow: {elapsed:?}"
    );

    let (status, headers, body) = get_with_traceparent(&app, "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
    let generated = headers
        .get("x-trace-id")
        .and_then(|value| value.to_str().ok())
        .expect("x-trace-id generated")
        .to_string();
    assert!(is_valid_trace_id(&generated), "generated={generated}");

    let (status, headers, body) =
        get_with_traceparent(&app, "/health", Some("not-a-valid-traceparent")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
    let invalid_generated = headers
        .get("x-trace-id")
        .and_then(|value| value.to_str().ok())
        .expect("x-trace-id for invalid input");
    assert!(is_valid_trace_id(invalid_generated));

    let dynamic_uri = "/api/projects/123e4567-e89b-12d3-a456-426614174000";
    let (status, headers, _) = get_with_traceparent(
        &app,
        dynamic_uri,
        Some("00-11111111111111111111111111111111-2222222222222222-01"),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        headers
            .get("x-trace-id")
            .and_then(|value| value.to_str().ok()),
        Some("11111111111111111111111111111111")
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
    assert!(metrics.contains("# TYPE http_request_duration_seconds histogram"));
    assert!(metrics.contains(
        "http_request_duration_seconds_bucket{method=\"GET\",route=\"/health\",status=\"200\",le=\"+Inf\"}"
    ));
    assert!(metrics.contains(
        "http_request_duration_seconds_sum{method=\"GET\",route=\"/health\",status=\"200\"}"
    ));
    assert!(metrics.contains(
        "http_request_duration_seconds_count{method=\"GET\",route=\"/health\",status=\"200\"}"
    ));
    assert!(metrics.contains("http_requests_in_flight{method=\"GET\",route=\"/health\"} 0"));
    let start_line = metrics
        .lines()
        .find(|line| line.starts_with("process_start_time_seconds "))
        .unwrap_or_else(|| panic!("missing process_start_time_seconds:\n{metrics}"));
    let start_value: f64 = start_line
        .split_whitespace()
        .nth(1)
        .expect("start value")
        .parse()
        .expect("start parse");
    assert!(start_value > 0.0);
    assert!(metrics.contains(&format!(
        "app_info{{service=\"portfolio-api\",version=\"{}\"}} 1",
        env!("CARGO_PKG_VERSION")
    )));

    let captured = buffer.contents();
    let lines = parse_json_lines(&captured);
    let completion = lines
        .iter()
        .find(|line| {
            line["fields"]["message"] == "http request completed"
                && line["span"]["trace_id"] == "4bf92f3577b34da6a3ce929d0e0e4736"
        })
        .unwrap_or_else(|| panic!("missing correlated completion event:\n{captured}"));
    assert_eq!(completion["fields"]["route"], "/health");
    assert_eq!(completion["fields"]["status"], 200);
    assert!(completion["fields"]["latency_ms"].is_number());
    assert_eq!(
        completion["span"]["span_id"]
            .as_str()
            .unwrap_or_default()
            .len(),
        16
    );
    let dynamic_span = lines
        .iter()
        .find(|line| {
            line["fields"]["message"] == "http request completed"
                && line["span"]["trace_id"] == "11111111111111111111111111111111"
        })
        .unwrap_or_else(|| panic!("missing dynamic route event:\n{captured}"));
    assert_eq!(dynamic_span["fields"]["route"], "/api/projects/{id}");
    assert!(!captured.contains("\"route\":\"/api/projects/123e4567-e89b-12d3-a456-426614174000\""));

    let artifact_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-artifacts");
    std::fs::create_dir_all(&artifact_dir).expect("create artifact dir");
    std::fs::write(artifact_dir.join("observability-trace.jsonl"), captured)
        .expect("write trace artifact");
}

#[tokio::test]
async fn concurrent_requests_keep_trace_context_isolated() {
    let _test_guard = TEST_LOCK.lock().await;
    let buffer = global_buffer();
    buffer.clear();
    api::telemetry::metrics::reset();
    let app = test_app();

    let trace_a = "00-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-1111111111111111-01";
    let trace_b = "00-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-2222222222222222-01";
    let (first, second) = tokio::join!(
        get_with_traceparent(&app, "/health", Some(trace_a)),
        get_with_traceparent(&app, "/health", Some(trace_b))
    );
    assert_eq!(first.0, StatusCode::OK);
    assert_eq!(second.0, StatusCode::OK);

    let captured = buffer.contents();
    let lines = parse_json_lines(&captured);
    let trace_a_events = lines
        .iter()
        .filter(|line| {
            line["fields"]["message"] == "http request completed"
                && line["span"]["trace_id"] == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        })
        .count();
    let trace_b_events = lines
        .iter()
        .filter(|line| {
            line["fields"]["message"] == "http request completed"
                && line["span"]["trace_id"] == "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        })
        .count();
    assert!(trace_a_events >= 1, "missing trace A events:\n{captured}");
    assert!(trace_b_events >= 1, "missing trace B events:\n{captured}");
    for line in &lines {
        if line["fields"]["message"] != "http request completed" {
            continue;
        }
        let trace_id = line["span"]["trace_id"].as_str().unwrap_or_default();
        assert!(
            trace_id == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                || trace_id == "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "unexpected trace id in completion event: {line}"
        );
    }
    api::telemetry::metrics::reset();
}
