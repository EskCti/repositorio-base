//! Mock do ERP Protheus (RF-014, DEC-009).
//!
//! Crate **isolado** do domínio: simula endpoints REST do Protheus com dados
//! estáticos e realistas, sem qualquer credencial real. No MVP é
//! *Separate Ways*; no R1 o Gateway consome via ACL.

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

/// Roteador do mock. Exposto como `lib` para testes e reuso.
pub fn router() -> Router {
    Router::new()
        .route("/mock/protheus/pedidos", get(pedidos))
        .route("/mock/protheus/clientes", get(clientes))
}

/// `GET /mock/protheus/pedidos` — pedidos de venda simulados.
pub async fn pedidos() -> Json<Value> {
    Json(json!({
        "pagina": 1,
        "total_paginas": 1,
        "pedidos": [
            {
                "numero": "C000001",
                "filial": "01",
                "cliente": "000001",
                "loja": "01",
                "data_emissao": "2026-12-01",
                "valor_total": 15400.50,
                "status": "Aprovado",
                "itens": [
                    {
                        "produto": "PA1001",
                        "descricao": "Plano de Manutencao Anual",
                        "quantidade": 10,
                        "preco_unitario": 1540.05
                    }
                ]
            },
            {
                "numero": "C000002",
                "filial": "01",
                "cliente": "000002",
                "loja": "01",
                "data_emissao": "2026-12-03",
                "valor_total": 8200.00,
                "status": "Pendente",
                "itens": [
                    {
                        "produto": "PA2007",
                        "descricao": "Licenca Modulo Fiscal",
                        "quantidade": 4,
                        "preco_unitario": 2050.00
                    }
                ]
            }
        ]
    }))
}

/// `GET /mock/protheus/clientes` — clientes simulados.
pub async fn clientes() -> Json<Value> {
    Json(json!({
        "pagina": 1,
        "total_paginas": 1,
        "clientes": [
            {
                "codigo": "000001",
                "loja": "01",
                "nome": "ACME Industria e Comercio LTDA",
                "cnpj": "12.345.678/0001-90",
                "cidade": "Sao Paulo",
                "uf": "SP",
                "status": "Ativo"
            },
            {
                "codigo": "000002",
                "loja": "01",
                "nome": "Beta Logistica S.A.",
                "cnpj": "98.765.432/0001-10",
                "cidade": "Curitiba",
                "uf": "PR",
                "status": "Ativo"
            }
        ]
    }))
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

    async fn get_json(path: &str) -> (StatusCode, Value) {
        let response = router()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&body).unwrap();
        (status, json)
    }

    #[tokio::test]
    async fn pedidos_returns_ok_with_expected_shape() {
        let (status, json) = get_json("/mock/protheus/pedidos").await;
        assert_eq!(status, StatusCode::OK);
        let pedidos = json["pedidos"].as_array().expect("pedidos array");
        assert!(!pedidos.is_empty());
        assert!(pedidos[0]["numero"].is_string());
        assert!(pedidos[0]["cliente"].is_string());
        assert!(pedidos[0]["itens"].is_array());
    }

    #[tokio::test]
    async fn clientes_returns_ok_with_expected_shape() {
        let (status, json) = get_json("/mock/protheus/clientes").await;
        assert_eq!(status, StatusCode::OK);
        let clientes = json["clientes"].as_array().expect("clientes array");
        assert!(!clientes.is_empty());
        assert!(clientes[0]["codigo"].is_string());
        assert!(clientes[0]["nome"].is_string());
        assert!(clientes[0]["cnpj"].is_string());
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let response = router()
            .oneshot(
                Request::builder()
                    .uri("/mock/protheus/desconhecido")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
