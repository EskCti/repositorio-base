use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::Router;

use crate::config::PricingSettings;
use crate::AppState;

pub mod handlers;

/// Rotas do precificador protegidas por Bearer JWT (RN-018/DEC-027).
pub fn pricing_routes(settings: &PricingSettings) -> Router<AppState> {
    let max_body_bytes = settings.import_max_bytes.saturating_add(64 * 1024);
    Router::new()
        .route(
            "/api/pricing/offers",
            get(handlers::list_offers).post(handlers::create_offer),
        )
        .route(
            "/api/pricing/offers/{id}",
            get(handlers::get_offer)
                .put(handlers::update_offer)
                .delete(handlers::delete_offer),
        )
        .route("/api/pricing/simulate", post(handlers::simulate_pricing))
        .route(
            "/api/pricing/import",
            post(handlers::import_offers).layer(DefaultBodyLimit::max(max_body_bytes)),
        )
        .route("/api/pricing/divergences", get(handlers::list_divergences))
}
