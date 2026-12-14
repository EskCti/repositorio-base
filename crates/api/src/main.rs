use std::net::SocketAddr;

use api::{config::Settings, router, AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Migrações embutidas no binário (PEND-006: `sqlx::migrate!` no boot, sem
/// `sqlx-cli` no runtime). O caminho é relativo ao `CARGO_MANIFEST_DIR`
/// (`crates/api`), apontando para o `migrations/` da raiz do workspace.
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let settings = Settings::from_env()?;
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

    let state = AppState {
        db,
        auth: settings.auth_config(),
    };
    let app = router(state);

    let addr: SocketAddr = settings.bind_addr.parse()?;
    tracing::info!("listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
