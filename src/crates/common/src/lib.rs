//! Small helpers shared by every service: logging, env config, health
//! endpoints, a startup retry loop and graceful shutdown.

use std::{future::Future, time::Duration};

use axum::{
    Router,
    http::{HeaderMap, Request, StatusCode},
    routing::get,
};
use opentelemetry::{global, trace::TracerProvider};
use opentelemetry_http::{HeaderExtractor, HeaderInjector};
use opentelemetry_otlp::{Protocol, SpanExporter, WithExportConfig};
use opentelemetry_sdk::{Resource, propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tower_http::{
    classify::{ServerErrorsAsFailures, SharedClassifier},
    trace::{
        DefaultOnBodyChunk, DefaultOnEos, DefaultOnFailure, DefaultOnRequest, DefaultOnResponse,
        MakeSpan, TraceLayer,
    },
};
use tracing::{Level, Span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Keeps the trace exporter alive. Hold it in `main`: dropping it flushes the
/// spans that are still buffered.
pub struct TracingGuard(Option<SdkTracerProvider>);

impl Drop for TracingGuard {
    fn drop(&mut self) {
        if let Some(provider) = self.0.take() {
            let _ = provider.shutdown();
        }
    }
}

/// Logs to stdout, so `kubectl logs` shows it. The level comes from
/// `RUST_LOG` (default `info`), for example `RUST_LOG=debug` or
/// `RUST_LOG=info,sqlx=debug`.
///
/// When `OTEL_EXPORTER_OTLP_ENDPOINT` is set (for example
/// `http://signoz-otel-collector.signoz:4318`) the spans are also exported
/// over OTLP/HTTP, tagged with `service`, so SigNoz can show them. Without it
/// nothing is exported.
pub fn init_tracing(service: &str) -> TracingGuard {
    global::set_text_map_propagator(TraceContextPropagator::new());

    let provider = std::env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT").and_then(|_| {
        let exporter = SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .build()
            .inspect_err(|err| eprintln!("trace exporter disabled: {err}"))
            .ok()?;
        Some(
            SdkTracerProvider::builder()
                .with_batch_exporter(exporter)
                .with_resource(
                    Resource::builder()
                        .with_service_name(service.to_string())
                        .build(),
                )
                .build(),
        )
    });
    let otel_layer = provider.as_ref().map(|provider| {
        tracing_opentelemetry::layer().with_tracer(provider.tracer(service.to_string()))
    });

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout())),
        )
        .with(otel_layer)
        .init();
    TracingGuard(provider)
}

/// Starts the span of an incoming request as a child of the caller's span,
/// read from the `traceparent` header, so one trace spans the gateway and the
/// services behind it.
#[derive(Clone)]
pub struct RequestSpan;

impl<B> MakeSpan<B> for RequestSpan {
    fn make_span(&mut self, request: &Request<B>) -> Span {
        let span = tracing::info_span!(
            "request",
            http.method = %request.method(),
            http.path = request.uri().path(),
        );
        let parent = global::get_text_map_propagator(|propagator| {
            propagator.extract(&HeaderExtractor(request.headers()))
        });
        let _ = span.set_parent(parent);
        span
    }
}

/// Adds the current span to `headers` (`traceparent`), so the next service
/// continues the same trace. Call it on every outgoing HTTP request.
pub fn inject_trace_context(headers: &mut HeaderMap) {
    let context = Span::current().context();
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&context, &mut HeaderInjector(headers))
    });
}

type TraceLayerOf = TraceLayer<
    SharedClassifier<ServerErrorsAsFailures>,
    RequestSpan,
    DefaultOnRequest,
    DefaultOnResponse,
    DefaultOnBodyChunk,
    DefaultOnEos,
    DefaultOnFailure,
>;

/// Logs every request (method, path, status, latency) at `info` and opens its
/// span. Layer it on the business routes only: probes would add a line every
/// few seconds.
pub fn http_trace_layer() -> TraceLayerOf {
    TraceLayer::new_for_http()
        .make_span_with(RequestSpan)
        .on_response(DefaultOnResponse::new().level(Level::INFO))
        .on_failure(DefaultOnFailure::new().level(Level::ERROR))
}

/// Reads an environment variable, falling back to a default for local runs.
pub fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Reads a required environment variable, exiting with a clear message.
pub fn env_required(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("missing required environment variable {key}"))
}

/// `/healthz` (process is alive) and `/readyz` (ready to take traffic).
/// Services merge this into their router; Kubernetes probes and the
/// gateway's `/status` both use these.
pub fn health_routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/healthz", get(|| async { StatusCode::OK }))
        .route("/readyz", get(|| async { StatusCode::OK }))
}

/// Pods start in any order inside the cluster, so dependencies such as
/// Postgres or RabbitMQ may not be up yet. Retries `op` before giving up.
pub async fn retry<T, E, F, Fut>(what: &str, attempts: u32, mut op: F) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: std::fmt::Display,
{
    let mut attempt = 1;
    loop {
        match op().await {
            Ok(value) => return Ok(value),
            Err(err) if attempt >= attempts => return Err(err),
            Err(err) => {
                tracing::warn!("{what} not ready (attempt {attempt}/{attempts}): {err}");
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}

/// Resolves on Ctrl+C or SIGTERM, so `kubectl delete pod` stops cleanly.
pub async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
