pub mod handlers;

use axum::routing::{post, put};
use axum::Router;

use crate::AppState;

/// Rotas do BC-01 Catalog (protegidas por Bearer JWT — DEC-018).
pub fn catalog_routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", post(handlers::create_project))
        .route("/api/projects/{id}", put(handlers::update_project))
        .route(
            "/api/projects/{id}/archive",
            post(handlers::archive_project),
        )
}
