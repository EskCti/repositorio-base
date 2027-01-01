//! E2E HTTP do EP-107 Precificador Mercado Livre contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use api::config::{AuthConfig, PricingSettings};
use api::modules::identity::domain::ports::TokenIssuer;
use api::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};
use api::modules::identity::infrastructure::JwtTokenIssuer;
use api::modules::ml_pricing::PricingRuntime;

const SECRET: &str = "pricing-e2e-secret-value-with-enough-length";
static E2E_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const SAMPLE_CSV: &str = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-101,Organizador de Gaveta 4 Divisões,100.00,12,0,20.00,200.00,20,39249000,7891234567895,102\nSKU-102,Suporte de Celular Ajustável,50.00,0,4.00,10.00,71.11,10,,,102\nSKU-103,Kit Cabos USB-C 3un,0.00,10,0,0,100.00,20,123,123,12\nSKU-104,Caneca Térmica 500ml,40.00,10,0,0,130.00,20,39241000,7891234567895,\n";

fn token_for(sub: Uuid, role: Role) -> String {
    let user = User::restore(
        UserId::new(sub),
        UserName::try_new("Pricing User").expect("name"),
        Email::try_new("pricing@example.com").expect("email"),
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

fn build_app(pool: sqlx::PgPool, pricing_settings: PricingSettings) -> Router {
    api::router(api::AppState {
        db: pool,
        auth: AuthConfig {
            jwt_secret: SECRET.into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: PricingRuntime::new(pricing_settings),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
}

struct HttpResult {
    status: StatusCode,
    body: Value,
}

async fn send(app: &Router, request: Request<Body>) -> HttpResult {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    HttpResult { status, body }
}

fn request(method: Method, uri: &str, token: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    match body {
        Some(value) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(value.to_string()))
            .expect("request"),
        None => builder.body(Body::empty()).expect("request"),
    }
}

async fn get(app: &Router, uri: &str, token: Option<&str>) -> HttpResult {
    send(app, request(Method::GET, uri, token, None)).await
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> HttpResult {
    send(app, request(method, uri, token, Some(body))).await
}

async fn send_multipart(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    filename: &str,
    content: &str,
) -> HttpResult {
    let boundary = "----ml-pricing-e2e-boundary";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: text/csv\r\n\r\n{content}\r\n--{boundary}--\r\n"
    );
    let mut builder = Request::builder().method(Method::POST).uri(uri).header(
        header::CONTENT_TYPE,
        format!("multipart/form-data; boundary={boundary}"),
    );
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    send(app, builder.body(Body::from(body)).expect("request")).await
}

async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(uri)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect")
        .to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[allow(clippy::too_many_arguments)]
fn offer_payload(
    code: &str,
    supplier_cost_cents: i64,
    fee_percent_bps: i64,
    fee_fixed_cents: i64,
    shipping_cost_cents: i64,
    current_price_cents: i64,
    target_margin_bps: i64,
    tax_data: Option<Value>,
) -> Value {
    let mut payload = json!({
        "code": code,
        "title": format!("Oferta {code}"),
        "supplier_cost_cents": supplier_cost_cents,
        "fee_percent_bps": fee_percent_bps,
        "fee_fixed_cents": fee_fixed_cents,
        "shipping_cost_cents": shipping_cost_cents,
        "current_price_cents": current_price_cents,
        "target_margin_bps": target_margin_bps
    });
    if let Some(tax_data) = tax_data {
        payload["tax_data"] = tax_data;
    }
    payload
}

fn complete_tax() -> Value {
    json!({
        "ncm": "39249000",
        "ean": "7891234567895",
        "csosn": "102"
    })
}

async fn seed_pool() -> Option<sqlx::PgPool> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping ml_pricing e2e: DATABASE_URL not set");
            return None;
        }
    };
    let pool = sqlx::PgPool::connect(&database_url).await.expect("connect");
    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .expect("migrate");
    sqlx::query("DELETE FROM ml_pricing_offers")
        .execute(&pool)
        .await
        .expect("clear offers");
    Some(pool)
}

#[tokio::test]
async fn ml_pricing_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let _guard = E2E_LOCK.lock().await;
    let Some(pool) = seed_pool().await else {
        return Ok(());
    };
    api::telemetry::metrics::reset();
    let app = build_app(pool.clone(), PricingSettings::default());
    let token = token_for(Uuid::new_v4(), Role::Member);
    let invalid_token = "invalid-token";

    // --- 401 sem token / token inválido ---
    for (method, uri, payload) in [
        (Method::GET, "/api/pricing/offers", None),
        (
            Method::POST,
            "/api/pricing/offers",
            Some(offer_payload(
                "NOAUTH", 10_000, 0, 0, 0, 12_500, 2_000, None,
            )),
        ),
        (Method::GET, "/api/pricing/divergences", None),
        (
            Method::POST,
            "/api/pricing/simulate",
            Some(json!({
                "supplier_cost_cents": 10000,
                "fee_percent_bps": 0,
                "fee_fixed_cents": 0,
                "shipping_cost_cents": 0,
                "current_price_cents": 12500,
                "target_margin_bps": 2000
            })),
        ),
    ] {
        let result = send(&app, request(method, uri, None, payload)).await;
        assert_eq!(result.status, StatusCode::UNAUTHORIZED, "{uri}");
        assert!(result.body["errors"].is_array());
    }
    let result = get(&app, "/api/pricing/offers", Some(invalid_token)).await;
    assert_eq!(result.status, StatusCode::UNAUTHORIZED);
    assert!(result.body["errors"].is_array());

    // --- CRUD + validação acumulada (cenário H) ---
    let create = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload(
            " sku-001 ",
            10_000,
            0,
            0,
            0,
            12_500,
            2_000,
            Some(complete_tax()),
        ),
    )
    .await;
    assert_eq!(create.status, StatusCode::CREATED, "{:?}", create.body);
    assert_eq!(create.body["code"], "SKU-001");
    assert_eq!(create.body["status"], "Active");
    assert_eq!(create.body["pricing"]["you_receive_cents"], 12_500);
    assert_eq!(create.body["pricing"]["profit_cents"], 2_500);
    assert_eq!(create.body["pricing"]["margin_bps"], 2_000);
    assert_eq!(create.body["pricing"]["suggested_price_cents"], 12_500);
    assert_eq!(create.body["tax_data"]["ncm"], "39249000");
    let offer_id = create.body["id"].as_str().expect("id").to_string();

    let duplicate = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload(
            "sku-001",
            10_000,
            0,
            0,
            0,
            12_500,
            2_000,
            Some(complete_tax()),
        ),
    )
    .await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    assert!(duplicate.body["errors"].is_array());

    let invalid_fiscal = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload(
            "SKU-003",
            0,
            1_000,
            0,
            0,
            10_000,
            2_000,
            Some(json!({"ncm": "123", "ean": "123", "csosn": "12"})),
        ),
    )
    .await;
    assert_eq!(invalid_fiscal.status, StatusCode::BAD_REQUEST);
    let errors = invalid_fiscal.body["errors"].as_array().expect("errors");
    assert_eq!(errors.len(), 3);
    let messages = errors
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(messages.contains("ncm"));
    assert!(messages.contains("ean"));
    assert!(messages.contains("csosn"));

    let invalid_numbers = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload("SKU-NUM", -1, 10_001, -1, -1, 0, 10_001, None),
    )
    .await;
    assert_eq!(invalid_numbers.status, StatusCode::BAD_REQUEST);
    assert!(invalid_numbers.body["errors"].as_array().unwrap().len() >= 6);

    let list = get(&app, "/api/pricing/offers", Some(&token)).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body["total"], 1);
    assert_eq!(list.body["page"], 1);
    assert_eq!(list.body["per_page"], 20);
    assert_eq!(list.body["items"][0]["code"], "SKU-001");
    assert_eq!(list.body["items"][0]["margin_bps"], 2_000);

    let filtered = get(
        &app,
        "/api/pricing/offers?code=sku&status=Active",
        Some(&token),
    )
    .await;
    assert_eq!(filtered.status, StatusCode::OK);
    assert_eq!(filtered.body["total"], 1);

    for uri in [
        "/api/pricing/offers?status=bad",
        "/api/pricing/offers?severity=bad",
        "/api/pricing/offers?page=0",
        "/api/pricing/offers?per_page=101",
    ] {
        let result = get(&app, uri, Some(&token)).await;
        assert_eq!(result.status, StatusCode::BAD_REQUEST, "{uri}");
        assert!(result.body["errors"].is_array());
    }

    let detail = get(
        &app,
        &format!("/api/pricing/offers/{offer_id}"),
        Some(&token),
    )
    .await;
    assert_eq!(detail.status, StatusCode::OK);
    assert_eq!(detail.body["pricing"]["suggested_price_cents"], 12_500);
    assert!(detail.body["divergences"].as_array().is_some());

    let updated = send_json(
        &app,
        Method::PUT,
        &format!("/api/pricing/offers/{offer_id}"),
        Some(&token),
        offer_payload(
            "SKU-001",
            10_000,
            0,
            0,
            0,
            15_000,
            2_000,
            Some(complete_tax()),
        ),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK);
    assert_eq!(updated.body["current_price_cents"], 15_000);
    assert_eq!(updated.body["pricing"]["profit_cents"], 5_000);

    let deleted = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/pricing/offers/{offer_id}"),
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    let after_delete = get(
        &app,
        &format!("/api/pricing/offers/{offer_id}"),
        Some(&token),
    )
    .await;
    assert_eq!(after_delete.status, StatusCode::NOT_FOUND);
    assert!(after_delete.body["errors"].is_array());
    let delete_missing = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/pricing/offers/{offer_id}"),
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(delete_missing.status, StatusCode::NOT_FOUND);

    // --- Simulação A/B/C/E/F e erro D ---
    let simulations = [
        (
            json!({"supplier_cost_cents":10000,"fee_percent_bps":0,"fee_fixed_cents":0,"shipping_cost_cents":0,"current_price_cents":12500,"target_margin_bps":2000}),
            (12_500, 2_500, 2_000, 12_500),
        ),
        (
            json!({"supplier_cost_cents":10000,"fee_percent_bps":1200,"fee_fixed_cents":0,"shipping_cost_cents":2000,"current_price_cents":20000,"target_margin_bps":2000}),
            (15_600, 5_600, 2_800, 17_647),
        ),
        (
            json!({"supplier_cost_cents":5000,"fee_percent_bps":0,"fee_fixed_cents":400,"shipping_cost_cents":1000,"current_price_cents":7111,"target_margin_bps":1000}),
            (5_711, 711, 1_000, 7_111),
        ),
        (
            json!({"supplier_cost_cents":10000,"fee_percent_bps":1000,"fee_fixed_cents":0,"shipping_cost_cents":2000,"current_price_cents":13000,"target_margin_bps":2000}),
            (9_700, -300, -231, 17_143),
        ),
        (
            json!({"supplier_cost_cents":10000,"fee_percent_bps":1000,"fee_fixed_cents":0,"shipping_cost_cents":0,"current_price_cents":14000,"target_margin_bps":2000}),
            (12_600, 2_600, 1_857, 14_286),
        ),
    ];
    for (payload, expected) in simulations {
        let result = send_json(
            &app,
            Method::POST,
            "/api/pricing/simulate",
            Some(&token),
            payload,
        )
        .await;
        assert_eq!(result.status, StatusCode::OK, "{:?}", result.body);
        assert_eq!(
            (
                result.body["you_receive_cents"].as_i64().unwrap(),
                result.body["profit_cents"].as_i64().unwrap(),
                result.body["margin_bps"].as_i64().unwrap(),
                result.body["suggested_price_cents"].as_i64().unwrap()
            ),
            expected
        );
    }
    let infeasible = send_json(
        &app,
        Method::POST,
        "/api/pricing/simulate",
        Some(&token),
        json!({"supplier_cost_cents":10000,"fee_percent_bps":6000,"fee_fixed_cents":0,"shipping_cost_cents":0,"current_price_cents":13000,"target_margin_bps":4000}),
    )
    .await;
    assert_eq!(infeasible.status, StatusCode::BAD_REQUEST);
    assert!(infeasible.body["errors"].is_array());

    // --- Divergências E/F/G ---
    let loss = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload("SKU-E", 10_000, 1_000, 0, 2_000, 13_000, 2_000, None),
    )
    .await;
    assert_eq!(loss.status, StatusCode::CREATED);
    let below = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload("SKU-F", 10_000, 1_000, 0, 0, 14_000, 2_000, None),
    )
    .await;
    assert_eq!(below.status, StatusCode::CREATED);
    let missing = send_json(
        &app,
        Method::POST,
        "/api/pricing/offers",
        Some(&token),
        offer_payload("SKU-G", 0, 0, 0, 0, 10_000, 2_000, None),
    )
    .await;
    assert_eq!(missing.status, StatusCode::CREATED);

    let divergences = get(&app, "/api/pricing/divergences", Some(&token)).await;
    assert_eq!(divergences.status, StatusCode::OK);
    assert!(divergences.body["total"].as_i64().unwrap() >= 5);
    let items = divergences.body["items"].as_array().expect("items");
    assert!(items.iter().any(|item| {
        item["code"] == "SKU-E" && item["kind"] == "Loss" && item["severity"] == "Critical"
    }));
    assert!(items.iter().any(|item| {
        item["code"] == "SKU-F"
            && item["kind"] == "MarginBelowTarget"
            && item["severity"] == "Medium"
    }));
    assert!(items.iter().any(|item| {
        item["code"] == "SKU-G" && item["kind"] == "MissingCost" && item["severity"] == "Medium"
    }));
    assert!(items.iter().any(|item| {
        item["code"] == "SKU-G" && item["kind"] == "MissingTaxData" && item["severity"] == "Low"
    }));

    let critical_loss = get(
        &app,
        "/api/pricing/divergences?severity=Critical&kind=Loss",
        Some(&token),
    )
    .await;
    assert_eq!(critical_loss.status, StatusCode::OK);
    assert_eq!(critical_loss.body["total"], 1);
    assert_eq!(critical_loss.body["items"][0]["code"], "SKU-E");

    let empty = get(
        &app,
        "/api/pricing/divergences?severity=Critical&kind=MissingCost",
        Some(&token),
    )
    .await;
    assert_eq!(empty.status, StatusCode::OK);
    assert_eq!(empty.body["total"], 0);
    assert!(empty.body["items"].as_array().unwrap().is_empty());

    let invalid_filter = get(
        &app,
        "/api/pricing/divergences?severity=bad&kind=bad",
        Some(&token),
    )
    .await;
    assert_eq!(invalid_filter.status, StatusCode::BAD_REQUEST);

    // --- Importação CSV (cenário H) + upsert + 400 ---
    let import = send_multipart(
        &app,
        "/api/pricing/import",
        Some(&token),
        "ofertas.csv",
        SAMPLE_CSV,
    )
    .await;
    assert_eq!(import.status, StatusCode::OK, "{:?}", import.body);
    assert_eq!(import.body["total_rows"], 4);
    assert_eq!(import.body["accepted_rows"], 3);
    assert_eq!(import.body["rejected_rows"], 1);
    let import_errors = import.body["errors"].as_array().expect("errors");
    assert_eq!(import_errors.len(), 3);
    assert!(import_errors.iter().all(|error| error["line"] == 4));
    let fields = import_errors
        .iter()
        .filter_map(|error| error["field"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(fields, vec!["ncm", "ean", "csosn"]);

    let imported_list = get(&app, "/api/pricing/offers?code=SKU-102", Some(&token)).await;
    assert_eq!(imported_list.status, StatusCode::OK);
    assert_eq!(imported_list.body["total"], 1);
    assert_eq!(imported_list.body["items"][0]["code"], "SKU-102");
    let imported_id = imported_list.body["items"][0]["id"]
        .as_str()
        .expect("id")
        .to_string();
    let imported_detail = get(
        &app,
        &format!("/api/pricing/offers/{imported_id}"),
        Some(&token),
    )
    .await;
    assert_eq!(imported_detail.status, StatusCode::OK);
    assert!(imported_detail.body["tax_data"]["ncm"].is_null());
    assert!(imported_detail.body["tax_data"]["ean"].is_null());
    assert_eq!(imported_detail.body["tax_data"]["csosn"], "102");

    let upsert_csv = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-102,Oferta Atualizada,55.00,0,4.00,10.00,80.00,10,,,102\n";
    let upsert = send_multipart(
        &app,
        "/api/pricing/import",
        Some(&token),
        "upsert.csv",
        upsert_csv,
    )
    .await;
    assert_eq!(upsert.status, StatusCode::OK);
    assert_eq!(upsert.body["accepted_rows"], 1);
    let upserted_list = get(&app, "/api/pricing/offers?code=SKU-102", Some(&token)).await;
    assert_eq!(upserted_list.body["total"], 1);
    assert_eq!(upserted_list.body["items"][0]["title"], "Oferta Atualizada");

    let bad_header = send_multipart(
        &app,
        "/api/pricing/import",
        Some(&token),
        "bad.csv",
        "wrong,header\n1,2\n",
    )
    .await;
    assert_eq!(bad_header.status, StatusCode::BAD_REQUEST);
    assert!(bad_header.body["errors"].is_array());

    // --- Limites configuráveis: 413 (bytes) e 400 (linhas) ---
    let tiny_bytes_app = build_app(
        pool.clone(),
        PricingSettings {
            import_max_bytes: 50,
            import_max_rows: 100,
        },
    );
    let too_large = send_multipart(
        &tiny_bytes_app,
        "/api/pricing/import",
        Some(&token),
        "large.csv",
        SAMPLE_CSV,
    )
    .await;
    assert_eq!(too_large.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(too_large.body["errors"].is_array());

    let tiny_rows_app = build_app(
        pool.clone(),
        PricingSettings {
            import_max_bytes: PricingSettings::default().import_max_bytes,
            import_max_rows: 1,
        },
    );
    let two_rows_csv = "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn\nSKU-201,Oferta 1,10.00,0,0,0,20.00,10,,,\nSKU-202,Oferta 2,10.00,0,0,0,20.00,10,,,\n";
    let too_many_rows = send_multipart(
        &tiny_rows_app,
        "/api/pricing/import",
        Some(&token),
        "rows.csv",
        two_rows_csv,
    )
    .await;
    assert_eq!(too_many_rows.status, StatusCode::BAD_REQUEST);
    assert!(too_many_rows.body["errors"].is_array());

    // --- OpenAPI / docs e métricas ---
    let (docs_status, docs_body) = get_text(&app, "/api-docs/openapi.json").await;
    assert_eq!(docs_status, StatusCode::OK);
    let doc: Value = serde_json::from_str(&docs_body).expect("openapi json");
    for path in [
        "/api/pricing/offers",
        "/api/pricing/offers/{id}",
        "/api/pricing/simulate",
        "/api/pricing/import",
        "/api/pricing/divergences",
    ] {
        assert!(doc["paths"][path].is_object(), "missing path {path}");
    }
    let tags = doc["paths"]["/api/pricing/offers"]["post"]["tags"]
        .as_array()
        .expect("tags");
    assert!(tags.iter().any(|tag| tag == "ml-pricing"));
    assert!(doc["components"]["securitySchemes"]["bearer_auth"].is_object());

    let (metrics_status, metrics_body) = get_text(&app, "/metrics").await;
    assert_eq!(metrics_status, StatusCode::OK);
    assert!(metrics_body.contains("pricing_offers_changes_total"));
    assert!(metrics_body.contains("pricing_divergences_detected_total"));
    assert!(metrics_body.contains("pricing_import_rows_total"));

    Ok(())
}

#[tokio::test]
async fn ml_pricing_critical_flow_import_panel_detail_simulate_divergences(
) -> Result<(), Box<dyn std::error::Error>> {
    let _guard = E2E_LOCK.lock().await;
    let Some(pool) = seed_pool().await else {
        return Ok(());
    };
    api::telemetry::metrics::reset();
    let app = build_app(pool, PricingSettings::default());
    let token = token_for(Uuid::new_v4(), Role::Admin);

    let import = send_multipart(
        &app,
        "/api/pricing/import",
        Some(&token),
        "fluxo.csv",
        SAMPLE_CSV,
    )
    .await;
    assert_eq!(import.status, StatusCode::OK);
    assert_eq!(import.body["total_rows"], 4);
    assert_eq!(import.body["accepted_rows"], 3);
    assert_eq!(import.body["rejected_rows"], 1);

    let panel = get(&app, "/api/pricing/offers", Some(&token)).await;
    assert_eq!(panel.status, StatusCode::OK);
    assert_eq!(panel.body["total"], 3);
    let panel_items = panel.body["items"].as_array().expect("items");
    let first = panel_items
        .iter()
        .find(|item| item["code"] == "SKU-101")
        .expect("SKU-101 in panel");
    assert_eq!(first["margin_bps"], 2_800);
    assert_eq!(first["suggested_price_cents"], 17_647);
    let id = first["id"].as_str().expect("id").to_string();

    let detail = get(&app, &format!("/api/pricing/offers/{id}"), Some(&token)).await;
    assert_eq!(detail.status, StatusCode::OK);
    assert_eq!(detail.body["pricing"]["you_receive_cents"], 15_600);
    assert_eq!(detail.body["pricing"]["profit_cents"], 5_600);
    assert_eq!(detail.body["pricing"]["margin_bps"], 2_800);
    assert_eq!(detail.body["pricing"]["suggested_price_cents"], 17_647);

    let simulation = send_json(
        &app,
        Method::POST,
        "/api/pricing/simulate",
        Some(&token),
        json!({"supplier_cost_cents":10000,"fee_percent_bps":1200,"fee_fixed_cents":0,"shipping_cost_cents":2000,"current_price_cents":20000,"target_margin_bps":2000}),
    )
    .await;
    assert_eq!(simulation.status, StatusCode::OK);
    assert_eq!(simulation.body["suggested_price_cents"], 17_647);

    let divergences = get(&app, "/api/pricing/divergences", Some(&token)).await;
    assert_eq!(divergences.status, StatusCode::OK);
    let items = divergences.body["items"].as_array().expect("items");
    assert!(items
        .iter()
        .any(|item| item["code"] == "SKU-102" && item["kind"] == "MissingTaxData"));
    assert!(items
        .iter()
        .any(|item| item["code"] == "SKU-104" && item["kind"] == "MissingTaxData"));

    let (metrics_status, metrics_body) = get_text(&app, "/metrics").await;
    assert_eq!(metrics_status, StatusCode::OK);
    assert!(metrics_body.contains("pricing_import_rows_total{result=\"accepted\"} 3"));
    assert!(metrics_body.contains("pricing_import_rows_total{result=\"rejected\"} 1"));
    assert!(metrics_body.contains("pricing_divergences_detected_total{kind=\"MissingTaxData\"}"));

    Ok(())
}
