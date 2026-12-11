pub mod config;
pub mod modules;

use axum::Router;
use sqlx::PgPool;

/// Container de dependências compartilhado da aplicação.
///
/// O `AppState` carrega apenas dependências transversais (ex.: `PgPool`).
/// Cada BC cria seus repositórios sob demanda — não injetamos
/// `Arc<dyn Repo>` por módulo (ver PLANO-MESTRE §4).
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

/// Monta o roteador raiz da API.
///
/// `router` recebe o estado e devolve um `Router` já pronto para o
/// `axum::serve` (estado aplicado via `with_state`).
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(modules::health::routes())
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

    #[tokio::test]
    async fn health_returns_ok_without_touching_db() {
        // `connect_lazy` não abre conexão: o handler de /health não usa o banco.
        let db = sqlx::PgPool::connect_lazy(
            "postgres://postgres:postgres@localhost:5432/portfolio_base",
        )
        .expect("lazy pool");

        let response = router(AppState { db })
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
