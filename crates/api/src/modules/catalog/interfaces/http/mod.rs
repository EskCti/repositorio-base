pub mod handlers;

use axum::routing::{delete, get, post, put};
use axum::Router;

use crate::AppState;

/// Rotas do BC-01 Catalog (protegidas por Bearer JWT — DEC-018).
pub fn catalog_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/projects",
            get(handlers::list_projects).post(handlers::create_project),
        )
        .route(
            "/api/projects/{id}",
            get(handlers::get_project).put(handlers::update_project),
        )
        .route(
            "/api/projects/{id}/archive",
            post(handlers::archive_project),
        )
        .route(
            "/api/projects/{id}/teams",
            post(handlers::link_project_team),
        )
        .route(
            "/api/projects/{id}/teams/{team_id}",
            delete(handlers::unlink_project_team),
        )
        .route(
            "/api/projects/{id}/techs",
            post(handlers::link_project_technology),
        )
        .route(
            "/api/projects/{id}/techs/{tech_id}",
            delete(handlers::unlink_project_technology),
        )
        .route(
            "/api/teams",
            get(handlers::list_teams).post(handlers::create_team),
        )
        .route(
            "/api/teams/{id}",
            get(handlers::get_team).put(handlers::update_team),
        )
        .route("/api/teams/{id}/members", post(handlers::add_member))
        .route(
            "/api/teams/{id}/members/{member_id}",
            delete(handlers::remove_member),
        )
        .route(
            "/api/teams/{id}/members/{member_id}/role",
            put(handlers::change_member_role),
        )
        .route(
            "/api/technologies",
            get(handlers::list_technologies).post(handlers::create_technology),
        )
        .route("/api/health-dashboard", get(handlers::get_health_dashboard))
}
