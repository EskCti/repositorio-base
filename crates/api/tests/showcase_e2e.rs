//! E2E HTTP do BC-02 Showcase (EP-003) contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! Sem a variável, o teste é ignorado com mensagem clara.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use api::modules::showcase::application::seed_showcase::SeedShowcaseUseCase;
use api::modules::showcase::domain::ports::ShowcaseEntryRepository;
use api::modules::showcase::infrastructure::ShowcaseSqlxRepository;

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

#[tokio::test]
async fn showcase_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping showcase e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    sqlx::query("DELETE FROM showcase_entries")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM project_techs")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM project_teams")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM projects").execute(&pool).await?;
    sqlx::query("DELETE FROM technologies")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM members").execute(&pool).await?;
    sqlx::query("DELETE FROM teams").execute(&pool).await?;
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

    // --- Seed idempotente das 24 entradas (20 ideias + trilha Protheus) ---
    let repository: Arc<dyn ShowcaseEntryRepository> =
        Arc::new(ShowcaseSqlxRepository::new(pool.clone()));
    let seed = SeedShowcaseUseCase::new(repository);
    assert_eq!(seed.execute().await.expect("seed"), 24);
    assert_eq!(seed.execute().await.expect("seed"), 24);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM showcase_entries")
        .fetch_one(&pool)
        .await?;
    assert_eq!(total, 24);

    // --- Leitura pública sem token ---
    let (status, page) = send(&app, request(Method::GET, "/api/showcase", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 24);
    assert_eq!(page["page"], 1);
    assert_eq!(page["items"][0]["idea_number"], 1);
    assert_eq!(page["items"][0]["release"], "R1");
    assert_eq!(page["items"][0]["track"], "Portfolio");

    let (status, filtered) = send(
        &app,
        request(Method::GET, "/api/showcase?release=MVP", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["items"][0]["idea_number"], 20);

    let (status, filtered) = send(
        &app,
        request(Method::GET, "/api/showcase?status=Planned", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["total"], 24);

    let (status, filtered) = send(
        &app,
        request(Method::GET, "/api/showcase?track=Protheus", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["total"], 4);
    assert!(filtered["items"]
        .as_array()
        .expect("items")
        .iter()
        .all(|item| item["track"] == "Protheus"
            && (21..=24).contains(&item["idea_number"].as_u64().expect("idea"))));

    let (status, filtered) = send(
        &app,
        request(Method::GET, "/api/showcase?track=Portfolio", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["total"], 20);

    let (status, _) = send(
        &app,
        request(Method::GET, "/api/showcase?release=R9", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, body) = send(
        &app,
        request(Method::GET, "/api/showcase?track=unknown", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"].is_array());

    let (status, detail) = send(&app, request(Method::GET, "/api/showcase/1", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["idea_number"], 1);
    assert_eq!(detail["status"], "Planned");
    assert_eq!(detail["track"], "Portfolio");

    let (status, detail) = send(&app, request(Method::GET, "/api/showcase/21", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["idea_number"], 21);
    assert_eq!(detail["title"], "API REST TLPP");
    assert_eq!(detail["track"], "Protheus");

    let (status, detail) = send(&app, request(Method::GET, "/api/showcase/24", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["idea_number"], 24);
    assert_eq!(detail["track"], "Protheus");

    let (status, _) = send(&app, request(Method::GET, "/api/showcase/0", None, None)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(&app, request(Method::GET, "/api/showcase/25", None, None)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // --- Edição exige Bearer JWT (DEC-018) ---
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({ "status": "Done" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // --- Registra usuário e obtém token ---
    let email = format!("showcase-{}@example.com", uuid::Uuid::new_v4());
    let (status, user) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "Showcase Owner",
                "email": email,
                "password": "OwnerPass123"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let user_id = user["id"].as_str().expect("user id").to_string();

    let (status, login) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/login",
            Some(&json!({ "email": email, "password": "OwnerPass123" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = login["token"].as_str().expect("token").to_string();

    // --- Publicar sem link/README → 400 com lista completa ---
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({ "status": "Done" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["errors"].as_array().expect("errors").len(), 2);

    // --- Publicar com link + README → 200 Done ---
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({
                "status": "Done",
                "demo_link": "https://demo.example.com/gateway",
                "readme_md": "# Por que esta arquitetura?\n\nGateway em Rust."
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "Done");
    assert_eq!(body["demo_link"], "https://demo.example.com/gateway");

    let (status, detail) = send(&app, request(Method::GET, "/api/showcase/1", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["status"], "Done");
    assert_eq!(detail["track"], "Portfolio");
    assert_eq!(
        detail["readme_md"],
        "# Por que esta arquitetura?\n\nGateway em Rust."
    );

    // --- EP-108: mídias, descrição detalhada e links rotulados ---
    let rich_payload = json!({
        "details_md": "## Arquitetura\n\nDetalhes ricos da entrada.",
        "repo_link": "https://github.com/acme/showcase",
        "demo_link_label": "Abrir demonstração",
        "media": [
            {
                "kind": "Photo",
                "url": "/media/showcase/photo.webp",
                "alt_text": "Tela principal do Showcase",
                "caption": "Galeria pública"
            },
            {
                "kind": "Video",
                "url": "https://cdn.example.com/showcase/demo.mp4",
                "thumbnail_url": "https://cdn.example.com/showcase/poster.webp",
                "alt_text": "Vídeo da demonstração",
                "caption": "Fluxo completo"
            }
        ]
    });
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&rich_payload),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        body["details_md"],
        "## Arquitetura\n\nDetalhes ricos da entrada."
    );
    assert_eq!(body["repo_link"], "https://github.com/acme/showcase");
    assert_eq!(body["demo_link_label"], "Abrir demonstração");
    assert_eq!(body["media_count"], 2);
    assert_eq!(body["cover_media_url"], "/media/showcase/photo.webp");
    assert_eq!(body["media"].as_array().expect("media").len(), 2);
    assert_eq!(body["media"][0]["position"], 0);
    assert_eq!(body["media"][0]["kind"], "Photo");
    assert_eq!(body["media"][0]["alt_text"], "Tela principal do Showcase");
    assert_eq!(body["media"][1]["position"], 1);
    assert_eq!(
        body["media"][1]["thumbnail_url"],
        "https://cdn.example.com/showcase/poster.webp"
    );

    let (status, detail) = send(&app, request(Method::GET, "/api/showcase/1", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["details_md"], body["details_md"]);
    assert_eq!(detail["repo_link"], body["repo_link"]);
    assert_eq!(detail["demo_link_label"], body["demo_link_label"]);
    assert_eq!(detail["media"].as_array().expect("media detail").len(), 2);

    let (status, page) = send(&app, request(Method::GET, "/api/showcase", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    let card = &page["items"][0];
    assert_eq!(card["idea_number"], 1);
    assert_eq!(card["cover_media_url"], "/media/showcase/photo.webp");
    assert_eq!(card["media_count"], 2);
    assert_eq!(card["details_md"], body["details_md"]);
    assert_eq!(card["repo_link"], body["repo_link"]);
    assert_eq!(card["demo_link_label"], body["demo_link_label"]);

    // --- Validação de mídia retorna lista completa e não persiste parcial ---
    let (status, invalid) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({
                "media": [
                    {"kind": "Audio", "url": "http://insecure", "alt_text": ""},
                    {"kind": "Video", "url": "/v.mp4", "alt_text": "Sem poster"}
                ]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let errors = invalid["errors"].as_array().expect("errors");
    assert!(errors.len() >= 4, "errors={errors:?}");
    let (_, still) = send(&app, request(Method::GET, "/api/showcase/1", None, None)).await;
    assert_eq!(still["media"].as_array().expect("media").len(), 2);

    // --- Limite configurável de mídias (default 8) → 400 com lista de erros ---
    let too_many: Vec<Value> = (0..9)
        .map(|index| {
            json!({
                "kind": "Photo",
                "url": format!("/media/showcase/{index}.webp"),
                "alt_text": format!("Mídia {index}")
            })
        })
        .collect();
    let (status, over_limit) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({ "media": too_many })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!over_limit["errors"].as_array().expect("errors").is_empty());

    // --- OpenAPI documenta os novos campos de mídia/conteúdo rico ---
    let (status, docs) = send(
        &app,
        request(Method::GET, "/api-docs/openapi.json", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let docs_text = docs.to_string();
    assert!(docs_text.contains("cover_media_url"), "docs={docs_text}");
    assert!(docs_text.contains("details_md"), "docs={docs_text}");
    assert!(docs_text.contains("demo_link_label"), "docs={docs_text}");
    assert!(docs_text.contains("/api/showcase"), "docs={docs_text}");

    // --- Omitido preserva os campos ricos ao editar outro campo ---
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({"status": "InProgress"})),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["details_md"],
        "## Arquitetura\n\nDetalhes ricos da entrada."
    );
    assert_eq!(body["repo_link"], "https://github.com/acme/showcase");
    assert_eq!(body["demo_link_label"], "Abrir demonstração");
    assert_eq!(body["media"].as_array().expect("media").len(), 2);
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({"status": "Done"})),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // --- Seed idempotente preserva campos ricos ---
    let seed_again = SeedShowcaseUseCase::new(Arc::new(ShowcaseSqlxRepository::new(pool.clone())));
    assert_eq!(seed_again.execute().await.expect("seed again"), 24);
    let (status, preserved) = send(&app, request(Method::GET, "/api/showcase/1", None, None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preserved["details_md"], body["details_md"]);
    assert_eq!(preserved["media_count"], 2);

    // --- Vazio limpa links opcionais e galeria ---
    let (status, cleared) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({
                "details_md": "",
                "repo_link": "",
                "demo_link_label": "",
                "media": []
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={cleared}");
    assert_eq!(cleared["details_md"], "");
    assert!(cleared["repo_link"].is_null());
    assert!(cleared["demo_link_label"].is_null());
    assert!(cleared["media_count"] == 0);
    assert!(cleared["cover_media_url"].is_null());
    assert!(cleared["media"].as_array().expect("media").is_empty());

    // --- Edição/publicação de entrada da trilha preserva track ---
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/21",
            Some(&json!({
                "status": "InProgress",
                "track": "Portfolio",
                "readme_md": "# Trilha Protheus"
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "InProgress");
    assert_eq!(body["track"], "Protheus");

    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/21",
            Some(&json!({
                "status": "Done",
                "demo_link": "https://demo.example.com/protheus",
                "readme_md": "# API REST TLPP\n\nContrato + ACL."
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "Done");
    assert_eq!(body["track"], "Protheus");
    assert_eq!(body["demo_link"], "https://demo.example.com/protheus");

    // --- project_ref inválido → 400 ---
    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({ "project_ref": uuid::Uuid::new_v4().to_string() })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["errors"][0], "project ref not found");

    // --- Projeto válido no Catalog → 200 ---
    let (status, project) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({
                "name": "Showcase Project",
                "description": "linked project",
                "owner_id": user_id
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let project_id = project["id"].as_str().expect("project id").to_string();

    let (status, body) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/1",
            Some(&json!({ "project_ref": project_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["project_ref"], project_id);

    // --- Entrada inexistente → 404 (remove a ideia 20) ---
    sqlx::query("DELETE FROM showcase_entries WHERE idea_number = 20")
        .execute(&pool)
        .await?;
    let (status, _) = send(&app, request(Method::GET, "/api/showcase/20", None, None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            "/api/showcase/20",
            Some(&json!({ "status": "Planned" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    Ok(())
}
