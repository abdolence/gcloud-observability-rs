//! The shortest useful setup: `tracing` spans exported to Cloud Trace through OTLP, with every
//! event correlated to the span it happened in.
//!
//! `APP_MODE` (default `development`) picks the log sink. `development` prints console lines
//! and also sends the entries over OTLP, so a run from a laptop shows the correlated entries in
//! the Google Cloud console with no logging agent. `production` writes Cloud Logging JSON lines
//! to stdout, which the Cloud Logging agent of GKE, Cloud Run and GCE collects.
//!
//! Run with:
//!
//! ```sh
//! PROJECT_ID=your-project cargo run --example quickstart --features logs-otlp
//! PROJECT_ID=your-project APP_MODE=production cargo run --example quickstart --features logs-otlp
//! ```

use gcloud_observability::ids::LogId;
use gcloud_observability::logs::GcpCloudLoggingLayerBuilder;
use gcloud_observability::otlp::GcpOtlpExporterBuilder;
use tracing::{info, info_span};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{EnvFilter, Registry};

// ANCHOR: app-mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppMode {
    Development,
    Production,
}

impl AppMode {
    fn from_env() -> Self {
        match std::env::var("APP_MODE").as_deref() {
            Ok("production") => AppMode::Production,
            _ => AppMode::Development,
        }
    }
}
// ANCHOR_END: app-mode

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let google_project_id = std::env::var("PROJECT_ID")?;
    let mode = AppMode::from_env();

    // ANCHOR: setup
    let otlp = GcpOtlpExporterBuilder::new(google_project_id.clone()).with_resource(
        opentelemetry_sdk::Resource::builder()
            .with_service_name("quickstart-example")
            .build(),
    );
    let tracer_provider = otlp.create_provider().await?;
    let tracer = otlp.install(&tracer_provider);

    // The Cloud Logging layer has one sink per mode: OTLP in development, JSON lines on stdout in
    // production. Development also prints every event to the terminal, so a run from a laptop
    // shows the entries locally. A real service picks one sink: JSON where an agent collects
    // stdout, OTLP where none does. `Option<Layer>` is itself a `Layer`, so the console layer
    // needs no branch when it is composed below.
    let logs = GcpCloudLoggingLayerBuilder::new(google_project_id);

    let logger_provider = match mode {
        AppMode::Development => Some(otlp.create_logger_provider().await?),
        AppMode::Production => None,
    };

    let cloud_logging_layer = match &logger_provider {
        Some(provider) => logs
            .with_otel_logger_provider(provider, LogId::new("gcloud-observability-example")?)
            .build()?,
        None => logs.build()?,
    };

    let console_layer = (mode == AppMode::Development).then(tracing_subscriber::fmt::layer);

    // The OpenTelemetry layer goes before the logging layers: they read the span context it
    // attaches, and see only what is registered ahead of them.
    let subscriber = Registry::default()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .with(console_layer)
        .with(cloud_logging_layer);
    tracing::subscriber::set_global_default(subscriber)?;
    // ANCHOR_END: setup

    info_span!("handle_request", order_id = "order-42").in_scope(|| {
        info!("labels.tenant" = "acme", "Serving a request.");
        info_span!("load_order").in_scope(|| info!(rows = 3, "Loaded the order rows."));
    });

    // Both block until the batches are exported, so they need the multi-threaded runtime
    // `#[tokio::main]` starts.
    tracer_provider.shutdown()?;
    if let Some(logger_provider) = logger_provider {
        logger_provider.shutdown()?;
    }

    Ok(())
}
