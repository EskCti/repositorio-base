use std::net::SocketAddr;

use api::{config::Settings, router, telemetry, AppState};

/// Migrações embutidas no binário (PEND-006: `sqlx::migrate!` no boot, sem
/// `sqlx-cli` no runtime). O caminho é relativo ao `CARGO_MANIFEST_DIR`
/// (`crates/api`), apontando para o `migrations/` da raiz do workspace.
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let settings = Settings::from_env()?;
    telemetry::init(&settings.observability)?;
    telemetry::metrics::configure_global_buckets(&settings.observability.latency_buckets);
    telemetry::metrics::configure_service_name(&settings.observability.service_name);
    let db = sqlx::PgPool::connect(&settings.database_url).await?;

    MIGRATOR.run(&db).await?;
    tracing::info!("migrations applied");

    if std::env::var("SHOWCASE_SEED_ON_BOOT").ok().as_deref() == Some("1") {
        use std::sync::Arc;

        use api::modules::showcase::application::seed_showcase::SeedShowcaseUseCase;
        use api::modules::showcase::domain::ports::ShowcaseEntryRepository;
        use api::modules::showcase::infrastructure::ShowcaseSqlxRepository;

        let repository: Arc<dyn ShowcaseEntryRepository> =
            Arc::new(ShowcaseSqlxRepository::new(db.clone()));
        match SeedShowcaseUseCase::new(repository).execute().await {
            Ok(count) => tracing::info!(count, "showcase seed applied"),
            Err(errors) => tracing::error!(?errors, "showcase seed failed"),
        }
    }

    let gateway = api::modules::gateway::GatewayRuntime::from_settings(
        settings.gateway.clone(),
        settings.redis_url.as_deref(),
    );
    let bulk = api::modules::bulk::BulkRuntime::from_pool(settings.bulk.clone(), db.clone());
    if let Some(runner) = &bulk.runner {
        match runner.recover_interrupted().await {
            Ok(count) => tracing::info!(count, "bulk interrupted jobs recovered"),
            Err(errors) => tracing::error!(?errors, "bulk recovery failed"),
        }
    }
    let flags = api::modules::flags::FlagsRuntime::from_pool(settings.flags.clone(), db.clone());
    let pdf = api::modules::pdf::PdfRuntime::new(settings.pdf.clone());
    let pricing = api::modules::ml_pricing::PricingRuntime::new(settings.pricing.clone());
    let showcase = api::modules::showcase::ShowcaseRuntime::new(settings.showcase.clone());
    let state = AppState {
        db,
        auth: settings.auth_config(),
        gateway,
        bulk,
        flags,
        pdf,
        pricing,
        showcase,
    };
    let app = router(state);

    let addr: SocketAddr = settings.bind_addr.parse()?;
    tracing::info!("listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
