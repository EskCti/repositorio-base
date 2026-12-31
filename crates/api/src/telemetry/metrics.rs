//! Registry de métricas HTTP e middleware de coleta Prometheus (PEND-005 / EP-105).

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::extract::{MatchedPath, Request};
use axum::http::{header, HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use opentelemetry::trace::{SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState};
use opentelemetry::Context as OtelContext;
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::telemetry::trace_context::{self, TraceContext};

/// Buckets default de latência HTTP em segundos.
pub const DEFAULT_LATENCY_BUCKETS: [f64; 11] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];
const DEFAULT_SERVICE_NAME: &str = "portfolio-api";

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
    bucket_counts: Vec<u64>,
}

/// Registry em memória dos contadores/histograma HTTP por método/rota/status.
#[derive(Debug)]
pub struct MetricsRegistry {
    counters: Mutex<BTreeMap<MetricKey, MetricValue>>,
    in_flight: Mutex<BTreeMap<(String, String), u64>>,
    buckets: RwLock<Vec<f64>>,
    service_name: RwLock<String>,
    started_at_seconds: f64,
    bulk_jobs: Mutex<BTreeMap<String, u64>>,
    bulk_rows: Mutex<BTreeMap<String, u64>>,
    flag_evaluations: Mutex<BTreeMap<String, u64>>,
    flag_changes: Mutex<BTreeMap<String, u64>>,
    pdf_documents: Mutex<BTreeMap<(String, String), u64>>,
    pdf_bytes: Mutex<BTreeMap<String, u64>>,
    pricing_offer_changes: Mutex<BTreeMap<String, u64>>,
    pricing_divergences: Mutex<BTreeMap<String, u64>>,
    pricing_import_rows: Mutex<BTreeMap<String, u64>>,
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self::with_buckets(DEFAULT_LATENCY_BUCKETS.to_vec())
    }
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cria um registry com buckets de latência customizados (testes/DI).
    pub fn with_buckets(buckets: Vec<f64>) -> Self {
        Self {
            counters: Mutex::new(BTreeMap::new()),
            in_flight: Mutex::new(BTreeMap::new()),
            buckets: RwLock::new(buckets),
            service_name: RwLock::new(DEFAULT_SERVICE_NAME.to_string()),
            started_at_seconds: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs_f64())
                .unwrap_or(0.0),
            bulk_jobs: Mutex::new(BTreeMap::new()),
            bulk_rows: Mutex::new(BTreeMap::new()),
            flag_evaluations: Mutex::new(BTreeMap::new()),
            flag_changes: Mutex::new(BTreeMap::new()),
            pdf_documents: Mutex::new(BTreeMap::new()),
            pdf_bytes: Mutex::new(BTreeMap::new()),
            pricing_offer_changes: Mutex::new(BTreeMap::new()),
            pricing_divergences: Mutex::new(BTreeMap::new()),
            pricing_import_rows: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn with_service_name(self, name: &str) -> Self {
        *self
            .service_name
            .write()
            .unwrap_or_else(|poison| poison.into_inner()) = name.to_string();
        self
    }

    pub fn set_buckets(&self, buckets: Vec<f64>) {
        *self
            .buckets
            .write()
            .unwrap_or_else(|poison| poison.into_inner()) = buckets;
        let mut counters = self
            .counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        counters.clear();
        self.in_flight
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
    }

    pub fn set_service_name(&self, name: &str) {
        *self
            .service_name
            .write()
            .unwrap_or_else(|poison| poison.into_inner()) = name.to_string();
    }

    fn buckets_snapshot(&self) -> Vec<f64> {
        self.buckets
            .read()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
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

    pub fn record_pricing_offer_change(&self, action: &str) {
        let mut guard = self
            .pricing_offer_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(action.to_string()).or_default() += 1;
    }

    pub fn record_pricing_divergence(&self, kind: &str) {
        let mut guard = self
            .pricing_divergences
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(kind.to_string()).or_default() += 1;
    }

    pub fn record_pricing_import_row(&self, result: &str, count: u64) {
        let mut guard = self
            .pricing_import_rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard.entry(result.to_string()).or_default() += count;
    }

    pub fn increment_in_flight(&self, method: &str, route: &str) {
        let mut guard = self
            .in_flight
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        *guard
            .entry((method.to_string(), route.to_string()))
            .or_default() += 1;
    }

    pub fn decrement_in_flight(&self, method: &str, route: &str) {
        let mut guard = self
            .in_flight
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let entry = guard
            .entry((method.to_string(), route.to_string()))
            .or_default();
        *entry = entry.saturating_sub(1);
    }

    pub fn record(&self, method: &str, route: &str, status: u16, duration: Duration) {
        let buckets = self.buckets_snapshot();
        let mut guard = self
            .counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let key = MetricKey {
            method: method.to_string(),
            route: route.to_string(),
            status,
        };
        let entry = guard.entry(key).or_insert_with(|| MetricValue {
            requests: 0,
            duration_seconds_sum: 0.0,
            bucket_counts: vec![0; buckets.len()],
        });
        if entry.bucket_counts.len() != buckets.len() {
            entry.bucket_counts = vec![0; buckets.len()];
        }
        entry.requests += 1;
        let seconds = duration.as_secs_f64();
        entry.duration_seconds_sum += seconds;
        for (index, bound) in buckets.iter().enumerate() {
            if seconds <= *bound {
                entry.bucket_counts[index] += 1;
            }
        }
    }

    pub fn render(&self) -> String {
        let buckets = self.buckets_snapshot();
        let service_name = self
            .service_name
            .read()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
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
        output.push_str("# TYPE http_request_duration_seconds histogram\n");
        for (key, value) in guard.iter() {
            let labels = format!(
                "method=\"{}\",route=\"{}\",status=\"{}\"",
                escape_label(&key.method),
                escape_label(&key.route),
                key.status
            );
            for (index, bound) in buckets.iter().enumerate() {
                let count = value.bucket_counts.get(index).copied().unwrap_or(0);
                output.push_str(&format!(
                    "http_request_duration_seconds_bucket{{{labels},le=\"{}\"}} {}\n",
                    bound, count
                ));
            }
            output.push_str(&format!(
                "http_request_duration_seconds_bucket{{{labels},le=\"+Inf\"}} {}\n",
                value.requests
            ));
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

        let in_flight = self
            .in_flight
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP http_requests_in_flight Current in-flight HTTP requests by method and route.\n",
        );
        output.push_str("# TYPE http_requests_in_flight gauge\n");
        for ((method, route), count) in in_flight.iter() {
            output.push_str(&format!(
                "http_requests_in_flight{{method=\"{}\",route=\"{}\"}} {}\n",
                escape_label(method),
                escape_label(route),
                count
            ));
        }
        drop(in_flight);

        output.push_str(
            "# HELP process_start_time_seconds Start time of the process since unix epoch in seconds.\n",
        );
        output.push_str("# TYPE process_start_time_seconds gauge\n");
        output.push_str(&format!(
            "process_start_time_seconds {:.3}\n",
            self.started_at_seconds
        ));
        output.push_str("# HELP app_info Application information.\n");
        output.push_str("# TYPE app_info gauge\n");
        output.push_str(&format!(
            "app_info{{service=\"{}\",version=\"{}\"}} 1\n",
            escape_label(&service_name),
            env!("CARGO_PKG_VERSION")
        ));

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

        let pricing_offer_changes = self
            .pricing_offer_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP pricing_offers_changes_total Total pricing offer mutations by action.\n",
        );
        output.push_str("# TYPE pricing_offers_changes_total counter\n");
        for (action, count) in pricing_offer_changes.iter() {
            output.push_str(&format!(
                "pricing_offers_changes_total{{action=\"{}\"}} {}\n",
                escape_label(action),
                count
            ));
        }
        drop(pricing_offer_changes);

        let pricing_divergences = self
            .pricing_divergences
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str(
            "# HELP pricing_divergences_detected_total Total pricing divergences detected by kind.\n",
        );
        output.push_str("# TYPE pricing_divergences_detected_total counter\n");
        for (kind, count) in pricing_divergences.iter() {
            output.push_str(&format!(
                "pricing_divergences_detected_total{{kind=\"{}\"}} {}\n",
                escape_label(kind),
                count
            ));
        }
        drop(pricing_divergences);

        let pricing_import_rows = self
            .pricing_import_rows
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        output.push_str("# HELP pricing_import_rows_total Total pricing import rows by result.\n");
        output.push_str("# TYPE pricing_import_rows_total counter\n");
        for (result, count) in pricing_import_rows.iter() {
            output.push_str(&format!(
                "pricing_import_rows_total{{result=\"{}\"}} {}\n",
                escape_label(result),
                count
            ));
        }
        drop(pricing_import_rows);
        output
    }

    pub fn reset(&self) {
        self.counters
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.in_flight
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
        self.pricing_offer_changes
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.pricing_divergences
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clear();
        self.pricing_import_rows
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

/// Configura os buckets do histograma HTTP do registry global.
///
/// Deve ser chamado no boot; limpa amostras existentes para manter o
/// histograma consistente com os novos limites.
pub fn configure_global_buckets(buckets: &[f64]) {
    REGISTRY.set_buckets(buckets.to_vec());
}

/// Configura o nome do serviço exposto em `app_info`.
pub fn configure_service_name(service_name: &str) {
    REGISTRY.set_service_name(service_name);
}

pub fn record(method: &str, route: &str, status: u16, duration: Duration) {
    REGISTRY.record(method, route, status, duration);
}

pub fn increment_in_flight(method: &str, route: &str) {
    REGISTRY.increment_in_flight(method, route);
}

pub fn decrement_in_flight(method: &str, route: &str) {
    REGISTRY.decrement_in_flight(method, route);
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

/// Incrementa `pricing_import_rows_total` para o resultado (accepted/rejected).
pub fn record_pricing_import_row(result: &str, count: u64) {
    REGISTRY.record_pricing_import_row(result, count);
}

/// Incrementa `pricing_offers_changes_total` para a ação de mutação.
pub fn record_pricing_offer_change(action: &str) {
    REGISTRY.record_pricing_offer_change(action);
}

/// Incrementa `pricing_divergences_detected_total` para o tipo de divergência.
pub fn record_pricing_divergence(kind: &str) {
    REGISTRY.record_pricing_divergence(kind);
}

/// Limpa os contadores globais (isola testes).
pub fn reset() {
    REGISTRY.reset();
}

fn remote_parent_context(context: &TraceContext) -> Option<OtelContext> {
    let trace_id = TraceId::from_hex(&context.trace_id).ok()?;
    let parent_id = SpanId::from_hex(&context.parent_id).ok()?;
    let flags = u8::from_str_radix(&context.flags, 16).ok()?;
    let span_context = SpanContext::new(
        trace_id,
        parent_id,
        TraceFlags::new(flags),
        true,
        TraceState::default(),
    );
    Some(OtelContext::new().with_remote_span_context(span_context))
}

struct InFlightGuard {
    method: String,
    route: String,
    active: bool,
}

impl InFlightGuard {
    fn new(method: &str, route: &str) -> Self {
        increment_in_flight(method, route);
        Self {
            method: method.to_string(),
            route: route.to_string(),
            active: true,
        }
    }

    fn finish(&mut self) {
        if self.active {
            decrement_in_flight(&self.method, &self.route);
            self.active = false;
        }
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Middleware único de telemetria HTTP (EP-105).
///
/// Lê/gera o contexto W3C `traceparent`, cria o span da requisição com campos
/// de correlação/status/latência, instrumenta o handler com o contexto
/// task-local, mede in-flight/latência, registra métricas e devolve
/// `X-Trace-Id` em todas as respostas.
pub async fn track_metrics(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|path| path.as_str().to_string())
        .unwrap_or_else(|| "unmatched".to_string());
    let parsed = req
        .headers()
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .and_then(trace_context::parse_traceparent);
    let parent_context = parsed.as_ref().and_then(remote_parent_context);
    let local_context = parsed.unwrap_or_else(TraceContext::generate);

    let span = tracing::info_span!(
        "http_request",
        method = %method,
        route = %route,
        trace_id = tracing::field::Empty,
        span_id = tracing::field::Empty,
        status = tracing::field::Empty,
        latency_ms = tracing::field::Empty,
    );
    if let Some(parent) = parent_context {
        let _ = span.set_parent(parent);
    }

    let otel_context = span.context();
    let span_context = otel_context.span().span_context().clone();
    let (trace_id, span_id, flags) = if span_context.is_valid() {
        (
            span_context.trace_id().to_string(),
            span_context.span_id().to_string(),
            format!("{:02x}", span_context.trace_flags().to_u8()),
        )
    } else {
        (
            local_context.trace_id.clone(),
            local_context.span_id.clone(),
            local_context.flags.clone(),
        )
    };
    span.record("trace_id", trace_id.as_str());
    span.record("span_id", span_id.as_str());
    let active_context = TraceContext {
        trace_id: trace_id.clone(),
        span_id,
        parent_id: local_context.parent_id,
        flags,
    };

    let started = Instant::now();
    let mut guard = InFlightGuard::new(method.as_str(), &route);
    let response =
        trace_context::with_trace_context(active_context, next.run(req).instrument(span.clone()))
            .await;
    guard.finish();

    let latency = started.elapsed();
    let status = response.status().as_u16();
    span.record("status", status);
    span.record("latency_ms", latency.as_secs_f64() * 1000.0);

    record(method.as_str(), &route, status, latency);
    span.in_scope(|| {
        tracing::info!(
            %method,
            route = %route,
            status,
            latency_ms = latency.as_secs_f64() * 1000.0,
            "http request completed"
        );
    });

    let mut response = response;
    if let Ok(value) = HeaderValue::from_str(&trace_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-trace-id"), value);
    }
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

    static GLOBAL_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn lock_global() -> tokio::sync::MutexGuard<'static, ()> {
        GLOBAL_LOCK.blocking_lock()
    }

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
        assert!(output.contains("# TYPE http_request_duration_seconds histogram"));
        assert!(output.contains(
            "http_request_duration_seconds_count{method=\"GET\",route=\"/health\",status=\"200\"} 2"
        ));
        assert!(output.contains(
            "http_request_duration_seconds_sum{method=\"GET\",route=\"/health\",status=\"200\"} 0.030000"
        ));
        assert!(output.contains(
            "http_request_duration_seconds_bucket{method=\"GET\",route=\"/health\",status=\"200\",le=\"0.025\"} 2"
        ));
        assert!(output.contains(
            "http_request_duration_seconds_bucket{method=\"GET\",route=\"/health\",status=\"200\",le=\"+Inf\"} 2"
        ));

        registry.reset();
        let empty = registry.render();
        assert!(!empty.contains("http_requests_total{"));
        assert!(!empty.contains("http_request_duration_seconds_bucket{"));
    }

    #[test]
    fn custom_buckets_render_cumulative_counts() {
        let registry = MetricsRegistry::with_buckets(vec![0.1, 0.5, 1.0]);
        registry.record("GET", "/slow", 200, Duration::from_millis(50));
        registry.record("GET", "/slow", 200, Duration::from_millis(300));
        registry.record("GET", "/slow", 200, Duration::from_millis(700));
        registry.record("GET", "/slow", 200, Duration::from_millis(2_000));

        let output = registry.render();
        let prefix =
            "http_request_duration_seconds_bucket{method=\"GET\",route=\"/slow\",status=\"200\"";
        assert!(output.contains(&format!("{prefix},le=\"0.1\"}} 1")));
        assert!(output.contains(&format!("{prefix},le=\"0.5\"}} 2")));
        assert!(output.contains(&format!("{prefix},le=\"1\"}} 3")));
        assert!(output.contains(&format!("{prefix},le=\"+Inf\"}} 4")));
        assert!(output.contains(
            "http_request_duration_seconds_sum{method=\"GET\",route=\"/slow\",status=\"200\"} 3.050000"
        ));
        assert!(output.contains(
            "http_request_duration_seconds_count{method=\"GET\",route=\"/slow\",status=\"200\"} 4"
        ));
    }

    #[test]
    fn in_flight_gauge_tracks_concurrent_requests_and_reset() {
        let registry = MetricsRegistry::new();
        registry.increment_in_flight("GET", "/slow");
        registry.increment_in_flight("GET", "/slow");
        let output = registry.render();
        assert!(output.contains("# TYPE http_requests_in_flight gauge"));
        assert!(output.contains("http_requests_in_flight{method=\"GET\",route=\"/slow\"} 2"));

        registry.decrement_in_flight("GET", "/slow");
        assert!(registry
            .render()
            .contains("http_requests_in_flight{method=\"GET\",route=\"/slow\"} 1"));
        registry.decrement_in_flight("GET", "/slow");
        registry.decrement_in_flight("GET", "/slow");
        assert!(registry
            .render()
            .contains("http_requests_in_flight{method=\"GET\",route=\"/slow\"} 0"));

        registry.increment_in_flight("POST", "/job");
        registry.reset();
        assert!(!registry
            .render()
            .contains("http_requests_in_flight{method=\"POST\",route=\"/job\"} 0"));
    }

    #[test]
    fn process_metrics_and_reset_preserve_start_time() {
        let registry = MetricsRegistry::new().with_service_name("portfolio-api-test");
        let before = registry.render();
        let start_line = before
            .lines()
            .find(|line| line.starts_with("process_start_time_seconds "))
            .expect("start line");
        let value: f64 = start_line
            .split_whitespace()
            .nth(1)
            .expect("value")
            .parse()
            .expect("parse");
        assert!(value > 0.0);
        assert!(before.contains("# TYPE process_start_time_seconds gauge"));
        assert!(before.contains(&format!(
            "app_info{{service=\"portfolio-api-test\",version=\"{}\"}} 1",
            env!("CARGO_PKG_VERSION")
        )));

        registry.record("GET", "/health", 200, Duration::from_millis(1));
        registry.reset();
        let after = registry.render();
        let start_after = after
            .lines()
            .find(|line| line.starts_with("process_start_time_seconds "))
            .expect("start line after reset");
        assert_eq!(start_line, start_after);
    }

    #[test]
    fn global_configuration_updates_buckets_and_service_name() {
        let _guard = lock_global();
        configure_global_buckets(&[0.1, 0.5]);
        configure_service_name("global-test");
        reset();
        record("GET", "/health", 200, Duration::from_millis(20));
        let output = render();
        assert!(output.contains("le=\"0.1\""));
        assert!(output.contains("le=\"0.5\""));
        assert!(!output.contains("le=\"0.025\""));
        assert!(output.contains("app_info{service=\"global-test\","));
        configure_global_buckets(&DEFAULT_LATENCY_BUCKETS);
        configure_service_name(DEFAULT_SERVICE_NAME);
        reset();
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
        let _guard = lock_global();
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
        let _guard = lock_global();
        reset();
        record_flag_evaluation("enabled");
        record_flag_change("created");
        let output = render();
        assert!(output.contains("feature_flag_evaluations_total{result=\"enabled\"}"));
        assert!(output.contains("feature_flags_changes_total{action=\"created\"}"));
        reset();
    }

    #[test]
    fn pricing_metrics_record_render_and_reset() {
        let registry = MetricsRegistry::new();
        registry.record_pricing_offer_change("created");
        registry.record_pricing_offer_change("updated");
        registry.record_pricing_offer_change("deleted");
        registry.record_pricing_divergence("Loss");
        registry.record_pricing_divergence("Loss");
        registry.record_pricing_divergence("MissingTaxData");
        registry.record_pricing_import_row("accepted", 3);
        registry.record_pricing_import_row("rejected", 1);
        registry.record_pricing_import_row("accepted", 2);

        let output = registry.render();
        assert!(output.contains("# TYPE pricing_offers_changes_total counter"));
        assert!(output.contains("# TYPE pricing_divergences_detected_total counter"));
        assert!(output.contains("# TYPE pricing_import_rows_total counter"));
        assert!(output.contains("pricing_offers_changes_total{action=\"created\"} 1"));
        assert!(output.contains("pricing_offers_changes_total{action=\"updated\"} 1"));
        assert!(output.contains("pricing_offers_changes_total{action=\"deleted\"} 1"));
        assert!(output.contains("pricing_divergences_detected_total{kind=\"Loss\"} 2"));
        assert!(output.contains("pricing_import_rows_total{result=\"accepted\"} 5"));
        assert!(output.contains("pricing_import_rows_total{result=\"rejected\"} 1"));

        registry.reset();
        let empty = registry.render();
        assert!(!empty.contains("pricing_offers_changes_total{"));
        assert!(!empty.contains("pricing_divergences_detected_total{"));
        assert!(!empty.contains("pricing_import_rows_total{"));
    }

    #[test]
    fn global_pricing_metrics_round_trip() {
        let _guard = lock_global();
        reset();
        record_pricing_offer_change("created");
        record_pricing_divergence("Loss");
        record_pricing_import_row("accepted", 1);
        let output = render();
        assert!(output.contains("pricing_offers_changes_total{action=\"created\"} 1"));
        assert!(output.contains("pricing_divergences_detected_total{kind=\"Loss\"} 1"));
        assert!(output.contains("pricing_import_rows_total{result=\"accepted\"} 1"));
        reset();
    }

    #[test]
    fn escape_label_handles_quotes_backslash_and_newline() {
        let escaped = escape_label("a\"b\\c\nd");
        assert_eq!(escaped, "a\\\"b\\\\c\\nd");
    }

    #[test]
    fn global_registry_round_trip() {
        let _guard = lock_global();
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

        let _guard = GLOBAL_LOCK.lock().await;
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

    fn build_middleware_app() -> axum::Router {
        async fn inspect() -> String {
            let context = trace_context::current_trace_context().expect("trace context present");
            format!(
                "{}|{}|{}|{}",
                context.trace_id, context.span_id, context.parent_id, context.flags
            )
        }
        axum::Router::new()
            .route("/inspect", axum::routing::get(inspect))
            .layer(axum::middleware::from_fn(track_metrics))
    }

    #[tokio::test]
    async fn middleware_reuses_valid_traceparent_and_exposes_header_and_context() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use tower::ServiceExt;

        let _guard = GLOBAL_LOCK.lock().await;
        reset();
        let app = build_middleware_app();
        let incoming = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/inspect")
                    .header("traceparent", incoming)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get("x-trace-id")
                .and_then(|value| value.to_str().ok()),
            Some("4bf92f3577b34da6a3ce929d0e0e4736")
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8_lossy(&bytes);
        let parts: Vec<&str> = body.split('|').collect();
        assert_eq!(parts.len(), 4);
        assert_eq!(parts[0], "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_eq!(parts[2], "00f067aa0ba902b7");
        assert_eq!(parts[1].len(), 16);
        assert_ne!(parts[1], parts[2]);
        assert_eq!(parts[3], "01");
        reset();
    }

    #[tokio::test]
    async fn middleware_generates_trace_id_when_header_is_absent_or_invalid() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use tower::ServiceExt;

        let _guard = GLOBAL_LOCK.lock().await;
        reset();
        for header in [None, Some("bad-traceparent")] {
            let app = build_middleware_app();
            let mut builder = Request::builder().uri("/inspect");
            if let Some(value) = header {
                builder = builder.header("traceparent", value);
            }
            let response = app
                .oneshot(builder.body(Body::empty()).expect("request"))
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK);
            let trace_id = response
                .headers()
                .get("x-trace-id")
                .and_then(|value| value.to_str().ok())
                .expect("x-trace-id")
                .to_string();
            assert_eq!(trace_id.len(), 32);
            assert!(trace_id.bytes().any(|byte| byte != b'0'));
            assert!(trace_id.bytes().all(|byte| byte.is_ascii_hexdigit()));
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            let body = String::from_utf8_lossy(&bytes);
            let parts: Vec<&str> = body.split('|').collect();
            assert_eq!(parts[0], trace_id);
            assert_eq!(parts[1].len(), 16);
            assert_eq!(parts[2], "0000000000000000");
        }
        reset();
    }

    #[tokio::test(flavor = "current_thread")]
    async fn middleware_logs_correlated_span_fields_and_completion() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use tower::ServiceExt;

        let _guard = GLOBAL_LOCK.lock().await;
        reset();
        let (buffer, subscriber_guard) = crate::telemetry::spans::test_support::capture_logs();

        async fn work() -> &'static str {
            tracing::info!("handler work");
            "ok"
        }
        let app = axum::Router::new()
            .route("/work", axum::routing::get(work))
            .layer(axum::middleware::from_fn(track_metrics));
        let incoming = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/work")
                    .header("traceparent", incoming)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        drop(subscriber_guard);

        let captured = buffer.contents();
        let lines: Vec<serde_json::Value> = captured
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect("valid json log"))
            .collect();
        assert!(lines.len() >= 2, "captured logs: {captured}");
        let completion = lines
            .iter()
            .find(|line| line["fields"]["message"] == "http request completed")
            .unwrap_or_else(|| panic!("missing completion log: {captured}"));
        let span = &completion["span"];
        assert_eq!(span["trace_id"], "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_eq!(span["span_id"].as_str().unwrap_or_default().len(), 16);
        assert_eq!(completion["fields"]["method"], "GET");
        assert_eq!(completion["fields"]["route"], "/work");
        assert_eq!(completion["fields"]["status"], 200);
        assert!(completion["fields"]["latency_ms"].is_number());
        let handler_log = lines
            .iter()
            .find(|line| line["fields"]["message"] == "handler work")
            .unwrap_or_else(|| panic!("missing handler log: {captured}"));
        assert_eq!(handler_log["span"]["trace_id"], span["trace_id"]);
        reset();
    }

    #[tokio::test]
    async fn middleware_tracks_in_flight_until_completion_and_on_errors() {
        use std::sync::Arc;

        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use tower::ServiceExt;

        let _guard = GLOBAL_LOCK.lock().await;
        reset();
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Notify::new());
        let handler_entered = entered.clone();
        let handler_release = release.clone();
        let app = axum::Router::new()
            .route(
                "/slow",
                axum::routing::get(move || {
                    let entered = handler_entered.clone();
                    let release = handler_release.clone();
                    async move {
                        entered.notify_one();
                        release.notified().await;
                        "done"
                    }
                }),
            )
            .layer(axum::middleware::from_fn(track_metrics));

        let request = Request::builder()
            .uri("/slow")
            .body(Body::empty())
            .expect("request");
        let handle = tokio::spawn({
            let app = app.clone();
            async move { app.oneshot(request).await.expect("response") }
        });
        entered.notified().await;
        let active = render();
        assert!(
            active.contains("http_requests_in_flight{method=\"GET\",route=\"/slow\"} 1"),
            "expected in-flight 1:\n{active}"
        );
        release.notify_one();
        let response = handle.await.expect("join");
        assert_eq!(response.status(), StatusCode::OK);
        let finished = render();
        assert!(
            finished.contains("http_requests_in_flight{method=\"GET\",route=\"/slow\"} 0"),
            "expected in-flight 0:\n{finished}"
        );

        let missing = app
            .oneshot(
                Request::builder()
                    .uri("/missing")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        let after_missing = render();
        assert!(
            after_missing.contains("http_requests_in_flight{method=\"GET\",route=\"unmatched\"} 0"),
            "expected unmatched in-flight 0:\n{after_missing}"
        );
        reset();
    }

    #[tokio::test]
    async fn metrics_handler_returns_prometheus_text() {
        let _guard = GLOBAL_LOCK.lock().await;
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
