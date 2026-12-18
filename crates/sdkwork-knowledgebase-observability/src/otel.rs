//! Optional OpenTelemetry OTLP export — enable the `otel` crate feature.

/// Resolves the OTLP/HTTP traces URL from `OTEL_EXPORTER_OTLP_ENDPOINT`.
///
/// The OpenTelemetry specification defines the shared endpoint as a base URL
/// (for example `http://collector:4318`); the HTTP exporter requires the
/// `/v1/traces` signal path. `opentelemetry_otlp::SpanExporterBuilder::with_endpoint`
/// uses the value verbatim, so a base URL would export to `/`. Accept both the
/// base URL and an already-complete trace URL.
#[must_use]
pub fn otlp_traces_endpoint(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        "http://127.0.0.1:4318/v1/traces".to_owned()
    } else if trimmed.ends_with("/v1/traces") {
        trimmed.to_owned()
    } else {
        format!("{trimmed}/v1/traces")
    }
}

#[cfg(feature = "otel")]
pub fn init_otel_tracing(
    service_name: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use opentelemetry::trace::TracerProvider as _;
    use opentelemetry_otlp::WithExportConfig;
    use opentelemetry_sdk::trace::SdkTracerProvider;
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};

    let endpoint = otlp_traces_endpoint(
        &std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").unwrap_or_default(),
    );
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint)
        .build()?;
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .build();
    let tracer = provider.tracer(service_name.to_owned());
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    let json_logs = std::env::var("SDKWORK_KNOWLEDGEBASE_LOG_FORMAT")
        .map(|value| value.eq_ignore_ascii_case("json"))
        .unwrap_or(false);

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new(format!("info,sdkwork_knowledgebase_{service_name}=debug"))
    });

    let fmt_layer = if json_logs {
        tracing_subscriber::fmt::layer()
            .json()
            .with_current_span(false)
            .with_span_list(false)
            .boxed()
    } else {
        tracing_subscriber::fmt::layer().boxed()
    };

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .with(telemetry)
        .try_init()?;

    tracing::info!(
        service = service_name,
        "knowledgebase otel tracing initialized"
    );
    Ok(())
}

#[cfg(not(feature = "otel"))]
pub fn init_otel_tracing(
    _service_name: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Err("sdkwork-knowledgebase-observability compiled without `otel` feature".into())
}

#[cfg(test)]
mod tests {
    use super::otlp_traces_endpoint;

    #[test]
    fn appends_the_traces_signal_path_to_a_base_endpoint() {
        assert_eq!(
            otlp_traces_endpoint("http://otel-collector.monitoring.svc.cluster.local:4318"),
            "http://otel-collector.monitoring.svc.cluster.local:4318/v1/traces",
        );
        assert_eq!(
            otlp_traces_endpoint("http://collector:4318/"),
            "http://collector:4318/v1/traces",
        );
    }

    #[test]
    fn keeps_an_already_complete_traces_url_and_falls_back_when_unset() {
        assert_eq!(
            otlp_traces_endpoint("https://collector.example/otlp/v1/traces"),
            "https://collector.example/otlp/v1/traces",
        );
        assert_eq!(otlp_traces_endpoint("  "), "http://127.0.0.1:4318/v1/traces");
    }
}
