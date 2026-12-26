//! Resumo operacional derivado da exposição Prometheus (EP-105).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::parser::MetricSample;

const BUSINESS_METRIC_NAMES: [&str; 6] = [
    "bulk_jobs_total",
    "bulk_rows_processed_total",
    "feature_flag_evaluations_total",
    "feature_flags_changes_total",
    "pdf_documents_generated_total",
    "pdf_bytes_generated_total",
];

/// Resposta bruta da API usada pelo server fn do painel.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservabilityRaw {
    pub health_status: String,
    pub metrics_text: String,
}

/// Linha agregada de requisições HTTP por método/rota/status.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RouteMetricRow {
    pub method: String,
    pub route: String,
    pub status: u16,
    pub requests: u64,
    pub avg_latency_ms: Option<f64>,
}

/// Contador de negócio (bulk/flags/PDF) exposto em `/metrics`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessMetricRow {
    pub name: String,
    pub labels: String,
    pub value: f64,
}

/// Resumo operacional exibido no painel `/observability`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservabilitySummary {
    pub total_requests: u64,
    pub error_requests: u64,
    pub error_rate: f64,
    pub avg_latency_ms: Option<f64>,
    pub p95_latency_ms: Option<f64>,
    pub in_flight: u64,
    pub routes: Vec<RouteMetricRow>,
    pub business_metrics: Vec<BusinessMetricRow>,
}

/// Visão completa (health + resumo das métricas).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservabilityOverview {
    pub health_status: String,
    pub summary: ObservabilitySummary,
}

impl ObservabilitySummary {
    pub fn from_samples(samples: &[MetricSample]) -> Self {
        let mut endpoints: BTreeMap<(String, String, u16), u64> = BTreeMap::new();
        let mut latency_pairs: BTreeMap<(String, String, u16), (f64, f64)> = BTreeMap::new();
        let mut total_duration = 0.0_f64;
        let mut total_duration_count = 0.0_f64;
        let mut in_flight = 0.0_f64;

        for sample in samples {
            match sample.name.as_str() {
                "http_requests_total" => {
                    let key = route_key(sample);
                    let count = to_count(sample.value);
                    *endpoints.entry(key).or_default() += count;
                }
                "http_request_duration_seconds_sum" => {
                    let value = non_negative(sample.value);
                    total_duration += value;
                    latency_pairs.entry(route_key(sample)).or_default().0 += value;
                }
                "http_request_duration_seconds_count" => {
                    let value = non_negative(sample.value);
                    total_duration_count += value;
                    latency_pairs.entry(route_key(sample)).or_default().1 += value;
                }
                "http_requests_in_flight" => {
                    in_flight += non_negative(sample.value);
                }
                _ => {}
            }
        }

        let total_requests: u64 = endpoints.values().sum();
        let error_requests: u64 = endpoints
            .iter()
            .filter(|((_, _, status), _)| *status >= 500)
            .map(|(_, count)| *count)
            .sum();
        let error_rate = if total_requests > 0 {
            error_requests as f64 / total_requests as f64
        } else {
            0.0
        };

        let mut routes: Vec<RouteMetricRow> = endpoints
            .iter()
            .map(|((method, route, status), requests)| {
                let avg_latency_ms = latency_pairs
                    .get(&(method.clone(), route.clone(), *status))
                    .filter(|(_, count)| *count > 0.0)
                    .map(|(sum, count)| (sum / count) * 1000.0);
                RouteMetricRow {
                    method: method.clone(),
                    route: route.clone(),
                    status: *status,
                    requests: *requests,
                    avg_latency_ms,
                }
            })
            .collect();
        routes.sort_by(|left, right| {
            right
                .requests
                .cmp(&left.requests)
                .then_with(|| left.route.cmp(&right.route))
                .then_with(|| left.method.cmp(&right.method))
                .then_with(|| left.status.cmp(&right.status))
        });

        let avg_latency_ms = if total_duration_count > 0.0 {
            Some((total_duration / total_duration_count) * 1000.0)
        } else {
            None
        };
        let p95_latency_ms = p95_latency_ms(samples);

        let mut business_metrics: Vec<BusinessMetricRow> = samples
            .iter()
            .filter(|sample| BUSINESS_METRIC_NAMES.contains(&sample.name.as_str()))
            .map(|sample| BusinessMetricRow {
                name: sample.name.clone(),
                labels: format_labels(&sample.labels),
                value: sample.value,
            })
            .collect();
        business_metrics.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then_with(|| left.labels.cmp(&right.labels))
        });

        Self {
            total_requests,
            error_requests,
            error_rate,
            avg_latency_ms,
            p95_latency_ms,
            in_flight: to_count(in_flight),
            routes,
            business_metrics,
        }
    }
}

fn non_negative(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

fn to_count(value: f64) -> u64 {
    if value.is_finite() && value > 0.0 {
        value.round() as u64
    } else {
        0
    }
}

fn route_key(sample: &MetricSample) -> (String, String, u16) {
    let method = sample
        .labels
        .get("method")
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());
    let route = sample
        .labels
        .get("route")
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());
    let status = sample
        .labels
        .get("status")
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(0);
    (method, route, status)
}

fn format_labels(labels: &BTreeMap<String, String>) -> String {
    labels
        .iter()
        .map(|(key, value)| format!("{key}=\"{value}\""))
        .collect::<Vec<_>>()
        .join(",")
}

fn p95_latency_ms(samples: &[MetricSample]) -> Option<f64> {
    let mut buckets: Vec<(f64, f64)> = Vec::new();
    let mut inf_count = 0.0_f64;
    let mut count_total = 0.0_f64;
    for sample in samples {
        match sample.name.as_str() {
            "http_request_duration_seconds_count" => {
                count_total += non_negative(sample.value);
            }
            "http_request_duration_seconds_bucket" => {
                let Some(le) = sample.labels.get("le") else {
                    continue;
                };
                let value = non_negative(sample.value);
                if le == "+Inf" {
                    inf_count += value;
                } else if let Ok(bound) = le.parse::<f64>() {
                    if bound.is_finite() && bound > 0.0 {
                        buckets.push((bound, value));
                    }
                }
            }
            _ => {}
        }
    }
    buckets.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (bound, count) in buckets {
        if let Some(last) = merged.last_mut() {
            if (last.0 - bound).abs() < f64::EPSILON {
                last.1 += count;
                continue;
            }
        }
        merged.push((bound, count));
    }
    let last_bucket_count = merged.last().map(|(_, count)| *count).unwrap_or(0.0);
    let total = if count_total > 0.0 {
        count_total
    } else if inf_count > 0.0 {
        inf_count
    } else {
        last_bucket_count
    };
    if total <= 0.0 || merged.is_empty() {
        return None;
    }
    let rank = 0.95 * total;
    let mut previous_bound = 0.0_f64;
    let mut previous_count = 0.0_f64;
    for (bound, cumulative_count) in &merged {
        if *cumulative_count >= rank {
            let in_bucket = *cumulative_count - previous_count;
            let fraction = if in_bucket > 0.0 {
                ((rank - previous_count) / in_bucket).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let seconds = previous_bound + (*bound - previous_bound) * fraction;
            return Some((seconds * 1000.0).max(0.0));
        }
        previous_bound = *bound;
        previous_count = *cumulative_count;
    }
    Some((previous_bound * 1000.0).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::observability::domain::parser::parse_prometheus;

    #[test]
    fn summarizes_requests_latency_and_business_metrics() {
        let text = r#"
http_requests_total{method="GET",route="/health",status="200"} 4
http_requests_total{method="GET",route="/fail",status="500"} 1
http_request_duration_seconds_sum{method="GET",route="/health",status="200"} 2.0
http_request_duration_seconds_count{method="GET",route="/health",status="200"} 10
http_request_duration_seconds_bucket{method="GET",route="/health",status="200",le="0.1"} 8
http_request_duration_seconds_bucket{method="GET",route="/health",status="200",le="0.5"} 9
http_request_duration_seconds_bucket{method="GET",route="/health",status="200",le="1"} 10
http_request_duration_seconds_bucket{method="GET",route="/health",status="200",le="+Inf"} 10
http_request_duration_seconds_sum{method="GET",route="/fail",status="500"} 0.4
http_request_duration_seconds_count{method="GET",route="/fail",status="500"} 2
http_request_duration_seconds_bucket{method="GET",route="/fail",status="500",le="0.5"} 1
http_request_duration_seconds_bucket{method="GET",route="/fail",status="500",le="1"} 2
http_request_duration_seconds_bucket{method="GET",route="/fail",status="500",le="+Inf"} 2
http_requests_in_flight{method="GET",route="/slow"} 2
bulk_jobs_total{status="Completed"} 3
pdf_bytes_generated_total{template="custom"} 2048
ignored_metric 99
"#;
        let samples = parse_prometheus(text);
        let summary = ObservabilitySummary::from_samples(&samples);

        assert_eq!(summary.total_requests, 5);
        assert_eq!(summary.error_requests, 1);
        assert!((summary.error_rate - 0.2).abs() < f64::EPSILON);
        assert_eq!(summary.in_flight, 2);
        let avg = summary.avg_latency_ms.expect("avg");
        assert!((avg - 200.0).abs() < 0.001, "avg={avg}");
        let p95 = summary.p95_latency_ms.expect("p95");
        assert!((p95 - 850.0).abs() < 0.001, "p95={p95}");

        assert_eq!(summary.routes.len(), 2);
        let health = &summary.routes[0];
        assert_eq!(health.method, "GET");
        assert_eq!(health.route, "/health");
        assert_eq!(health.status, 200);
        assert_eq!(health.requests, 4);
        assert!((health.avg_latency_ms.unwrap() - 200.0).abs() < 0.001);
        let fail = &summary.routes[1];
        assert_eq!(fail.status, 500);
        assert_eq!(fail.requests, 1);
        assert!((fail.avg_latency_ms.unwrap() - 200.0).abs() < 0.001);

        assert_eq!(summary.business_metrics.len(), 2);
        assert_eq!(summary.business_metrics[0].name, "bulk_jobs_total");
        assert_eq!(summary.business_metrics[0].labels, "status=\"Completed\"");
        assert_eq!(summary.business_metrics[0].value, 3.0);
        assert_eq!(
            summary.business_metrics[1].name,
            "pdf_bytes_generated_total"
        );
    }

    #[test]
    fn p95_caps_at_last_finite_bucket_when_quantile_falls_in_inf() {
        let samples = parse_prometheus(
            r#"
http_request_duration_seconds_bucket{method="GET",route="/x",status="200",le="0.1"} 1
http_request_duration_seconds_bucket{method="GET",route="/x",status="200",le="+Inf"} 10
http_request_duration_seconds_count{method="GET",route="/x",status="200"} 10
"#,
        );
        let summary = ObservabilitySummary::from_samples(&samples);
        let p95 = summary.p95_latency_ms.expect("p95");
        assert!((p95 - 100.0).abs() < 0.001, "p95={p95}");
    }

    #[test]
    fn missing_or_partial_metrics_degrade_to_neutral_values() {
        let empty = ObservabilitySummary::from_samples(&[]);
        assert_eq!(empty.total_requests, 0);
        assert_eq!(empty.error_requests, 0);
        assert_eq!(empty.error_rate, 0.0);
        assert!(empty.avg_latency_ms.is_none());
        assert!(empty.p95_latency_ms.is_none());
        assert_eq!(empty.in_flight, 0);
        assert!(empty.routes.is_empty());
        assert!(empty.business_metrics.is_empty());

        let partial =
            parse_prometheus("http_request_duration_seconds_count 0\nhttp_requests_in_flight 0");
        let summary = ObservabilitySummary::from_samples(&partial);
        assert!(summary.avg_latency_ms.is_none());
        assert!(summary.p95_latency_ms.is_none());
        assert_eq!(summary.in_flight, 0);

        let invalid_status =
            parse_prometheus("http_requests_total{method=\"GET\",route=\"/x\",status=\"abc\"} 1");
        let summary = ObservabilitySummary::from_samples(&invalid_status);
        assert_eq!(summary.routes[0].status, 0);
    }

    #[test]
    fn p95_uses_bucket_count_when_count_is_absent_and_handles_empty_buckets() {
        let no_count = parse_prometheus(
            "http_request_duration_seconds_bucket{le=\"0.2\"} 5\nhttp_request_duration_seconds_bucket{le=\"+Inf\"} 5",
        );
        let summary = ObservabilitySummary::from_samples(&no_count);
        assert!((summary.p95_latency_ms.unwrap() - 190.0).abs() < 0.001);

        let only_inf = parse_prometheus("http_request_duration_seconds_bucket{le=\"+Inf\"} 5");
        assert!(ObservabilitySummary::from_samples(&only_inf)
            .p95_latency_ms
            .is_none());
    }
}
