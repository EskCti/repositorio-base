pub mod config;
pub mod modules;
pub mod openapi;
pub mod telemetry;

use axum::middleware;
use axum::Router;
use sqlx::PgPool;

use crate::config::AuthConfig;
use crate::modules::bulk::BulkRuntime;
use crate::modules::flags::FlagsRuntime;
use crate::modules::gateway::GatewayRuntime;
use crate::modules::ml_pricing::PricingRuntime;
use crate::modules::pdf::PdfRuntime;
use crate::modules::showcase::ShowcaseRuntime;

/// Container de dependências compartilhado da aplicação.
///
/// O `AppState` carrega apenas dependências transversais (`PgPool` + config de
/// autenticação). Cada BC cria seus adapters sob demanda a partir do pool — não
/// injetamos `Arc<dyn Repo>` por módulo (ver PLANO-MESTRE §4).
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub auth: AuthConfig,
    pub gateway: GatewayRuntime,
    pub bulk: BulkRuntime,
    pub flags: FlagsRuntime,
    pub pdf: PdfRuntime,
    pub pricing: PricingRuntime,
    pub showcase: ShowcaseRuntime,
}

/// Monta o roteador raiz da API.
///
/// `router` recebe o estado e devolve um `Router` já pronto para o
/// `axum::serve` (estado aplicado via `with_state`).
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(modules::health::routes())
        .merge(modules::identity::interfaces::http::identity_routes())
        .merge(modules::catalog::interfaces::http::catalog_routes())
        .merge(modules::showcase::interfaces::http::showcase_routes())
        .merge(modules::gateway::interfaces::http::gateway_routes())
        .merge(modules::bulk::interfaces::http::bulk_routes(
            &state.bulk.settings,
        ))
        .merge(modules::flags::interfaces::http::flags_routes())
        .merge(modules::pdf::interfaces::http::pdf_routes())
        .merge(modules::ml_pricing::interfaces::http::pricing_routes(
            &state.pricing.settings,
        ))
        .merge(openapi::routes())
        .merge(telemetry::routes())
        .layer(middleware::from_fn(telemetry::track_metrics))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_state() -> AppState {
        // `connect_lazy` não abre conexão: o handler de /health não usa o banco.
        let db = sqlx::PgPool::connect_lazy(
            "postgres://postgres:postgres@localhost:5432/portfolio_base",
        )
        .expect("lazy pool");
        AppState {
            db,
            auth: AuthConfig {
                jwt_secret: "test-secret".into(),
                jwt_ttl_minutes: 60,
            },
            gateway: GatewayRuntime::default(),
            bulk: BulkRuntime::default(),
            flags: FlagsRuntime::default(),
            pdf: PdfRuntime::default(),
            pricing: PricingRuntime::default(),
            showcase: ShowcaseRuntime::default(),
        }
    }

    #[tokio::test]
    async fn health_returns_ok_without_touching_db() {
        let response = router(test_state())
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
    }
}
