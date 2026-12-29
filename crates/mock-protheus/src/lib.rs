//! Mock do ERP Protheus (RF-014, DEC-009).
//!
//! Crate **isolado** do domínio: simula endpoints REST do Protheus com dados
//! estáticos e realistas, sem qualquer credencial real. No MVP é
//! *Separate Ways*; no R1 o Gateway consome via ACL. No EP-106 também demonstra
//! idempotência de pedidos e validação fiscal simulada.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

type SharedState = Arc<Mutex<MockState>>;

#[derive(Debug)]
struct MockState {
    orders: HashMap<String, StoredOrder>,
    next_order_seq: u64,
}

#[derive(Debug)]
struct StoredOrder {
    payload: Value,
    order: Value,
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            orders: HashMap::new(),
            next_order_seq: 2,
        }
    }
}

/// Roteador do mock. Exposto como `lib` para testes e reuso.
pub fn router() -> Router {
    Router::new()
        .route("/mock/protheus/pedidos", get(pedidos).post(create_order))
        .route("/mock/protheus/clientes", get(clientes))
        .route("/mock/protheus/fiscal/validar", post(validate_fiscal))
        .with_state(Arc::new(Mutex::new(MockState::default())))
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

fn error_response(status: StatusCode, errors: Vec<String>) -> Response {
    (status, Json(json!({ "errors": errors }))).into_response()
}

/// `POST /mock/protheus/pedidos` — criação idempotente por `Idempotency-Key`.
async fn create_order(
    State(state): State<SharedState>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Response {
    let mut errors = Vec::new();
    let key = headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if key.is_none() {
        errors.push("Idempotency-Key header is required".to_string());
    }

    let payload = match payload {
        Ok(Json(value)) => Some(value),
        Err(rejection) => {
            errors.push(format!("invalid JSON payload: {}", rejection.body_text()));
            None
        }
    };
    if let Some(value) = payload.as_ref() {
        validate_order_payload(value, &mut errors);
    }
    if !errors.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, errors);
    }

    let key = key.expect("validated idempotency key");
    let payload = payload.expect("validated payload");
    let mut guard = state.lock().unwrap_or_else(|poison| poison.into_inner());

    if let Some(stored) = guard.orders.get(&key) {
        if stored.payload == payload {
            let mut response = (StatusCode::OK, Json(stored.order.clone())).into_response();
            response.headers_mut().insert(
                HeaderName::from_static("idempotent-replay"),
                HeaderValue::from_static("true"),
            );
            return response;
        }
        return error_response(
            StatusCode::CONFLICT,
            vec!["Idempotency-Key reused with a different payload".to_string()],
        );
    }

    guard.next_order_seq += 1;
    let numero = format!("C{:06}", guard.next_order_seq);
    let total = order_total(&payload);
    let order = json!({
        "numero": numero,
        "filial": "01",
        "cliente": payload["cliente"],
        "loja": payload["loja"],
        "data_emissao": "2026-12-29",
        "valor_total": total,
        "status": "Pendente",
        "itens": payload["itens"],
    });
    guard.orders.insert(
        key,
        StoredOrder {
            payload,
            order: order.clone(),
        },
    );
    (StatusCode::CREATED, Json(order)).into_response()
}

fn validate_order_payload(payload: &Value, errors: &mut Vec<String>) {
    let object = payload.as_object();
    let cliente_ok = object
        .and_then(|map| map.get("cliente"))
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    if !cliente_ok {
        errors.push("cliente is required".to_string());
    }
    let loja_ok = object
        .and_then(|map| map.get("loja"))
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    if !loja_ok {
        errors.push("loja is required".to_string());
    }

    let items = object
        .and_then(|map| map.get("itens"))
        .and_then(Value::as_array);
    match items {
        Some(items) if !items.is_empty() => {
            for (index, item) in items.iter().enumerate() {
                let item_object = item.as_object();
                let product_ok = item_object
                    .and_then(|map| map.get("produto"))
                    .and_then(Value::as_str)
                    .is_some_and(|value| !value.trim().is_empty());
                if !product_ok {
                    errors.push(format!("itens[{index}].produto is required"));
                }
                let quantity_ok = item_object
                    .and_then(|map| map.get("quantidade"))
                    .and_then(Value::as_u64)
                    .is_some_and(|value| value > 0);
                if !quantity_ok {
                    errors.push(format!("itens[{index}].quantidade must be positive"));
                }
                let price_ok = item_object
                    .and_then(|map| map.get("preco_unitario"))
                    .and_then(Value::as_f64)
                    .is_some_and(|value| value.is_finite() && value > 0.0);
                if !price_ok {
                    errors.push(format!("itens[{index}].preco_unitario must be positive"));
                }
            }
        }
        _ => errors.push("itens must contain at least one item".to_string()),
    }
}

fn order_total(payload: &Value) -> f64 {
    payload["itens"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    let quantity = item["quantidade"].as_u64().unwrap_or(0) as f64;
                    let price = item["preco_unitario"].as_f64().unwrap_or(0.0);
                    quantity * price
                })
                .sum()
        })
        .unwrap_or(0.0)
}

/// `POST /mock/protheus/fiscal/validar` — validação fiscal simulada.
///
/// Os dados (`NCM`, `EAN`, `CSOSN`) são sempre fornecidos pela fonte; o mock
/// nunca preenche valores padrão.
async fn validate_fiscal(payload: Result<Json<Value>, JsonRejection>) -> Response {
    let payload = match payload {
        Ok(Json(value)) => value,
        Err(rejection) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                vec![format!("invalid JSON payload: {}", rejection.body_text())],
            );
        }
    };

    let mut errors = Vec::new();
    let ncm = validate_digits_field(&payload, "ncm", &[8], "8", &mut errors);
    let ean = validate_digits_field(
        &payload,
        "ean",
        &[8, 12, 13, 14],
        "8, 12, 13 or 14",
        &mut errors,
    );
    let csosn = validate_digits_field(&payload, "csosn", &[3], "3", &mut errors);

    if !errors.is_empty() {
        return error_response(StatusCode::UNPROCESSABLE_ENTITY, errors);
    }

    (
        StatusCode::OK,
        Json(json!({
            "status": "Aprovado",
            "ncm": ncm.unwrap_or_default(),
            "ean": ean.unwrap_or_default(),
            "csosn": csosn.unwrap_or_default(),
        })),
    )
        .into_response()
}

fn validate_digits_field(
    payload: &Value,
    field: &str,
    allowed_lengths: &[usize],
    expected_description: &str,
    errors: &mut Vec<String>,
) -> Option<String> {
    let value = payload
        .as_object()
        .and_then(|map| map.get(field))
        .and_then(Value::as_str)
        .map(str::trim);
    match value {
        None => {
            errors.push(format!("{field} is required"));
            None
        }
        Some("") => {
            errors.push(format!("{field} is required"));
            None
        }
        Some(raw)
            if raw.chars().all(|c| c.is_ascii_digit()) && allowed_lengths.contains(&raw.len()) =>
        {
            Some(raw.to_string())
        }
        Some(_) => {
            errors.push(format!("{field} must have {expected_description} digits"));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{header, Method, Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn send(
        app: &Router,
        method: Method,
        path: &str,
        body: Option<Value>,
        idempotency_key: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut builder = Request::builder().method(method).uri(path);
        if let Some(key) = idempotency_key {
            builder = builder.header("Idempotency-Key", key);
        }
        let request = match body {
            Some(body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&body).unwrap()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        };
        send_request(app, request).await
    }

    async fn send_raw(
        app: &Router,
        method: Method,
        path: &str,
        raw_body: &str,
    ) -> (StatusCode, HeaderMap, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(raw_body.to_string()))
            .unwrap();
        send_request(app, request).await
    }

    async fn send_request(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, headers, body)
    }

    fn sample_order() -> Value {
        json!({
            "cliente": "000001",
            "loja": "01",
            "itens": [{
                "produto": "PA1001",
                "descricao": "Plano",
                "quantidade": 2,
                "preco_unitario": 100.0
            }]
        })
    }

    #[tokio::test]
    async fn pedidos_returns_ok_with_expected_shape() {
        let app = router();
        let (status, _, json) = send(&app, Method::GET, "/mock/protheus/pedidos", None, None).await;
        assert_eq!(status, StatusCode::OK);
        let pedidos = json["pedidos"].as_array().expect("pedidos array");
        assert!(!pedidos.is_empty());
        assert!(pedidos[0]["numero"].is_string());
        assert!(pedidos[0]["cliente"].is_string());
        assert!(pedidos[0]["itens"].is_array());
    }

    #[tokio::test]
    async fn clientes_returns_ok_with_expected_shape() {
        let app = router();
        let (status, _, json) =
            send(&app, Method::GET, "/mock/protheus/clientes", None, None).await;
        assert_eq!(status, StatusCode::OK);
        let clientes = json["clientes"].as_array().expect("clientes array");
        assert!(!clientes.is_empty());
        assert!(clientes[0]["codigo"].is_string());
        assert!(clientes[0]["nome"].is_string());
        assert!(clientes[0]["cnpj"].is_string());
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let app = router();
        let response = app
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

    #[tokio::test]
    async fn create_order_is_idempotent_and_replays_same_resource() {
        let app = router();
        let payload = sample_order();
        let (first_status, first_headers, first_body) = send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(payload.clone()),
            Some("key-1"),
        )
        .await;
        assert_eq!(first_status, StatusCode::CREATED);
        assert!(first_headers.get("idempotent-replay").is_none());
        let numero = first_body["numero"].as_str().expect("numero");
        assert_eq!(numero, "C000003");
        assert_eq!(first_body["status"], "Pendente");
        assert_eq!(first_body["valor_total"], 200.0);

        let (replay_status, replay_headers, replay_body) = send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(payload),
            Some("key-1"),
        )
        .await;
        assert_eq!(replay_status, StatusCode::OK);
        assert_eq!(
            replay_headers
                .get("idempotent-replay")
                .and_then(|value| value.to_str().ok()),
            Some("true")
        );
        assert_eq!(replay_body["numero"], numero);
        assert_eq!(replay_body, first_body);
    }

    #[tokio::test]
    async fn create_order_rejects_key_reuse_with_different_payload() {
        let app = router();
        send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(sample_order()),
            Some("key-conflict"),
        )
        .await;
        let mut different = sample_order();
        different["cliente"] = "000002".into();
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(different),
            Some("key-conflict"),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let errors = body["errors"].as_array().expect("errors");
        assert!(!errors.is_empty());
        assert!(errors[0].as_str().unwrap().contains("different payload"));
    }

    #[tokio::test]
    async fn create_order_requires_key_and_valid_payload_accumulating_errors() {
        let app = router();
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(json!({ "cliente": " ", "loja": "", "itens": [] })),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let errors = body["errors"].as_array().expect("errors");
        let messages: Vec<&str> = errors.iter().filter_map(Value::as_str).collect();
        assert!(messages.iter().any(|msg| msg.contains("Idempotency-Key")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("cliente is required")));
        assert!(messages.iter().any(|msg| msg.contains("loja is required")));
        assert!(messages.iter().any(|msg| msg.contains("at least one item")));
    }

    #[tokio::test]
    async fn create_order_validates_items_and_accumulates_errors() {
        let app = router();
        let payload = json!({
            "cliente": "000001",
            "loja": "01",
            "itens": [
                { "produto": "", "quantidade": 0, "preco_unitario": 0 },
                { "produto": "PA1001", "quantidade": -1, "preco_unitario": -5 }
            ]
        });
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/pedidos",
            Some(payload),
            Some("key-invalid"),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let errors = body["errors"].as_array().expect("errors");
        let messages: Vec<&str> = errors.iter().filter_map(Value::as_str).collect();
        assert!(messages.iter().any(|msg| msg.contains("itens[0].produto")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("itens[0].quantidade")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("itens[0].preco_unitario")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("itens[1].quantidade")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("itens[1].preco_unitario")));
    }

    #[tokio::test]
    async fn create_order_rejects_invalid_json() {
        let app = router();
        let (status, _, body) =
            send_raw(&app, Method::POST, "/mock/protheus/pedidos", "{ not-json").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let messages: Vec<&str> = body["errors"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(messages
            .iter()
            .any(|msg| msg.contains("invalid JSON payload")));
    }

    #[tokio::test]
    async fn fiscal_validation_accepts_valid_data_and_echoes_values() {
        let app = router();
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/fiscal/validar",
            Some(json!({
                "ncm": "12345678",
                "ean": "7891234567895",
                "csosn": "102"
            })),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "Aprovado");
        assert_eq!(body["ncm"], "12345678");
        assert_eq!(body["ean"], "7891234567895");
        assert_eq!(body["csosn"], "102");
    }

    #[tokio::test]
    async fn fiscal_validation_rejects_missing_fields_without_inventing_values() {
        let app = router();
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/fiscal/validar",
            Some(json!({})),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let errors = body["errors"].as_array().expect("errors");
        assert_eq!(errors.len(), 3);
        let messages: Vec<&str> = errors.iter().filter_map(Value::as_str).collect();
        assert!(messages.iter().any(|msg| msg.contains("ncm is required")));
        assert!(messages.iter().any(|msg| msg.contains("ean is required")));
        assert!(messages.iter().any(|msg| msg.contains("csosn is required")));
        assert!(body.get("ncm").is_none());
    }

    #[tokio::test]
    async fn fiscal_validation_rejects_invalid_formats_and_partial_payload() {
        let app = router();
        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/fiscal/validar",
            Some(json!({ "ncm": "123", "ean": "123", "csosn": "12" })),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let messages: Vec<&str> = body["errors"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(messages.iter().any(|msg| msg.contains("ncm must have 8")));
        assert!(messages
            .iter()
            .any(|msg| msg.contains("ean must have 8, 12, 13 or 14")));
        assert!(messages.iter().any(|msg| msg.contains("csosn must have 3")));

        let (status, _, body) = send(
            &app,
            Method::POST,
            "/mock/protheus/fiscal/validar",
            Some(json!({ "ncm": "12345678", "ean": "", "csosn": "12" })),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let messages: Vec<&str> = body["errors"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(messages.len(), 2);
        assert!(messages.iter().any(|msg| msg.contains("ean is required")));
        assert!(messages.iter().any(|msg| msg.contains("csosn must have 3")));
    }

    #[tokio::test]
    async fn fiscal_validation_rejects_invalid_json_and_accepts_alternate_ean_lengths() {
        let app = router();
        let (status, _, body) = send_raw(
            &app,
            Method::POST,
            "/mock/protheus/fiscal/validar",
            "bad-json",
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["errors"][0]
            .as_str()
            .unwrap()
            .contains("invalid JSON payload"));

        for ean in [
            "12345678",
            "123456789012",
            "1234567890123",
            "12345678901234",
        ] {
            let (status, _, body) = send(
                &app,
                Method::POST,
                "/mock/protheus/fiscal/validar",
                Some(json!({ "ncm": "12345678", "ean": ean, "csosn": "102" })),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "ean {ean} should be accepted");
            assert_eq!(body["ean"], ean);
        }
    }
}
