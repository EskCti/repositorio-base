use axum::extract::DefaultBodyLimit;
use axum::routing::get;
use axum::Router;

use crate::config::BulkSettings;
use crate::AppState;

pub mod handlers;

/// Rotas do módulo Bulk Process protegidas por Bearer JWT (DEC-018).
///
/// O limite do corpo é ligeiramente superior ao limite do arquivo para
/// comportar o envelope multipart; a checagem exata ocorre no use case.
pub fn bulk_routes(settings: &BulkSettings) -> Router<AppState> {
    let max_body_bytes = settings.max_file_bytes.saturating_add(64 * 1024);
    Router::new()
        .route(
            "/api/bulk/jobs",
            get(handlers::list_bulk_jobs).post(handlers::create_bulk_job),
        )
        .route("/api/bulk/jobs/{id}", get(handlers::get_bulk_job))
        .route(
            "/api/bulk/jobs/{id}/errors",
            get(handlers::list_bulk_job_errors),
        )
        .layer(DefaultBodyLimit::max(max_body_bytes))
}
