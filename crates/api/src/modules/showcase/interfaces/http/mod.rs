pub mod handlers;

use axum::routing::get;
use axum::Router;

use crate::AppState;

/// Rotas do BC-02 Showcase: leitura pública e edição protegida (DEC-018).
pub fn showcase_routes() -> Router<AppState> {
    Router::new()
        .route("/api/showcase", get(handlers::list_showcase))
        .route(
            "/api/showcase/{idea}",
            get(handlers::get_showcase_entry).put(handlers::update_showcase_entry),
        )
        .route("/api/protheus-track", get(handlers::get_protheus_track))
}
