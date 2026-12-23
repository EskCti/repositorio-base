//! Registry de métricas HTTP e middleware de coleta Prometheus (PEND-005).

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{MatchedPath, Request};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct MetricKey {
    method: String,
    route: String,
    status: u16,
}

#[derive(Debug, Default, Clone, PartialEq)]
struct MetricValue {
    requests: u64,
    duration_seconds_sum: f64,
}

/// Registry em memória dos contadores HTTP por método/rota/status.
#[derive(Debug, Default)]
pub struct MetricsRegistry {
    counters: Mutex<BTreeMap<MetricKey, MetricValue>>,
    bulk_jobs: Mutex<BTreeMap<String, u64>>,
    bulk_rows: Mutex<BTreeMap<String, u64>>,
    flag_evaluations: Mutex<BTreeMap<String, u64>>,
    flag_changes: Mutex<BTreeMap<String, u64>>,
    pdf_documents: Mutex<BTreeMap<(String, String), u64>>,
    pdf_bytes: Mutex<BTreeMap<String, u64>>,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_bulk_job(&self, status: &str) {
        let mut guard = self
            .bulk_jobs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(status.to_string()).or_default() += 1;
    }

    pub fn record_bulk_rows(&self, success: u64, error: u64) {
        let mut guard = self
            .bulk_rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry("success".to_string()).or_default() += success;
        *guard.entry("error".to_string()).or_default() += error;
    }

    pub fn record_flag_evaluation(&self, result: &str) {
        let mut guard = self
            .flag_evaluations
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(result.to_string()).or_default() += 1;
    }

    pub fn record_flag_change(&self, action: &str) {
        let mut guard = self
            .flag_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(action.to_string()).or_default() += 1;
    }

    pub fn record_pdf_document(&self, template: &str, status: &str) {
        let mut guard = self
            .pdf_documents
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard
            .entry((template.to_string(), status.to_string()))
            .or_default() += 1;
    }

    pub fn record_pdf_bytes(&self, template: &str, bytes: u64) {
        let mut guard = self
            .pdf_bytes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(template.to_string()).or_default() += bytes;
    }

    pub fn record(&self, method: &str, route: &str, status: u16, duration: Duration) {
        let mut guard = self
            .counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let key = MetricKey {
            method: method.to_string(),
            route: route.to_string(),
            status,
        };
        let entry = guard.entry(key).or_default();
        entry.requests += 1;
        entry.duration_seconds_sum += duration.as_secs_f64();
    }

    pub fn render(&self) -> String {
        let guard = self
            .counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let mut output = String::new();
        output.push_str(
            "# HELP http_requests_total Total HTTP requests by method, route and status.\n",
        );
        output.push_str("# TYPE http_requests_total counter\n");
        for (key, value) in guard.iter() {
            output.push_str(&format!(
                "http_requests_total{{method=\"{}\",route=\"{}\",status=\"{}\"}} {}\n",
                escape_label(&key.method),
                escape_label(&key.route),
                key.status,
                value.requests
            ));
        }
        output.push_str("# HELP http_request_duration_seconds HTTP request duration in seconds by method, route and status.\n");
        output.push_str("# TYPE http_request_duration_seconds summary\n");
        for (key, value) in guard.iter() {
            let labels = format!(
                "method=\"{}\",route=\"{}\",status=\"{}\"",
                escape_label(&key.method),
                escape_label(&key.route),
                key.status
            );
            output.push_str(&format!(
                "http_request_duration_seconds_sum{{{labels}}} {:.6}\n",
                value.duration_seconds_sum
            ));
            output.push_str(&format!(
                "http_request_duration_seconds_count{{{labels}}} {}\n",
                value.requests
            ));
        }
        drop(guard);

        let bulk_jobs = self
            .bulk_jobs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str("# HELP bulk_jobs_total Total bulk jobs by final status.\n");
        output.push_str("# TYPE bulk_jobs_total counter\n");
        for (status, count) in bulk_jobs.iter() {
            output.push_str(&format!(
                "bulk_jobs_total{{status=\"{}\"}} {}\n",
                escape_label(status),
                count
            ));
        }
        drop(bulk_jobs);

        let bulk_rows = self
            .bulk_rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str("# HELP bulk_rows_processed_total Total bulk rows processed by result.\n");
        output.push_str("# TYPE bulk_rows_processed_total counter\n");
        for (result, count) in bulk_rows.iter() {
            output.push_str(&format!(
                "bulk_rows_processed_total{{result=\"{}\"}} {}\n",
                escape_label(result),
                count
            ));
        }
        drop(bulk_rows);

        let flag_evaluations = self
            .flag_evaluations
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP feature_flag_evaluations_total Total feature flag evaluations by result.\n",
        );
        output.push_str("# TYPE feature_flag_evaluations_total counter\n");
        for (result, count) in flag_evaluations.iter() {
            output.push_str(&format!(
                "feature_flag_evaluations_total{{result=\"{}\"}} {}\n",
                escape_label(result),
                count
            ));
        }
        drop(flag_evaluations);

        let flag_changes = self
            .flag_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP feature_flags_changes_total Total feature flag mutations by action.\n",
        );
        output.push_str("# TYPE feature_flags_changes_total counter\n");
        for (action, count) in flag_changes.iter() {
            output.push_str(&format!(
                "feature_flags_changes_total{{action=\"{}\"}} {}\n",
                escape_label(action),
                count
            ));
        }
        drop(flag_changes);

        let pdf_documents = self
            .pdf_documents
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP pdf_documents_generated_total Total PDF documents generated by template and status.\n",
        );
        output.push_str("# TYPE pdf_documents_generated_total counter\n");
        for ((template, status), count) in pdf_documents.iter() {
            output.push_str(&format!(
                "pdf_documents_generated_total{{template=\"{}\",status=\"{}\"}} {}\n",
                escape_label(template),
                escape_label(status),
                count
            ));
        }
        drop(pdf_documents);

        let pdf_bytes = self
            .pdf_bytes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output
            .push_str("# HELP pdf_bytes_generated_total Total PDF bytes generated by template.\n");
        output.push_str("# TYPE pdf_bytes_generated_total counter\n");
        for (template, bytes) in pdf_bytes.iter() {
            output.push_str(&format!(
                "pdf_bytes_generated_total{{template=\"{}\"}} {}\n",
                escape_label(template),
                bytes
            ));
        }
        drop(pdf_bytes);
        output
    }

    pub fn reset(&self) {
        self.counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.bulk_jobs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.bulk_rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.flag_evaluations
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.flag_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.pdf_documents
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.pdf_bytes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
    }
}

fn escape_label(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

static REGISTRY: LazyLock<MetricsRegistry> = LazyLock::new(MetricsRegistry::new);

/// Registry global usado pelo middleware e pelo handler `/metrics`.
pub fn global() -> &'static MetricsRegistry {
    &REGISTRY
}

pub fn record(method: &str, route: &str, status: u16, duration: Duration) {
    REGISTRY.record(method, route, status, duration);
}

pub fn render() -> String {
    REGISTRY.render()
}

/// Incrementa `bulk_jobs_total` para o status final informado.
pub fn record_bulk_job(status: &str) {
    REGISTRY.record_bulk_job(status);
}

/// Incrementa `bulk_rows_processed_total` para linhas válidas e inválidas.
pub fn record_bulk_rows(success: i64, error: i64) {
    REGISTRY.record_bulk_rows(success.max(0) as u64, error.max(0) as u64);
}

/// Incrementa `feature_flag_evaluations_total` para o resultado da avaliação.
pub fn record_flag_evaluation(result: &str) {
    REGISTRY.record_flag_evaluation(result);
}

/// Incrementa `feature_flags_changes_total` para a ação de mutação.
pub fn record_flag_change(action: &str) {
    REGISTRY.record_flag_change(action);
}

/// Incrementa `pdf_documents_generated_total` para template e status.
pub fn record_pdf_document(template: &str, status: &str) {
    REGISTRY.record_pdf_document(template, status);
}

/// Soma `bytes` em `pdf_bytes_generated_total` para o template.
pub fn record_pdf_bytes(template: &str, bytes: u64) {
    REGISTRY.record_pdf_bytes(template, bytes);
}

/// Limpa os contadores globais (isola testes).
pub fn reset() {
    REGISTRY.reset();
}

/// Middleware que mede e contabiliza 100% das requisições por rota/status.
pub async fn track_metrics(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|path| path.as_str().to_string())
        .unwrap_or_else(|| "unmatched".to_string());
    let started = Instant::now();
    let response = next.run(req).await;
    let latency = started.elapsed();
    let status = response.status().as_u16();

    record(method.as_str(), &route, status, latency);
    tracing::info!(
        %method,
        route = %route,
        status,
        latency_ms = latency.as_secs_f64() * 1000.0,
        "http request completed"
    );

    response
}

/// Handler público `GET /metrics` em formato Prometheus.
pub async fn metrics_handler() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        render(),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_and_render_prometheus_text() {
        let registry = MetricsRegistry::new();
        registry.reset();
        registry.record("GET", "/health", 200, Duration::from_millis(10));
        registry.record("GET", "/health", 200, Duration::from_millis(20));
        registry.record("GET", "/missing", 404, Duration::from_millis(5));

        let output = registry.render();
        assert!(output.contains("# TYPE http_requests_total counter"));
        assert!(output
            .contains("http_requests_total{method=\"GET\",route=\"/health\",status=\"200\"} 2"));
        assert!(output
            .contains("http_requests_total{method=\"GET\",route=\"/missing\",status=\"404\"} 1"));
        assert!(output.contains(
            "http_request_duration_seconds_count{method=\"GET\",route=\"/health\",status=\"200\"} 2"
        ));
        assert!(output.contains(
            "http_request_duration_seconds_sum{method=\"GET\",route=\"/health\",status=\"200\"} 0.030000"
        ));

        registry.reset();
        let empty = registry.render();
        assert!(!empty.contains("http_requests_total{"));
    }

    #[test]
    fn bulk_metrics_record_render_and_reset() {
        let registry = MetricsRegistry::new();
        registry.record_bulk_job("Completed");
        registry.record_bulk_job("Completed");
        registry.record_bulk_job("CompletedWithErrors");
        registry.record_bulk_job("Failed");
        registry.record_bulk_rows(5, 2);
        registry.record_bulk_rows(1, 0);

        let output = registry.render();
        assert!(output.contains("# TYPE bulk_jobs_total counter"));
        assert!(output.contains("# TYPE bulk_rows_processed_total counter"));
        assert!(output.contains("bulk_jobs_total{status=\"Completed\"} 2"));
        assert!(output.contains("bulk_jobs_total{status=\"CompletedWithErrors\"} 1"));
        assert!(output.contains("bulk_jobs_total{status=\"Failed\"} 1"));
        assert!(output.contains("bulk_rows_processed_total{result=\"success\"} 6"));
        assert!(output.contains("bulk_rows_processed_total{result=\"error\"} 2"));

        registry.reset();
        let empty = registry.render();
        assert!(!empty.contains("bulk_jobs_total{"));
        assert!(!empty.contains("bulk_rows_processed_total{"));
    }

    #[test]
    fn global_bulk_metrics_round_trip() {
        reset();
        record_bulk_job("Completed");
        record_bulk_rows(3, 1);
        let output = render();
        assert!(output.contains("bulk_jobs_total{status=\"Completed\"} 1"));
        assert!(output.contains("bulk_rows_processed_total{result=\"success\"} 3"));
        assert!(output.contains("bulk_rows_processed_total{result=\"error\"} 1"));
        reset();
    }

    #[test]
    fn flag_metrics_record_render_and_reset() {
        let registry = MetricsRegistry::new();
        registry.record_flag_evaluation("enabled");
        registry.record_flag_evaluation("enabled");
        registry.record_flag_evaluation("disabled");
        registry.record_flag_change("created");
        registry.record_flag_change("updated");
        registry.record_flag_change("archived");
        registry.record_flag_change("updated");

        let output = registry.render();
        assert!(output.contains("# TYPE feature_flag_evaluations_total counter"));
        assert!(output.contains("# TYPE feature_flags_changes_total counter"));
        assert!(output.contains("feature_flag_evaluations_total{result=\"enabled\"} 2"));
        assert!(output.contains("feature_flag_evaluations_total{result=\"disabled\"} 1"));
        assert!(output.contains("feature_flags_changes_total{action=\"created\"} 1"));
        assert!(output.contains("feature_flags_changes_total{action=\"updated\"} 2"));
        assert!(output.contains("feature_flags_changes_total{action=\"archived\"} 1"));

        registry.reset();
        let empty = registry.render();
        assert!(!empty.contains("feature_flag_evaluations_total{"));
        assert!(!empty.contains("feature_flags_changes_total{"));
    }

    #[test]
    fn global_flag_metrics_round_trip() {
        reset();
        record_flag_evaluation("enabled");
        record_flag_change("created");
        let output = render();
        assert!(output.contains("feature_flag_evaluations_total{result=\"enabled\"}"));
        assert!(output.contains("feature_flags_changes_total{action=\"created\"}"));
        reset();
    }

    #[test]
    fn escape_label_handles_quotes_backslash_and_newline() {
        let escaped = escape_label("a\"b\\c\nd");
        assert_eq!(escaped, "a\\\"b\\\\c\\nd");
    }

    #[test]
    fn global_registry_round_trip() {
        reset();
        record("POST", "/api/test", 201, Duration::from_millis(1));
        let output = render();
        assert!(output
            .contains("http_requests_total{method=\"POST\",route=\"/api/test\",status=\"201\"} 1"));
        reset();
        assert!(!render().contains("/api/test"));
    }
    #[tokio::test]
    async fn middleware_records_matched_and_unmatched_routes() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use axum::middleware;
        use axum::routing::get;
        use axum::Router;
        use tower::ServiceExt;

        reset();
        let app = Router::new()
            .route("/ping", get(|| async { "pong" }))
            .layer(middleware::from_fn(track_metrics));

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/ping")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/nope")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let output = render();
        assert!(
            output.contains("http_requests_total{method=\"GET\",route=\"/ping\",status=\"200\"} 1")
        );
        assert!(
            output.contains("route=\"/nope\"") || output.contains("route=\"unmatched\""),
            "unexpected output:\n{output}"
        );
        reset();
    }

    #[tokio::test]
    async fn metrics_handler_returns_prometheus_text() {
        reset();
        record("GET", "/health", 200, Duration::from_millis(1));
        let response = metrics_handler().await;
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string();
        assert!(content_type.starts_with("text/plain"));
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8_lossy(&bytes);
        assert!(
            body.contains("http_requests_total{method=\"GET\",route=\"/health\",status=\"200\"} 1")
        );
        reset();
    }
    #[test]
    fn record_pdf_metrics_and_render() {
        let registry = MetricsRegistry::new();
        registry.reset();
        registry.record_pdf_document("portfolio", "completed");
        registry.record_pdf_document("portfolio", "completed");
        registry.record_pdf_document("custom", "failed");
        registry.record_pdf_bytes("portfolio", 1024);
        registry.record_pdf_bytes("portfolio", 512);
        registry.record_pdf_bytes("custom", 0);

        let output = registry.render();
        assert!(output.contains(
            "pdf_documents_generated_total{template=\"portfolio\",status=\"completed\"} 2"
        ));
        assert!(output
            .contains("pdf_documents_generated_total{template=\"custom\",status=\"failed\"} 1"));
        assert!(output.contains("pdf_bytes_generated_total{template=\"portfolio\"} 1536"));
        assert!(output.contains("pdf_bytes_generated_total{template=\"custom\"} 0"));

        registry.reset();
        let cleared = registry.render();
        assert!(!cleared.contains("pdf_documents_generated_total{"));
        assert!(!cleared.contains("pdf_bytes_generated_total{"));
    }
}
