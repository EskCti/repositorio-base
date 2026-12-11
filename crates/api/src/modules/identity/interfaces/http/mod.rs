pub mod auth_extractor;
pub mod error;
pub mod handlers;

use axum::routing::{get, post, put};
use axum::Router;

use crate::AppState;

/// Rotas do BC-03 Identity (públicas + protegidas por Bearer JWT).
pub fn identity_routes() -> Router<AppState> {
    Router::new()
        .route("/api/auth/register", post(handlers::register))
        .route("/api/auth/login", post(handlers::login))
        .route("/api/auth/logout", post(handlers::logout))
        .route(
            "/api/me",
            get(handlers::get_profile).put(handlers::update_profile),
        )
        .route("/api/me/password", put(handlers::change_password))
        .route(
            "/api/users",
            get(handlers::list_users).post(handlers::create_user),
        )
        .route("/api/users/{id}/role", put(handlers::assign_role))
}
