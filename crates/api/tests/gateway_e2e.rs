//! E2E HTTP do Gateway R1 (EP-101) sem Postgres/Redis externos.
//!
//! Sobe o `mock-protheus` em porta efêmera, usa store in-memory no Gateway e
//! emite JWTs HS256 via Identity.

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

use api::config::{AuthConfig, GatewaySettings};
use api::modules::gateway::GatewayRuntime;
use api::modules::identity::domain::ports::TokenIssuer;
use api::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};
use api::modules::identity::infrastructure::JwtTokenIssuer;

const SECRET: &str = "gateway-e2e-secret-value-with-32-chars";

fn token_for(sub: Uuid, role: Role) -> String {
    let user = User::restore(
        UserId::new(sub),
        UserName::try_new("Gateway User").expect("name"),
        Email::try_new("gateway@example.com").expect("email"),
        PasswordHash::new("hash").expect("hash"),
        role,
        UserStatus::Active,
        Utc::now(),
    );
    JwtTokenIssuer::new(SECRET, 60)
        .issue(&user)
        .expect("token")
        .token
}

fn build_app(mock_url: String, settings: GatewaySettings) -> Router {
    let db =
        sqlx::PgPool::connect_lazy("postgres://postgres:postgres@localhost:5432/portfolio_base")
            .expect("lazy pool");
    api::router(api::AppState {
        db,
        auth: AuthConfig {
            jwt_secret: SECRET.into(),
            jwt_ttl_minutes: 60,
        },
        gateway: GatewayRuntime::in_memory(GatewaySettings {
            mock_protheus_url: mock_url,
            ..settings
        }),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect")
        .to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn get_json(app: &Router, uri: &str, token: Option<&str>) -> (StatusCode, HeaderMap, Value) {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let (status, headers, body) = send(app, builder.body(Body::empty()).expect("request")).await;
    let json = serde_json::from_str(&body).unwrap_or(Value::Null);
    (status, headers, json)
}

async fn spawn_mock_protheus() -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock");
    let addr = listener.local_addr().expect("local addr");
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, mock_protheus::router()).await;
    });
    (format!("http://{addr}"), handle)
}

fn base_settings() -> GatewaySettings {
    GatewaySettings {
        mock_protheus_url: String::new(),
        rate_limit_max: 10,
        rate_limit_window_seconds: 60,
        cache_ttl_seconds: 30,
    }
}

#[tokio::test]
async fn gateway_http_flow() {
    let (mock_url, mock_server) = spawn_mock_protheus().await;
    let app = build_app(mock_url.clone(), base_settings());
    api::telemetry::metrics::reset();

    // --- 401 sem token ---
    let (status, _, body) = get_json(&app, "/api/gateway/protheus/pedidos", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["errors"].is_array());

    // --- 200 com ACL + cache MISS→HIT ---
    let user_a = Uuid::new_v4();
    let token_a = token_for(user_a, Role::Admin);
    let (status, headers, body) =
        get_json(&app, "/api/gateway/protheus/pedidos", Some(&token_a)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("x-cache").unwrap(), "MISS");
    assert_eq!(body["page"], 1);
    assert_eq!(body["total_pages"], 1);
    let order = &body["orders"][0];
    assert_eq!(order["number"], "C000001");
    assert_eq!(order["branch"], "01");
    assert_eq!(order["customer_code"], "000001");
    assert_eq!(order["store"], "01");
    assert_eq!(order["issue_date"], "2026-12-01");
    assert_eq!(order["total_value"], 15400.50);
    assert_eq!(order["status"], "Aprovado");
    assert_eq!(order["items"][0]["product_code"], "PA1001");
    assert_eq!(
        order["items"][0]["description"],
        "Plano de Manutencao Anual"
    );
    assert_eq!(order["items"][0]["quantity"], 10);
    assert_eq!(order["items"][0]["unit_price"], 1540.05);

    let (status, headers, second) =
        get_json(&app, "/api/gateway/protheus/pedidos", Some(&token_a)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("x-cache").unwrap(), "HIT");
    assert_eq!(second, body);

    let (status, headers, customers) =
        get_json(&app, "/api/gateway/protheus/clientes", Some(&token_a)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("x-cache").unwrap(), "MISS");
    let first_customer = &customers["customers"][0];
    assert_eq!(first_customer["code"], "000001");
    assert_eq!(first_customer["store"], "01");
    assert_eq!(first_customer["name"], "ACME Industria e Comercio LTDA");
    assert_eq!(first_customer["tax_id"], "12.345.678/0001-90");
    assert_eq!(first_customer["city"], "Sao Paulo");
    assert_eq!(first_customer["state"], "SP");
    assert_eq!(first_customer["status"], "Ativo");

    let (status, headers, _) =
        get_json(&app, "/api/gateway/protheus/clientes", Some(&token_a)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("x-cache").unwrap(), "HIT");

    // --- 429 + Retry-After e isolamento por usuário ---
    let limited_app = build_app(
        mock_url.clone(),
        GatewaySettings {
            rate_limit_max: 1,
            ..base_settings()
        },
    );
    let user_b = Uuid::new_v4();
    let token_b = token_for(user_b, Role::Member);
    let user_c = Uuid::new_v4();
    let token_c = token_for(user_c, Role::Admin);

    let (status, _, _) = get_json(
        &limited_app,
        "/api/gateway/protheus/pedidos",
        Some(&token_b),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = get_json(
        &limited_app,
        "/api/gateway/protheus/pedidos",
        Some(&token_b),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["errors"][0], "rate limit exceeded");
    let retry_after: u64 = headers
        .get(header::RETRY_AFTER)
        .expect("retry-after header")
        .to_str()
        .expect("retry-after str")
        .parse()
        .expect("retry-after int");
    assert!(retry_after >= 1);

    let (status, _, _) = get_json(
        &limited_app,
        "/api/gateway/protheus/pedidos",
        Some(&token_c),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // --- 502 quando upstream falha ---
    let broken_app = build_app("http://127.0.0.1:1".into(), base_settings());
    let token_d = token_for(Uuid::new_v4(), Role::Member);
    let (status, _, body) =
        get_json(&broken_app, "/api/gateway/protheus/pedidos", Some(&token_d)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["errors"][0], "upstream unavailable");

    // --- OpenAPI contém o Gateway com bearer_auth ---
    let (status, _, doc) = get_json(&app, "/api-docs/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    let orders_path = &doc["paths"]["/api/gateway/protheus/pedidos"]["get"];
    assert!(orders_path.is_object());
    assert!(orders_path["security"]
        .as_array()
        .expect("security")
        .iter()
        .any(|entry| entry.get("bearer_auth").is_some()));
    assert!(doc["paths"]["/api/gateway/protheus/clientes"]["get"].is_object());
    assert!(doc["components"]["schemas"]["OrdersPageOutDTO"].is_object());
    assert!(doc["components"]["schemas"]["CustomersPageOutDTO"].is_object());

    // --- Métricas contabilizam a rota do Gateway ---
    let request = Request::builder()
        .uri("/metrics")
        .body(Body::empty())
        .expect("metrics request");
    let (status, _, metrics) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        metrics.contains(
            "http_requests_total{method=\"GET\",route=\"/api/gateway/protheus/pedidos\",status=\"200\"}"
        ),
        "missing gateway counter:\n{metrics}"
    );

    mock_server.abort();
}

#[tokio::test]
async fn gateway_propagates_traceparent_to_upstream() {
    use std::sync::{Arc, Mutex};

    let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let capture_slot = captured.clone();
    let app_upstream = Router::new().route(
        "/mock/protheus/pedidos",
        axum::routing::get(move |headers: HeaderMap| {
            let slot = capture_slot.clone();
            async move {
                let traceparent = headers
                    .get("traceparent")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_string);
                *slot.lock().expect("capture lock") = traceparent;
                axum::Json(serde_json::json!({
                    "pagina": 1,
                    "total_paginas": 1,
                    "pedidos": []
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind capture upstream");
    let addr = listener.local_addr().expect("addr");
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app_upstream).await;
    });

    let gateway_app = build_app(format!("http://{addr}"), base_settings());
    let token = token_for(Uuid::new_v4(), Role::Member);
    let incoming_traceparent = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/gateway/protheus/pedidos")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("traceparent", incoming_traceparent)
        .body(Body::empty())
        .expect("request");
    let (status, headers, body) = send(&gateway_app, request).await;
    server.abort();

    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(headers.get("x-cache").unwrap(), "MISS");
    assert_eq!(
        headers
            .get("x-trace-id")
            .and_then(|value| value.to_str().ok()),
        Some("4bf92f3577b34da6a3ce929d0e0e4736")
    );
    let forwarded = captured
        .lock()
        .expect("capture lock")
        .clone()
        .expect("upstream received traceparent");
    let parsed = api::telemetry::trace_context::parse_traceparent(&forwarded)
        .expect("forwarded traceparent valid");
    assert_eq!(parsed.trace_id, "4bf92f3577b34da6a3ce929d0e0e4736");
    assert_eq!(parsed.parent_id.len(), 16);
    assert_ne!(parsed.parent_id, "00f067aa0ba902b7");
    assert!(parsed
        .parent_id
        .bytes()
        .all(|byte| byte.is_ascii_hexdigit()));
    assert!(parsed.parent_id.bytes().any(|byte| byte != b'0'));
}
