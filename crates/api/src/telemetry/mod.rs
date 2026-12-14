//! Enablers de observabilidade: métricas Prometheus por rota e tracing OTel.

pub mod metrics;
mod otel;

use axum::routing::get;
use axum::Router;

use crate::AppState;

pub use metrics::track_metrics;
pub use otel::{init_tracing, resolve_otel_endpoint};

/// Rotas públicas de observabilidade (`/metrics`).
pub fn routes() -> Router<AppState> {
    Router::new().route("/metrics", get(metrics::metrics_handler))
}
