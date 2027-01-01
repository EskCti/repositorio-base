//! E2E HTTP do BC-03 Identity (EP-001) contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! Sem a variável, o teste é ignorado com mensagem clara.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

fn request(method: Method, uri: &str, body: Option<&Value>, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::to_vec(body).expect("serialize body"),
            ))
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
        .expect("collect body")
        .to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, body)
}

async fn login(app: &Router, email: &str, password: &str) -> (StatusCode, Value) {
    send(
        app,
        request(
            Method::POST,
            "/api/auth/login",
            Some(&json!({ "email": email, "password": password })),
            None,
        ),
    )
    .await
}

#[tokio::test]
async fn identity_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping identity e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM users").execute(&pool).await?;

    let state = api::AppState {
        db: pool.clone(),
        auth: api::config::AuthConfig {
            jwt_secret: "e2e-test-secret-value-with-32-chars".into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    };
    let app = api::router(state);

    // --- Registro (201) + promoção a Admin no banco ---
    let admin_email = format!("admin-{}@example.com", uuid::Uuid::new_v4());
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "Admin User",
                "email": admin_email,
                "password": "AdminPass123"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    sqlx::query("UPDATE users SET role = 'Admin' WHERE email = $1")
        .bind(&admin_email)
        .execute(&pool)
        .await?;

    // --- Login admin (200) ---
    let (status, admin_login) = login(&app, &admin_email, "AdminPass123").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(admin_login["token_type"].as_str(), Some("Bearer"));
    let admin_token = admin_login["token"]
        .as_str()
        .expect("admin token")
        .to_string();

    // --- Logout (204, stateless) ---
    let (status, _) = send(&app, request(Method::POST, "/api/auth/logout", None, None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // --- Rota protegida com Bearer (200) ---
    let (status, me) = send(
        &app,
        request(Method::GET, "/api/me", None, Some(&admin_token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["email"].as_str(), Some(admin_email.as_str()));

    // --- Rota protegida sem Bearer (401 com {errors:[...]}) ---
    let (status, body) = send(&app, request(Method::GET, "/api/me", None, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["errors"]
        .as_array()
        .is_some_and(|errors| !errors.is_empty()));

    // --- Login com senha errada (401 genérico) ---
    let (status, body) = login(&app, &admin_email, "WrongPass123").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["errors"].as_array().is_some());

    // --- Registro de um member ---
    let member_email = format!("member-{}@example.com", uuid::Uuid::new_v4());
    let (status, member) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "Member User",
                "email": member_email,
                "password": "MemberPass123"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let member_id = member["id"].as_str().expect("member id").to_string();

    let (status, member_login) = login(&app, &member_email, "MemberPass123").await;
    assert_eq!(status, StatusCode::OK);
    let member_token = member_login["token"]
        .as_str()
        .expect("member token")
        .to_string();

    // --- Member bloqueado em /api/users (403 — RN-006) ---
    let (status, _) = send(
        &app,
        request(Method::GET, "/api/users", None, Some(&member_token)),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // --- Admin lista usuários (200 paginado) ---
    let (status, page) = send(
        &app,
        request(
            Method::GET,
            "/api/users?page=1&per_page=10",
            None,
            Some(&admin_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(page["items"]
        .as_array()
        .is_some_and(|items| items.len() >= 2));
    assert_eq!(page["page"].as_u64(), Some(1));
    assert_eq!(page["per_page"].as_u64(), Some(10));
    assert!(page["total"].as_i64().is_some_and(|total| total >= 2));

    // --- Admin altera a role do member (200) ---
    let (status, updated) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/users/{member_id}/role"),
            Some(&json!({ "role": "Admin" })),
            Some(&admin_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["role"].as_str(), Some("Admin"));

    // --- Troca de senha (200) e login com a nova senha (200) ---
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            "/api/me/password",
            Some(&json!({
                "current_password": "AdminPass123",
                "new_password": "NewAdminPass456"
            })),
            Some(&admin_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = login(&app, &admin_email, "AdminPass123").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = login(&app, &admin_email, "NewAdminPass456").await;
    assert_eq!(status, StatusCode::OK);

    // --- Erros de validação retornam a lista completa (400) ---
    let (status, body) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "Duplicate",
                "email": admin_email,
                "password": "AnotherPass123"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let duplicate_errors = body["errors"].as_array().expect("errors array");
    assert!(duplicate_errors
        .iter()
        .any(|message| message.as_str() == Some("email already exists")));

    let (status, body) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "x",
                "email": "invalid-email",
                "password": "short"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"]
        .as_array()
        .is_some_and(|errors| errors.len() >= 3));

    Ok(())
}
