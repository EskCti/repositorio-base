pub mod handlers;

use axum::routing::{get, post};
use axum::Router;

use crate::AppState;

/// Rotas do módulo PDF (EP-104): relatórios autenticados em streaming.
pub fn pdf_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/pdf/reports/portfolio",
            get(handlers::generate_portfolio_pdf_report),
        )
        .route(
            "/api/pdf/reports/custom",
            post(handlers::generate_custom_pdf_report),
        )
}
