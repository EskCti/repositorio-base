//! Domínio do painel de observabilidade (parser Prometheus + resumo).

mod parser;
mod summary;

pub use parser::{parse_prometheus, MetricSample};
pub use summary::{
    BusinessMetricRow, ObservabilityOverview, ObservabilityRaw, ObservabilitySummary,
    RouteMetricRow,
};
