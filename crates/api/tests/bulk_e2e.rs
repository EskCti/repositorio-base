//! E2E HTTP do EP-102 Bulk Process contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! Usa `BULK_SYNC_PROCESSING=true` para eliminar flakiness de background tasks.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

use api::config::{AuthConfig, BulkSettings};
use api::modules::bulk::BulkRuntime;
use api::modules::identity::domain::ports::TokenIssuer;
use api::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};
use api::modules::identity::infrastructure::JwtTokenIssuer;

const SECRET: &str = "bulk-e2e-secret-value-with-enough-length";
const CSV_HEADER: &str =
    "numero,filial,cliente,loja,data_emissao,status,produto,descricao,quantidade,preco_unitario";

fn token_for(sub: Uuid) -> String {
    let user = User::restore(
        UserId::new(sub),
        UserName::try_new("Bulk User").expect("name"),
        Email::try_new("bulk@example.com").expect("email"),
        PasswordHash::new("hash").expect("hash"),
        Role::Member,
        UserStatus::Active,
        Utc::now(),
    );
    JwtTokenIssuer::new(SECRET, 60)
        .issue(&user)
        .expect("token")
        .token
}

fn build_app(pool: sqlx::PgPool) -> Router {
    let settings = BulkSettings {
        max_file_bytes: 1024,
        max_rows: 100,
        worker_concurrency: 2,
        sync_processing: true,
    };
    let bulk = BulkRuntime::from_pool(settings.clone(), pool.clone());
    api::router(api::AppState {
        db: pool,
        auth: AuthConfig {
            jwt_secret: SECRET.into(),
            jwt_ttl_minutes: 60,
        },
        gateway: api::modules::gateway::GatewayRuntime::default(),
        bulk,
        flags: api::modules::flags::FlagsRuntime::default(),
        pdf: api::modules::pdf::PdfRuntime::default(),
        pricing: api::modules::ml_pricing::PricingRuntime::default(),
        showcase: api::modules::showcase::ShowcaseRuntime::default(),
    })
}

fn multipart_request(
    uri: &str,
    filename: &str,
    content: &[u8],
    token: Option<&str>,
) -> Request<Body> {
    let boundary = format!("----BULKE2E{}", Uuid::new_v4().simple());
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(content);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let mut builder = Request::builder().method(Method::POST).uri(uri).header(
        header::CONTENT_TYPE,
        format!("multipart/form-data; boundary={boundary}"),
    );
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::from(body)).expect("request")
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

async fn get(app: &Router, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    send(app, builder.body(Body::empty()).expect("request")).await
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

#[tokio::test]
async fn bulk_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping bulk e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM bulk_jobs").execute(&pool).await?;
    api::telemetry::metrics::reset();

    let app = build_app(pool.clone());
    let token = token_for(Uuid::new_v4());
    let other_token = token_for(Uuid::new_v4());

    // --- 401 sem token ---
    let csv_content = format!(
        "{CSV_HEADER}\nC0001,01,0001,01,2026-12-01,Aprovado,PA1,Plano,1,10.50\nC0001,01,0001,01,2026-12-01,Aprovado,PA2,Suporte,2,4.00\nC0002,02,0002,02,2026-12-02,Aprovado,PA1,Plano,1,9\n"
    );
    let (status, body) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.csv",
            csv_content.as_bytes(),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["errors"].is_array());
    let (status, _) = get(&app, "/api/bulk/jobs", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // --- Upload CSV 202 + processamento síncrono ---
    let (status, created) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.csv",
            csv_content.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(created["deduplicated"], false);
    assert_eq!(created["job"]["status"], "Pending");
    assert_eq!(created["job"]["format"], "csv");
    let csv_job_id = created["job"]["id"]
        .as_str()
        .expect("csv job id")
        .to_string();

    let (status, detail) = get(&app, &format!("/api/bulk/jobs/{csv_job_id}"), Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["status"], "Completed");
    assert_eq!(detail["total_rows"], 3);
    assert_eq!(detail["processed_rows"], 3);
    assert_eq!(detail["success_rows"], 3);
    assert_eq!(detail["error_rows"], 0);
    assert!(detail["failure_reason"].is_null());
    assert!(detail["started_at"].is_string());
    assert!(detail["finished_at"].is_string());

    let csv_orders: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bulk_orders WHERE job_id = $1::uuid")
            .bind(&csv_job_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(csv_orders, 2);
    let csv_items: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bulk_order_items i JOIN bulk_orders o ON o.id = i.order_id WHERE o.job_id = $1::uuid",
    )
    .bind(&csv_job_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(csv_items, 3);

    // --- Deduplicação 200 (mesmo usuário + mesmo conteúdo) ---
    let (status, dedup) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "renamed.csv",
            csv_content.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dedup["deduplicated"], true);
    assert_eq!(dedup["job"]["id"], csv_job_id);
    let jobs_after_dedup: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bulk_jobs")
        .fetch_one(&pool)
        .await?;
    assert_eq!(jobs_after_dedup, 1);

    // Outro usuário com o mesmo conteúdo cria novo job.
    let (status, other) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.csv",
            csv_content.as_bytes(),
            Some(&other_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(other["deduplicated"], false);
    assert_ne!(other["job"]["id"], csv_job_id);

    // --- Upload XML -> Completed ---
    let xml_content = r#"<pedidos>
<pedido numero="X0001" filial="01" cliente="0001" loja="01" data_emissao="2026-12-01" status="Aprovado">
<itens><item produto="PA1" descricao="Plano" quantidade="2" preco_unitario="10.00"/><item produto="PA2" descricao="Suporte" quantidade="1" preco_unitario="5.00"/></itens>
</pedido>
</pedidos>"#;
    let (status, xml_created) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.xml",
            xml_content.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(xml_created["job"]["format"], "xml");
    let xml_job_id = xml_created["job"]["id"]
        .as_str()
        .expect("xml job id")
        .to_string();
    let (status, xml_detail) =
        get(&app, &format!("/api/bulk/jobs/{xml_job_id}"), Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(xml_detail["status"], "Completed");
    assert_eq!(xml_detail["total_rows"], 1);
    assert_eq!(xml_detail["success_rows"], 1);

    // --- CSV com linhas inválidas -> CompletedWithErrors + erros paginados ---
    let mixed_content = format!(
        "{CSV_HEADER}\nC0010,01,0001,01,2026-12-01,Aprovado,PA1,Plano,1,10.50\nC0011,02,,02,2026-02-30,Aprovado,PA2,Suporte,0,-1\nC0012,01,0003,01,2026-12-01,Aprovado,PA3,Item,abc,5\n"
    );
    let (status, mixed) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "misturado.csv",
            mixed_content.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let mixed_id = mixed["job"]["id"]
        .as_str()
        .expect("mixed job id")
        .to_string();
    let (status, mixed_detail) =
        get(&app, &format!("/api/bulk/jobs/{mixed_id}"), Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mixed_detail["status"], "CompletedWithErrors");
    assert_eq!(mixed_detail["total_rows"], 3);
    assert_eq!(mixed_detail["success_rows"], 1);
    assert_eq!(mixed_detail["error_rows"], 2);

    let (status, errors_page) = get(
        &app,
        &format!("/api/bulk/jobs/{mixed_id}/errors?page=2&per_page=2"),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(errors_page["page"], 2);
    assert_eq!(errors_page["per_page"], 2);
    assert_eq!(errors_page["total"], 5);
    assert_eq!(errors_page["items"].as_array().expect("items").len(), 2);
    assert_eq!(errors_page["items"][0]["row_number"], 3);
    assert_eq!(errors_page["items"][1]["row_number"], 3);

    let (status, all_errors) = get(
        &app,
        &format!("/api/bulk/jobs/{mixed_id}/errors?per_page=100"),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let row_3_fields: Vec<&str> = all_errors["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|item| item["row_number"] == 3)
        .filter_map(|item| item["field"].as_str())
        .collect();
    assert!(row_3_fields.contains(&"cliente"));
    assert!(row_3_fields.contains(&"data_emissao"));
    assert!(row_3_fields.contains(&"quantidade"));
    assert!(row_3_fields.contains(&"preco_unitario"));

    // --- Formato inválido 400 ---
    let (status, body) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.txt",
            b"qualquer conteudo",
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["errors"][0], "unsupported file format");

    // Extensão divergente do conteúdo -> 400.
    let (status, body) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "pedidos.csv",
            xml_content.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["errors"][0],
        "file extension does not match file content format"
    );

    // --- 413 acima do limite (1024 bytes) ---
    let too_big = format!(
        "{CSV_HEADER}\nC0099,01,0001,01,2026-12-01,Aprovado,PA1,{}\n",
        "x".repeat(1100)
    );
    assert!(too_big.len() > 1024);
    let (status, body) = send(
        &app,
        multipart_request(
            "/api/bulk/jobs",
            "grande.csv",
            too_big.as_bytes(),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(body["errors"][0]
        .as_str()
        .is_some_and(|message| message.starts_with("file exceeds maximum size")));

    // --- Listagem/filtro ---
    let (status, list) = get(&app, "/api/bulk/jobs?page=1&per_page=2", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["page"], 1);
    assert_eq!(list["per_page"], 2);
    assert_eq!(list["items"].as_array().expect("items").len(), 2);
    assert_eq!(list["total"], 4);

    let (status, filtered) = get(
        &app,
        "/api/bulk/jobs?status=CompletedWithErrors",
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["items"][0]["id"], mixed_id);

    let (status, body) = get(&app, "/api/bulk/jobs?status=Unknown", Some(&token)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["errors"][0], "invalid bulk job status");

    // --- 404 job inexistente ---
    let missing = Uuid::new_v4();
    let (status, body) = get(&app, &format!("/api/bulk/jobs/{missing}"), Some(&token)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["errors"][0], "bulk job not found");
    let (status, _) = get(
        &app,
        &format!("/api/bulk/jobs/{missing}/errors"),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- OpenAPI com paths/segurança ---
    let (status, doc) = get(&app, "/api-docs/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    for path in [
        "/api/bulk/jobs",
        "/api/bulk/jobs/{id}",
        "/api/bulk/jobs/{id}/errors",
    ] {
        assert!(doc["paths"][path].is_object(), "missing path {path}");
    }
    assert!(doc["paths"]["/api/bulk/jobs"]["post"]["security"]
        .as_array()
        .expect("security")
        .iter()
        .any(|entry| entry.get("bearer_auth").is_some()));
    let (status, docs_html) = get_text(&app, "/docs").await;
    assert_eq!(status, StatusCode::OK);
    assert!(docs_html.contains("swagger"));

    // --- Métricas ---
    let (status, metrics) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        metrics.contains("bulk_jobs_total{status=\"Completed\"} 3"),
        "missing Completed counter:\n{metrics}"
    );
    assert!(
        metrics.contains("bulk_jobs_total{status=\"CompletedWithErrors\"} 1"),
        "missing CWE counter:\n{metrics}"
    );
    assert!(
        metrics.contains("bulk_rows_processed_total{result=\"success\"} 8"),
        "missing success rows counter:\n{metrics}"
    );
    assert!(
        metrics.contains("bulk_rows_processed_total{result=\"error\"} 2"),
        "missing error rows counter:\n{metrics}"
    );

    Ok(())
}
