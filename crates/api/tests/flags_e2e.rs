//! E2E HTTP do EP-103 Feature Flags contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! A maior parte do fluxo usa cache desativado (TTL 0); o cenário final valida
//! `X-Cache` MISS/HIT e invalidação com TTL > 0 em um runtime próprio.

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use api::config::{AuthConfig, FlagsSettings};
use api::modules::flags::domain::rollout_bucket;
use api::modules::flags::FlagsRuntime;
use api::modules::identity::domain::ports::TokenIssuer;
use api::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};
use api::modules::identity::infrastructure::JwtTokenIssuer;

const SECRET: &str = "flags-e2e-secret-value-with-enough-length";

fn token_for(sub: Uuid, role: Role) -> String {
    let user = User::restore(
        UserId::new(sub),
        UserName::try_new("Flags User").expect("name"),
        Email::try_new("flags@example.com").expect("email"),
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

fn build_app(pool: sqlx::PgPool, cache_ttl_seconds: u64) -> Router {
    let flags = FlagsRuntime::from_pool(FlagsSettings { cache_ttl_seconds }, pool.clone());
    api::router(api::AppState {
        db: pool,
        auth: AuthConfig {
            jwt_secret: SECRET.into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags,
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
}

struct HttpResult {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

async fn send(app: &Router, request: Request<Body>) -> HttpResult {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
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
    HttpResult {
        status,
        headers,
        body,
    }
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

fn cache_header(result: &HttpResult) -> &str {
    result
        .headers
        .get("x-cache")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
}

#[tokio::test]
async fn flags_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping flags e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM feature_flags")
        .execute(&pool)
        .await?;
    api::telemetry::metrics::reset();

    let app = build_app(pool.clone(), 0);
    let admin = Uuid::new_v4();
    let member = Uuid::new_v4();
    let admin_token = token_for(admin, Role::Admin);
    let member_token = token_for(member, Role::Member);

    // --- 401 sem token ---
    for (method, uri) in [
        (Method::GET, "/api/flags"),
        (Method::POST, "/api/flags"),
        (
            Method::GET,
            "/api/flags/evaluate/production/checkout-v2?subject=alice",
        ),
    ] {
        let result = send(&app, request(method, uri, None, None)).await;
        assert_eq!(result.status, StatusCode::UNAUTHORIZED, "{uri}");
        assert!(result.body["errors"].is_array());
    }

    // --- 403 member em create/update/archive ---
    let missing_id = Uuid::new_v4();
    let create_payload = json!({
        "key": "checkout-v2",
        "environment": "production",
        "name": "Checkout V2",
        "description": "Nova experiência",
        "enabled": true,
        "rollout_percentage": 100,
        "target_subjects": []
    });
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&member_token),
        create_payload.clone(),
    )
    .await;
    assert_eq!(result.status, StatusCode::FORBIDDEN);
    assert_eq!(result.body["errors"][0], "forbidden");

    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{missing_id}"),
        Some(&member_token),
        json!({"enabled": false}),
    )
    .await;
    assert_eq!(result.status, StatusCode::FORBIDDEN);

    let result = send(
        &app,
        request(
            Method::POST,
            &format!("/api/flags/{missing_id}/archive"),
            Some(&member_token),
            None,
        ),
    )
    .await;
    assert_eq!(result.status, StatusCode::FORBIDDEN);

    // --- 400 validação acumulada (3 erros) ---
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        json!({
            "key": "Invalid Key!",
            "environment": "production",
            "name": "",
            "enabled": true,
            "rollout_percentage": 150,
            "target_subjects": []
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    let errors = result.body["errors"].as_array().expect("errors");
    assert_eq!(errors.len(), 3);
    let messages: Vec<&str> = errors.iter().filter_map(|value| value.as_str()).collect();
    assert!(messages.iter().any(|msg| msg.contains("flag key")));
    assert!(messages.iter().any(|msg| msg.contains("flag name")));
    assert!(messages.iter().any(|msg| msg.contains("rollout")));

    // --- allowlist com duplicata (case-insensitive) ---
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        json!({
            "key": "dup-targets",
            "environment": "production",
            "name": "Dup Targets",
            "enabled": true,
            "rollout_percentage": 0,
            "target_subjects": ["Alice", " alice "]
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert!(result.body["errors"][0]
        .as_str()
        .expect("message")
        .contains("duplicate target subject"));

    // --- criar flag principal (201) ---
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        create_payload.clone(),
    )
    .await;
    assert_eq!(result.status, StatusCode::CREATED);
    let flag_id = result.body["id"].as_str().expect("flag id").to_string();
    assert_eq!(result.body["key"], "checkout-v2");
    assert_eq!(result.body["environment"], "production");
    assert_eq!(result.body["name"], "Checkout V2");
    assert_eq!(result.body["description"], "Nova experiência");
    assert_eq!(result.body["enabled"], true);
    assert_eq!(result.body["rollout_percentage"], 100);
    assert_eq!(result.body["status"], "active");
    assert_eq!(result.body["created_by"], admin.to_string());
    assert_eq!(result.body["updated_by"], admin.to_string());
    assert!(result.body["target_subjects"]
        .as_array()
        .unwrap()
        .is_empty());

    // --- duplicidade no mesmo ambiente (409) ---
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        create_payload,
    )
    .await;
    assert_eq!(result.status, StatusCode::CONFLICT);
    assert_eq!(result.body["errors"][0], "flag key already exists");

    // --- segunda flag para filtros ---
    let result = send_json(
        &app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        json!({
            "key": "dark-mode",
            "environment": "staging",
            "name": "Dark Mode",
            "enabled": true,
            "rollout_percentage": 50,
            "target_subjects": []
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::CREATED);

    // --- listagem, filtros, busca e paginação ---
    let result = get(&app, "/api/flags?page=1&per_page=20", Some(&admin_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["total"], 2);
    assert_eq!(result.body["items"].as_array().unwrap().len(), 2);
    assert_eq!(result.body["page"], 1);
    assert_eq!(result.body["per_page"], 20);

    let result = get(
        &app,
        "/api/flags?environment=production&status=active",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["total"], 1);
    assert_eq!(result.body["items"][0]["key"], "checkout-v2");

    let result = get(&app, "/api/flags?q=DARK", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["total"], 1);
    assert_eq!(result.body["items"][0]["key"], "dark-mode");

    let result = get(&app, "/api/flags?q=checkout", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["total"], 1);
    assert_eq!(result.body["items"][0]["key"], "checkout-v2");

    let result = get(&app, "/api/flags?page=1&per_page=1", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(result.body["total"], 2);
    let result = get(&app, "/api/flags?page=2&per_page=1", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["items"].as_array().unwrap().len(), 1);

    let result = get(&app, "/api/flags?status=unknown", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert_eq!(result.body["errors"][0], "invalid flag status");
    let result = get(&app, "/api/flags?environment=qa", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert_eq!(result.body["errors"][0], "invalid flag environment");

    // --- detalhe e 404 ---
    let result = get(&app, &format!("/api/flags/{flag_id}"), Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["key"], "checkout-v2");

    let result = get(
        &app,
        &format!("/api/flags/{}", Uuid::new_v4()),
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::NOT_FOUND);
    assert_eq!(result.body["errors"][0], "flag not found");

    // --- update parcial ---
    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({
            "name": "Checkout V2 Atualizado",
            "rollout_percentage": 50
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["name"], "Checkout V2 Atualizado");
    assert_eq!(result.body["rollout_percentage"], 50);
    assert_eq!(result.body["key"], "checkout-v2");
    assert_eq!(result.body["enabled"], true);

    // --- campos imutáveis (400) ---
    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({"key": "other-key", "environment": "staging"}),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    let errors = result.body["errors"].as_array().expect("errors");
    assert_eq!(errors.len(), 2);
    let messages: Vec<&str> = errors.iter().filter_map(|value| value.as_str()).collect();
    assert!(messages.contains(&"flag key is immutable"));
    assert!(messages.contains(&"flag environment is immutable"));
    let result = get(&app, &format!("/api/flags/{flag_id}"), Some(&admin_token)).await;
    assert_eq!(result.body["key"], "checkout-v2");
    assert_eq!(result.body["environment"], "production");

    // --- avaliação: FlagNotFound ---
    let result = get(
        &app,
        "/api/flags/evaluate/production/missing-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["key"], "missing-flag");
    assert_eq!(result.body["environment"], "production");
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "FlagNotFound");
    assert_eq!(cache_header(&result), "MISS");

    // --- avaliação: rollout determinístico com subject ---
    let alice_bucket = rollout_bucket("production", "checkout-v2", "alice");
    let bob_bucket = rollout_bucket("production", "checkout-v2", "bob");
    assert_ne!(alice_bucket < 50, bob_bucket < 50);

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=alice",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["enabled"], alice_bucket < 50);
    assert_eq!(
        result.body["reason"],
        if alice_bucket < 50 {
            "RolloutIncluded"
        } else {
            "RolloutExcluded"
        }
    );
    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=bob",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["enabled"], bob_bucket < 50);
    assert_eq!(
        result.body["reason"],
        if bob_bucket < 50 {
            "RolloutIncluded"
        } else {
            "RolloutExcluded"
        }
    );
    // determinismo
    let repeated = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=bob",
        Some(&member_token),
    )
    .await;
    assert_eq!(repeated.body, result.body);

    // --- avaliação: rollout intermediário sem subject ---
    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "SubjectRequired");

    // --- target match (case-insensitive) ---
    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({"rollout_percentage": 0, "target_subjects": ["vip-user"]}),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["target_subjects"], json!(["vip-user"]));

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=VIP-USER",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], true);
    assert_eq!(result.body["reason"], "TargetMatch");

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=other",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "RolloutExcluded");

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "RolloutExcluded");

    // --- flag desabilitada ---
    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({"enabled": false}),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["enabled"], false);

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=vip-user",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "FlagDisabled");

    // --- reabilitar com rollout 100 e limpar descrição ---
    let result = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({"enabled": true, "rollout_percentage": 100, "target_subjects": [], "description": ""}),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert!(result.body["description"].is_null());

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], true);
    assert_eq!(result.body["reason"], "RolloutIncluded");

    // --- histórico paginado (6 mutações) ---
    let result = get(
        &app,
        &format!("/api/flags/{flag_id}/history?page=1&per_page=2"),
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["total"], 5);
    assert_eq!(result.body["items"].as_array().unwrap().len(), 2);
    assert_eq!(result.body["items"][0]["action"], "updated");
    assert_eq!(result.body["items"][0]["actor_id"], admin.to_string());
    assert!(result.body["items"][0]["snapshot"]["description"].is_null());
    assert_eq!(result.body["items"][0]["snapshot"]["key"], "checkout-v2");

    let result = get(
        &app,
        &format!("/api/flags/{flag_id}/history?page=3&per_page=2"),
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(result.body["items"][0]["action"], "created");

    let result = get(
        &app,
        &format!("/api/flags/{}/history", Uuid::new_v4()),
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::NOT_FOUND);

    // --- arquivamento + conflitos ---
    let result = send(
        &app,
        request(
            Method::POST,
            &format!("/api/flags/{flag_id}/archive"),
            Some(&admin_token),
            None,
        ),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.body["status"], "archived");

    let repeated = send(
        &app,
        request(
            Method::POST,
            &format!("/api/flags/{flag_id}/archive"),
            Some(&admin_token),
            None,
        ),
    )
    .await;
    assert_eq!(repeated.status, StatusCode::CONFLICT);
    assert_eq!(repeated.body["errors"][0], "flag is archived");

    let update_archived = send_json(
        &app,
        Method::PUT,
        &format!("/api/flags/{flag_id}"),
        Some(&admin_token),
        json!({"name": "Não pode"}),
    )
    .await;
    assert_eq!(update_archived.status, StatusCode::CONFLICT);
    assert_eq!(update_archived.body["errors"][0], "flag is archived");

    let result = get(
        &app,
        "/api/flags/evaluate/production/checkout-v2?subject=vip-user",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["enabled"], false);
    assert_eq!(result.body["reason"], "FlagArchived");

    let result = get(
        &app,
        &format!("/api/flags/{flag_id}/history?page=1&per_page=20"),
        Some(&member_token),
    )
    .await;
    assert_eq!(result.body["total"], 6);
    assert_eq!(result.body["items"][0]["action"], "archived");
    assert_eq!(result.body["items"][5]["action"], "created");

    // --- filtros após arquivamento ---
    let result = get(&app, "/api/flags?status=archived", Some(&member_token)).await;
    assert_eq!(result.body["total"], 1);
    assert_eq!(result.body["items"][0]["key"], "checkout-v2");
    let result = get(&app, "/api/flags?status=active", Some(&member_token)).await;
    assert_eq!(result.body["total"], 1);
    assert_eq!(result.body["items"][0]["key"], "dark-mode");

    // --- OpenAPI ---
    let docs = get(&app, "/api-docs/openapi.json", None).await;
    assert_eq!(docs.status, StatusCode::OK);
    for path in [
        "/api/flags",
        "/api/flags/{id}",
        "/api/flags/{id}/archive",
        "/api/flags/{id}/history",
        "/api/flags/evaluate/{environment}/{key}",
    ] {
        let operations = docs.body["paths"][path]
            .as_object()
            .unwrap_or_else(|| panic!("missing path {path}"));
        for operation in operations.values() {
            let security = operation["security"].as_array().expect("security array");
            assert!(security
                .iter()
                .any(|entry| entry.get("bearer_auth").is_some()));
        }
    }

    // --- métricas ---
    let (status, metrics) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(metrics.contains("feature_flag_evaluations_total{result=\"enabled\"}"));
    assert!(metrics.contains("feature_flag_evaluations_total{result=\"disabled\"}"));
    assert!(metrics.contains("feature_flags_changes_total{action=\"created\"} 2"));
    assert!(metrics.contains("feature_flags_changes_total{action=\"updated\"}"));
    assert!(metrics.contains("feature_flags_changes_total{action=\"archived\"} 1"));

    // --- cache MISS/HIT e invalidação (TTL > 0, runtime próprio) ---
    let cached_app = build_app(pool.clone(), 30);
    let result = send_json(
        &cached_app,
        Method::POST,
        "/api/flags",
        Some(&admin_token),
        json!({
            "key": "cache-flag",
            "environment": "staging",
            "name": "Cache Flag",
            "enabled": true,
            "rollout_percentage": 100,
            "target_subjects": []
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::CREATED);
    let cache_flag_id = result.body["id"]
        .as_str()
        .expect("cache flag id")
        .to_string();

    let first = get(
        &cached_app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(first.body["enabled"], true);
    assert_eq!(first.body["reason"], "RolloutIncluded");
    assert_eq!(cache_header(&first), "MISS");

    let second = get(
        &cached_app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(second.status, StatusCode::OK);
    assert_eq!(second.body["enabled"], true);
    assert_eq!(cache_header(&second), "HIT");

    let updated = send_json(
        &cached_app,
        Method::PUT,
        &format!("/api/flags/{cache_flag_id}"),
        Some(&admin_token),
        json!({"enabled": false}),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK);

    let after_update = get(
        &cached_app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(after_update.status, StatusCode::OK);
    assert_eq!(after_update.body["enabled"], false);
    assert_eq!(after_update.body["reason"], "FlagDisabled");
    assert_eq!(cache_header(&after_update), "MISS");

    let after_update_hit = get(
        &cached_app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(after_update_hit.headers.get("x-cache").unwrap(), "HIT");
    assert_eq!(after_update_hit.body["reason"], "FlagDisabled");

    // --- cache desativado (TTL 0): sempre MISS mesmo com flag existente ---
    let first_uncached = get(
        &app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(cache_header(&first_uncached), "MISS");
    let second_uncached = get(
        &app,
        "/api/flags/evaluate/staging/cache-flag",
        Some(&member_token),
    )
    .await;
    assert_eq!(cache_header(&second_uncached), "MISS");

    Ok(())
}
