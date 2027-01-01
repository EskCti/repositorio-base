//! E2E HTTP da trilha Modernização Protheus (EP-106).
//!
//! Exige Postgres (`DATABASE_URL`). Sobe o `mock-protheus` real em porta efêmera
//! para a prova viva (contrato, idempotência e erro fiscal) e cobre o cenário de
//! mock indisponível sem 500 + OpenAPI + métricas da rota.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use api::config::{AuthConfig, GatewaySettings};
use api::modules::gateway::GatewayRuntime;
use api::modules::showcase::application::seed_showcase::SeedShowcaseUseCase;
use api::modules::showcase::domain::ports::ShowcaseEntryRepository;
use api::modules::showcase::infrastructure::ShowcaseSqlxRepository;

fn request(method: Method, uri: &str, body: Option<&Value>) -> Request<Body> {
    let builder = Request::builder().method(method).uri(uri);
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(body).expect("body")))
            .expect("request"),
        None => builder.body(Body::empty()).expect("request"),
    }
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect")
        .to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, body)
}

async fn get_json(app: &Router, uri: &str) -> (StatusCode, Value) {
    send(app, request(Method::GET, uri, None)).await
}

async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(request(Method::GET, uri, None))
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

fn build_app(pool: sqlx::PgPool, mock_url: String) -> Router {
    api::router(api::AppState {
        db: pool,
        auth: AuthConfig {
            jwt_secret: "e2e-test-secret-value-with-32-chars".into(),
            jwt_ttl_minutes: 60,
        },
        gateway: GatewayRuntime::in_memory(GatewaySettings {
            mock_protheus_url: mock_url,
            ..GatewaySettings::default()
        }),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
}

#[tokio::test]
async fn protheus_track_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping protheus track e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM showcase_entries")
        .execute(&pool)
        .await?;

    let repository: Arc<dyn ShowcaseEntryRepository> =
        Arc::new(ShowcaseSqlxRepository::new(pool.clone()));
    let seed = SeedShowcaseUseCase::new(repository);
    assert_eq!(seed.execute().await.expect("seed"), 24);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let mock_addr = listener.local_addr()?;
    let mock_handle = tokio::spawn(async move {
        let _ = axum::serve(listener, mock_protheus::router()).await;
    });
    let app = build_app(pool.clone(), format!("http://{mock_addr}"));
    api::telemetry::metrics::reset();

    // --- Trilha pública com prova viva disponível ---
    let (status, body) = get_json(&app, "/api/protheus-track").await;
    assert_eq!(status, StatusCode::OK);
    let steps = body["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 4);
    let ideas: Vec<u64> = steps
        .iter()
        .map(|step| step["idea_number"].as_u64().expect("idea"))
        .collect();
    assert_eq!(ideas, vec![21, 22, 23, 24]);
    assert_eq!(steps[0]["title"], "API REST TLPP");
    assert_eq!(steps[1]["title"], "Portal do cliente");
    assert_eq!(steps[2]["title"], "Modernização strangler");
    assert_eq!(steps[3]["title"], "Integração Protheus × marketplaces");
    for (index, step) in steps.iter().enumerate() {
        let idea = 21 + index;
        assert_eq!(step["showcase_path"], format!("/showcase/{idea}"));
        assert_eq!(step["showcase_status"], "Planned");
        assert!(!step["problem"].as_str().expect("problem").is_empty());
        assert!(!step["proof"].as_str().expect("proof").is_empty());
        assert!(!step["method"].as_array().expect("method").is_empty());
    }
    let skills: std::collections::BTreeSet<String> = steps
        .iter()
        .flat_map(|step| {
            step["method"]
                .as_array()
                .expect("method")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    for expected in [
        "req-protheus-discovery",
        "req-protheus-migration-strategy",
        "backend-protheus-api-tlpp",
        "core-protheus-anticorruption",
        "test-protheus-contract",
    ] {
        assert!(skills.contains(expected), "missing skill {expected}");
    }

    let proof = &body["proof"];
    assert_eq!(proof["status"], "Available");
    assert_eq!(proof["contract"]["orders_status"], 200);
    assert_eq!(proof["contract"]["orders_count"], 2);
    assert_eq!(proof["contract"]["customers_status"], 200);
    assert_eq!(proof["contract"]["customers_count"], 2);
    assert_eq!(proof["contract"]["sample_order"], "C000001");
    assert_eq!(proof["idempotency"]["first_status"], 201);
    assert_eq!(proof["idempotency"]["replay_status"], 200);
    assert_eq!(proof["idempotency"]["same_resource"], true);
    assert_eq!(proof["fiscal_error"]["status"], 422);
    let fiscal_errors = proof["fiscal_error"]["errors"].as_array().expect("errors");
    assert_eq!(fiscal_errors.len(), 3);
    let messages: Vec<&str> = fiscal_errors.iter().filter_map(Value::as_str).collect();
    assert!(messages.iter().any(|msg| msg.contains("ncm is required")));
    assert!(messages.iter().any(|msg| msg.contains("ean is required")));
    assert!(messages.iter().any(|msg| msg.contains("csosn is required")));
    assert!(proof["errors"].as_array().expect("proof errors").is_empty());

    // --- OpenAPI contém a rota pública ---
    let (status, openapi) = get_json(&app, "/api-docs/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    let operation = &openapi["paths"]["/api/protheus-track"]["get"];
    assert!(operation.is_object());
    assert!(operation.get("security").is_none());
    assert!(openapi["components"]["schemas"]["ProtheusTrackOutDTO"].is_object());

    // --- Métricas contabilizam a rota ---
    let (status, metrics) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(metrics.contains("route=\"/api/protheus-track\""));

    // --- Mock indisponível → 200 com proof Unavailable (nunca 500) ---
    let closed_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let closed_addr = closed_listener.local_addr()?;
    drop(closed_listener);
    let unavailable_app = build_app(pool.clone(), format!("http://{closed_addr}"));
    let (status, body) = get_json(&unavailable_app, "/api/protheus-track").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["steps"].as_array().expect("steps").len(), 4);
    assert_eq!(body["proof"]["status"], "Unavailable");
    let errors = body["proof"]["errors"].as_array().expect("proof errors");
    assert!(!errors.is_empty());
    assert!(body["proof"]["contract"].is_null());

    // --- Sem entradas semeadas: catálogo curado continua retornando 4 passos ---
    sqlx::query("DELETE FROM showcase_entries")
        .execute(&pool)
        .await?;
    let (status, body) = get_json(&app, "/api/protheus-track").await;
    assert_eq!(status, StatusCode::OK);
    let steps = body["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 4);
    assert_eq!(steps[0]["title"], "API REST TLPP");
    assert!(steps.iter().all(|step| step["showcase_status"].is_null()));
    assert_eq!(body["proof"]["status"], "Available");

    mock_handle.abort();
    Ok(())
}
