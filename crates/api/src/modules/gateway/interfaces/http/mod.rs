pub mod handlers;

use axum::routing::get;
use axum::Router;

use crate::AppState;

/// Rotas do Gateway R1: consultas autenticadas ao Protheus mock.
pub fn gateway_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/gateway/protheus/pedidos",
            get(handlers::get_protheus_orders),
        )
        .route(
            "/api/gateway/protheus/clientes",
            get(handlers::get_protheus_customers),
        )
}
