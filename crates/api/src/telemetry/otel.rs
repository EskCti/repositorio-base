//! Inicialização de tracing estruturado + camada OpenTelemetry OTLP opcional.

use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

/// Resolve o endpoint OTLP apenas quando explicitamente configurado.
pub fn resolve_otel_endpoint(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Inicializa o subscriber global: `fmt` sempre; OpenTelemetry apenas com
/// `OTEL_EXPORTER_OTLP_ENDPOINT` definido (no-op sem coletor).
pub fn init_tracing() -> Result<(), std::io::Error> {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let endpoint =
        resolve_otel_endpoint(std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok().as_deref());
    let service_name =
        std::env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| "portfolio-api".to_string());

    if let Some(endpoint) = endpoint {
        let tracer = build_tracer(&endpoint, service_name.clone())?;
        let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);
        tracing_subscriber::registry()
            .with(env_filter)
            .with(tracing_subscriber::fmt::layer())
            .with(otel_layer)
            .try_init()
            .map_err(std::io::Error::other)?;
        return Ok(());
    }

    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer())
        .try_init()
        .map_err(std::io::Error::other)
}

fn build_tracer(
    endpoint: &str,
    service_name: String,
) -> Result<opentelemetry_sdk::trace::SdkTracer, std::io::Error> {
    use opentelemetry::trace::TracerProvider as _;
    use opentelemetry_otlp::{SpanExporter, WithExportConfig};
    use opentelemetry_sdk::trace::SdkTracerProvider;
    use opentelemetry_sdk::Resource;

    let exporter = SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint.to_string())
        .build()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(Resource::builder().with_service_name(service_name).build())
        .build();
    Ok(provider.tracer("portfolio-api"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_endpoint_ignores_absent_and_blank_values() {
        assert_eq!(resolve_otel_endpoint(None), None);
        assert_eq!(resolve_otel_endpoint(Some("   ")), None);
        assert_eq!(
            resolve_otel_endpoint(Some(" http://localhost:4318 ")),
            Some("http://localhost:4318".to_string())
        );
    }
}
