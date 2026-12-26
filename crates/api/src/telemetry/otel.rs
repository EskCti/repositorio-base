//! Inicialização de tracing estruturado + OpenTelemetry (EP-105).

use opentelemetry_sdk::trace::{Sampler, SdkTracer, SdkTracerProvider};
use opentelemetry_sdk::Resource;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use crate::config::{LogFormat, ObservabilitySettings};

/// Resolve o endpoint OTLP apenas quando explicitamente configurado.
pub fn resolve_otel_endpoint(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Inicializa o subscriber global: `fmt` (texto ou JSON) + OpenTelemetry.
///
/// O `SdkTracerProvider` fica sempre ativo para gerar/propagar contexto W3C
/// coerente entre logs e spans; o exportador OTLP/HTTP em lote só é
/// adicionado quando `OTEL_EXPORTER_OTLP_ENDPOINT` está definido (sem
/// endpoint o comportamento é no-op de rede).
pub fn init(settings: &ObservabilitySettings) -> Result<(), std::io::Error> {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    match settings.log_format {
        LogFormat::Json => {
            let tracer = build_tracer(settings)?;
            tracing_subscriber::registry()
                .with(env_filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .json()
                        .with_current_span(true)
                        .with_span_list(true),
                )
                .with(tracing_opentelemetry::layer().with_tracer(tracer))
                .try_init()
                .map_err(std::io::Error::other)
        }
        LogFormat::Text => {
            let tracer = build_tracer(settings)?;
            tracing_subscriber::registry()
                .with(env_filter)
                .with(tracing_subscriber::fmt::layer())
                .with(tracing_opentelemetry::layer().with_tracer(tracer))
                .try_init()
                .map_err(std::io::Error::other)
        }
    }
}

fn build_tracer(settings: &ObservabilitySettings) -> Result<SdkTracer, std::io::Error> {
    use opentelemetry::KeyValue;
    use opentelemetry::{trace::TracerProvider as _, InstrumentationScope};

    let resource = Resource::builder()
        .with_service_name(settings.service_name.clone())
        .with_attributes(vec![KeyValue::new(
            "service.version",
            env!("CARGO_PKG_VERSION"),
        )])
        .build();
    let sampler = Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
        settings.otel_sample_ratio,
    )));

    let builder = SdkTracerProvider::builder()
        .with_sampler(sampler)
        .with_resource(resource);
    let builder = if let Some(endpoint) = &settings.otel_endpoint {
        let exporter = build_exporter(endpoint)?;
        builder.with_batch_exporter(exporter)
    } else {
        builder
    };
    let provider = builder.build();
    Ok(provider.tracer_with_scope(
        InstrumentationScope::builder("portfolio-api")
            .with_version(env!("CARGO_PKG_VERSION"))
            .build(),
    ))
}

fn build_exporter(endpoint: &str) -> Result<opentelemetry_otlp::SpanExporter, std::io::Error> {
    use opentelemetry_otlp::{SpanExporter, WithExportConfig};

    SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint.to_string())
        .build()
        .map_err(|error| std::io::Error::other(error.to_string()))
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

    #[test]
    fn build_tracer_without_endpoint_is_noop_and_successful() {
        let settings = ObservabilitySettings::default();
        let tracer = build_tracer(&settings).expect("tracer without endpoint");
        let _ = format!("{tracer:?}");
        let custom = ObservabilitySettings {
            otel_sample_ratio: 0.25,
            ..ObservabilitySettings::default()
        };
        build_tracer(&custom).expect("tracer with ratio");
    }

    #[test]
    fn build_exporter_rejects_invalid_endpoint() {
        assert!(build_exporter("http://[").is_err());
    }
}
