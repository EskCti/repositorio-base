use crate::AppState;
use axum::{routing::get, Json, Router};
use serde_json::json;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

#[utoipa::path(
    tag = "health",
    get,
    path = "/health",
    responses((status = 200, description = "Status da API"))
)]
pub async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}
