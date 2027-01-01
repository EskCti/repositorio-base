//! E2E HTTP do EP-104 PDF contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! Valida streaming, headers, relatório do portfólio, customizado, limites,
//! OpenAPI e métricas.

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use api::config::{AuthConfig, PdfSettings};
use api::modules::identity::domain::ports::TokenIssuer;
use api::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};
use api::modules::identity::infrastructure::JwtTokenIssuer;
use api::modules::pdf::infrastructure::{encode_winansi, escape_pdf_literal};
use api::modules::pdf::PdfRuntime;

const SECRET: &str = "pdf-e2e-secret-value-with-enough-length";

fn token_for(sub: Uuid, role: Role) -> String {
    let user = User::restore(
        UserId::new(sub),
        UserName::try_new("PDF User").expect("name"),
        Email::try_new("pdf@example.com").expect("email"),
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

fn build_app(pool: sqlx::PgPool, settings: PdfSettings) -> Router {
    api::router(api::AppState {
        db: pool,
        auth: AuthConfig {
            jwt_secret: SECRET.into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk: api::modules::bulk::BulkRuntime::default(),
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: PdfRuntime::new(settings),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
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

struct RawResult {
    status: StatusCode,
    headers: HeaderMap,
    bytes: Vec<u8>,
}

impl RawResult {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
    }
}

async fn send(app: &Router, request: Request<Body>) -> RawResult {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes()
        .to_vec();
    RawResult {
        status,
        headers,
        bytes,
    }
}

async fn get(app: &Router, uri: &str, token: Option<&str>) -> RawResult {
    send(app, request(Method::GET, uri, token, None)).await
}

async fn post_json(app: &Router, uri: &str, token: Option<&str>, body: Value) -> RawResult {
    send(app, request(Method::POST, uri, token, Some(body))).await
}

fn assert_pdf_headers(result: &RawResult, filename: &str) {
    assert_eq!(
        result
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        result
            .headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|value| value.to_str().ok()),
        Some(format!("attachment; filename=\"{filename}\"").as_str())
    );
    assert_eq!(
        result
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        result
            .headers
            .get("x-content-type-options")
            .and_then(|value| value.to_str().ok()),
        Some("nosniff")
    );
    assert!(result.headers.get(header::CONTENT_LENGTH).is_none());
    assert!(result.bytes.starts_with(b"%PDF-1.4\n"));
    assert!(result.bytes.ends_with(b"%%EOF\n"));
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn contains_text(haystack: &[u8], text: &str) -> bool {
    contains_bytes(haystack, &encode_winansi(text))
}

fn custom_body(title: &str) -> Value {
    json!({
        "title": title,
        "subtitle": "Resumo de teste",
        "sections": [{
            "heading": "Tabela de projetos",
            "paragraphs": ["Parágrafo com acentuação (ação)."],
            "table": {
                "headers": ["Nome", "Status"],
                "rows": [["Alpha E2E", "Completed"]]
            }
        }]
    })
}

fn metric_value(metrics: &str, metric_line_prefix: &str) -> u64 {
    metrics
        .lines()
        .find_map(|line| {
            line.strip_prefix(metric_line_prefix)
                .and_then(|rest| rest.trim().parse::<u64>().ok())
        })
        .unwrap_or(0)
}

#[tokio::test]
async fn pdf_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping pdf e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM projects").execute(&pool).await?;
    api::telemetry::metrics::reset();

    // --- seed: 2 projetos (Completed com vínculos e Planned sem vínculos) ---
    let completed_id = Uuid::new_v4();
    let planned_id = Uuid::new_v4();
    let owner = Uuid::new_v4();
    for (id, name, status) in [
        (completed_id, "Alpha E2E", "Completed"),
        (planned_id, "Beta E2E", "Planned"),
    ] {
        sqlx::query(
            "INSERT INTO projects (id, name, description, status, start_date, end_date, owner_id)
             VALUES ($1, $2, '', $3, DATE '2026-01-01', DATE '2026-06-30', $4)",
        )
        .bind(id)
        .bind(name)
        .bind(status)
        .bind(owner)
        .execute(&pool)
        .await?;
    }
    for index in 0..2 {
        sqlx::query("INSERT INTO project_teams (project_id, team_id) VALUES ($1, $2)")
            .bind(completed_id)
            .bind(Uuid::new_v4())
            .execute(&pool)
            .await?;
        let _ = index;
    }
    for _ in 0..3 {
        sqlx::query("INSERT INTO project_techs (project_id, tech_id) VALUES ($1, $2)")
            .bind(completed_id)
            .bind(Uuid::new_v4())
            .execute(&pool)
            .await?;
    }

    let app = build_app(pool.clone(), PdfSettings::default());
    let admin_token = token_for(Uuid::new_v4(), Role::Admin);
    let member_token = token_for(Uuid::new_v4(), Role::Member);

    // --- 401 sem token em ambos os endpoints ---
    let result = get(&app, "/api/pdf/reports/portfolio", None).await;
    assert_eq!(result.status, StatusCode::UNAUTHORIZED);
    assert!(result.json()["errors"].is_array());

    let result = post_json(
        &app,
        "/api/pdf/reports/custom",
        None,
        custom_body("Sem Token"),
    )
    .await;
    assert_eq!(result.status, StatusCode::UNAUTHORIZED);
    assert!(result.json()["errors"].is_array());

    // --- member gera relatório customizado (200, streaming) ---
    let result = post_json(
        &app,
        "/api/pdf/reports/custom",
        Some(&member_token),
        custom_body("Relatório E2E"),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_pdf_headers(&result, "custom-report.pdf");
    assert!(contains_text(&result.bytes, "Relatório E2E"));
    assert!(contains_text(&result.bytes, "Tabela de projetos"));
    assert!(contains_text(&result.bytes, "Alpha E2E"));
    let escaped_paragraph = escape_pdf_literal(&encode_winansi("Parágrafo com acentuação (ação)."));
    assert!(contains_bytes(&result.bytes, &escaped_paragraph));
    assert!(contains_text(&result.bytes, "Página 1"));

    // --- validação acumulada (400) ---
    let result = post_json(
        &app,
        "/api/pdf/reports/custom",
        Some(&member_token),
        json!({
            "title": "",
            "sections": [
                {
                    "heading": "",
                    "paragraphs": [],
                    "table": {"headers": ["A", "B"], "rows": [["1"]]}
                },
                {"heading": "Vazia", "paragraphs": []}
            ]
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    let errors = result.json()["errors"].as_array().cloned().expect("errors");
    assert!(errors.len() >= 4, "errors: {errors:?}");
    let messages: Vec<String> = errors
        .iter()
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect();
    assert!(messages.iter().any(|msg| msg.contains("report title")));
    assert!(messages.iter().any(|msg| msg.contains("section heading")));
    assert!(messages
        .iter()
        .any(|msg| msg.contains("expected 2 cells, found 1")));
    assert!(messages
        .iter()
        .any(|msg| msg.contains("at least one paragraph or table")));

    // --- limites via PdfSettings (400) ---
    let limited_app = build_app(
        pool.clone(),
        PdfSettings {
            max_sections: 1,
            max_rows: 1,
            chunk_bytes: 64,
        },
    );
    let result = post_json(
        &limited_app,
        "/api/pdf/reports/custom",
        Some(&admin_token),
        json!({
            "title": "Limites",
            "sections": [
                {"heading": "Um", "paragraphs": ["a"]},
                {"heading": "Dois", "paragraphs": ["b"]}
            ]
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert!(result.json()["errors"][0]
        .as_str()
        .expect("message")
        .contains("at most 1 sections"));

    let result = post_json(
        &limited_app,
        "/api/pdf/reports/custom",
        Some(&admin_token),
        json!({
            "title": "Limites linhas",
            "sections": [{
                "heading": "Tabela",
                "table": {"headers": ["A"], "rows": [["1"], ["2"]]}
            }]
        }),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert!(result.json()["errors"][0]
        .as_str()
        .expect("message")
        .contains("at most 1 table rows"));

    // --- relatório do portfólio completo (200) ---
    let result = get(&app, "/api/pdf/reports/portfolio", Some(&member_token)).await;
    assert_eq!(result.status, StatusCode::OK);
    assert_pdf_headers(&result, "portfolio-report.pdf");
    assert!(contains_text(&result.bytes, "Total de projetos: 2"));
    assert!(contains_text(&result.bytes, "Completed: 1"));
    assert!(contains_text(&result.bytes, "Planned: 1"));
    assert!(contains_text(&result.bytes, "Alpha E2E"));
    assert!(contains_text(&result.bytes, "Beta E2E"));
    assert!(contains_text(&result.bytes, "2026-01-01"));

    // --- filtro por status ---
    let result = get(
        &app,
        "/api/pdf/reports/portfolio?status=completed",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_pdf_headers(&result, "portfolio-report.pdf");
    assert!(contains_text(
        &result.bytes,
        "Relatório do Portfólio - Completed"
    ));
    assert!(contains_text(&result.bytes, "Alpha E2E"));
    assert!(!contains_text(&result.bytes, "Beta E2E"));

    // --- portfólio vazio (status sem projetos) ainda gera PDF ---
    let result = get(
        &app,
        "/api/pdf/reports/portfolio?status=Cancelled",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::OK);
    assert_pdf_headers(&result, "portfolio-report.pdf");
    assert!(contains_text(
        &result.bytes,
        "Nenhum projeto encontrado para o status Cancelled."
    ));

    // --- status inválido (400) ---
    let result = get(
        &app,
        "/api/pdf/reports/portfolio?status=unknown",
        Some(&member_token),
    )
    .await;
    assert_eq!(result.status, StatusCode::BAD_REQUEST);
    assert_eq!(result.json()["errors"][0], "invalid project status");

    // --- OpenAPI ---
    let docs = get(&app, "/api-docs/openapi.json", None).await;
    assert_eq!(docs.status, StatusCode::OK);
    let doc = docs.json();
    for path in ["/api/pdf/reports/portfolio", "/api/pdf/reports/custom"] {
        let methods = doc["paths"][path]
            .as_object()
            .unwrap_or_else(|| panic!("missing path {path}"));
        for operation in methods.values() {
            let security = operation["security"].as_array().expect("security array");
            assert!(security
                .iter()
                .any(|entry| entry.get("bearer_auth").is_some()));
            assert!(operation["responses"]["200"]["content"]["application/pdf"].is_object());
        }
    }

    // --- métricas ---
    let metrics_result = get(&app, "/metrics", None).await;
    assert_eq!(metrics_result.status, StatusCode::OK);
    let metrics = String::from_utf8_lossy(&metrics_result.bytes);
    assert!(
        metric_value(
            &metrics,
            "pdf_documents_generated_total{template=\"portfolio\",status=\"completed\"} "
        ) >= 3,
        "metrics: {metrics}"
    );
    assert!(
        metric_value(
            &metrics,
            "pdf_documents_generated_total{template=\"custom\",status=\"completed\"} "
        ) >= 1,
        "metrics: {metrics}"
    );
    assert!(
        metric_value(
            &metrics,
            "pdf_documents_generated_total{template=\"custom\",status=\"failed\"} "
        ) >= 1,
        "metrics: {metrics}"
    );
    assert!(
        metric_value(
            &metrics,
            "pdf_documents_generated_total{template=\"portfolio\",status=\"failed\"} "
        ) >= 1,
        "metrics: {metrics}"
    );
    assert!(
        metric_value(
            &metrics,
            "pdf_bytes_generated_total{template=\"portfolio\"} "
        ) > 0
    );
    assert!(metric_value(&metrics, "pdf_bytes_generated_total{template=\"custom\"} ") > 0);

    Ok(())
}
