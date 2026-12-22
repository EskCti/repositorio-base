use axum::routing::{get, post};
use axum::Router;

use crate::AppState;

pub mod handlers;

/// Rotas do módulo Feature Flags protegidas por Bearer JWT (DEC-018).
pub fn flags_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/flags",
            get(handlers::list_flags).post(handlers::create_flag),
        )
        .route(
            "/api/flags/evaluate/{environment}/{key}",
            get(handlers::evaluate_flag),
        )
        .route(
            "/api/flags/{id}",
            get(handlers::get_flag).put(handlers::update_flag),
        )
        .route("/api/flags/{id}/archive", post(handlers::archive_flag))
        .route("/api/flags/{id}/history", get(handlers::list_flag_history))
}
