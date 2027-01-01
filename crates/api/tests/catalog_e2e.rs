//! E2E HTTP do BC-01 Catalog (EP-002) contra Postgres real.
//!
//! Roda quando `DATABASE_URL` está definido (docker compose `postgres` / CI).
//! Sem a variável, o teste é ignorado com mensagem clara.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use api::modules::catalog::domain::ports::ProjectRepository;
use api::modules::catalog::domain::{
    OwnerId, Period, Project, ProjectDescription, ProjectId, ProjectName, ProjectStatus, TeamId,
    TechId,
};
use api::modules::catalog::infrastructure::ProjectSqlxRepository;
use chrono::NaiveDate;

fn date(raw: &str) -> NaiveDate {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").expect("date")
}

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
async fn catalog_project_http_flow() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("skipping catalog e2e: DATABASE_URL not set");
            return Ok(());
        }
    };

    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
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

    // --- Registra um usuário (member) e obtém token + id (owner) ---
    let email = format!("catalog-{}@example.com", uuid::Uuid::new_v4());
    let (status, user) = send(
        &app,
        request(
            Method::POST,
            "/api/auth/register",
            Some(&json!({
                "name": "Catalog Owner",
                "email": email,
                "password": "OwnerPass123"
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let owner_id = user["id"].as_str().expect("owner id").to_string();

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

    // --- Sem token (401) ---
    let (status, body) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({ "name": "No Auth", "owner_id": owner_id })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body["errors"].as_array().is_some());

    // --- Owner inválido (400 + owner not found) ---
    let team_id = uuid::Uuid::new_v4().to_string();
    let tech_id = uuid::Uuid::new_v4().to_string();
    let (status, body) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({
                "name": "Ghost Owner",
                "owner_id": uuid::Uuid::new_v4().to_string()
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"]
        .as_array()
        .expect("errors")
        .iter()
        .any(|message| message.as_str() == Some("owner not found")));

    // --- Cria projeto (201) com vínculos ---
    let (status, created) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({
                "name": "Atlas",
                "description": "projeto",
                "start": "2026-01-01",
                "end": "2026-02-01",
                "owner_id": owner_id,
                "team_ids": [team_id],
                "tech_ids": [tech_id]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["status"].as_str(), Some("Planned"));
    assert_eq!(created["team_ids"].as_array().map(Vec::len), Some(1));
    assert_eq!(created["tech_ids"].as_array().map(Vec::len), Some(1));
    let project_id = created["id"].as_str().expect("project id").to_string();

    // --- Detalhe por id: 200 preserva descrição/vínculos ---
    let (status, detail) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects/{project_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["id"].as_str(), Some(project_id.as_str()));
    assert_eq!(detail["name"].as_str(), Some("Atlas"));
    assert_eq!(detail["description"].as_str(), Some("projeto"));
    assert_eq!(detail["team_ids"].as_array().map(Vec::len), Some(1));
    assert_eq!(detail["tech_ids"].as_array().map(Vec::len), Some(1));
    assert!(detail["archived_at"].is_null());

    // --- Detalhe por id: 401 sem token e 404 inexistente ---
    let (status, _) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects/{project_id}"),
            None,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, missing) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects/{}", uuid::Uuid::new_v4()),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(missing["errors"].as_array().is_some());

    // --- Edita (200) → InProgress ---
    let (status, updated) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/projects/{project_id}"),
            Some(&json!({ "name": "Atlas v2", "status": "in_progress" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"].as_str(), Some("Atlas v2"));
    assert_eq!(updated["status"].as_str(), Some("InProgress"));
    // Descrição omitida no PUT é preservada (não apaga silenciosamente).
    assert_eq!(updated["description"].as_str(), Some("projeto"));

    // --- Projeto inexistente (404) ---
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/projects/{}", uuid::Uuid::new_v4()),
            Some(&json!({ "name": "Missing" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- Período inválido na criação (400) ---
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({
                "name": "Bad Period",
                "start": "2026-02-01",
                "end": "2026-01-01",
                "owner_id": owner_id
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // --- Arquivar em InProgress (400 — RN-001) ---
    let (status, body) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{project_id}/archive"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"].as_array().is_some());

    // --- Edita para Completed (200) e arquiva (200) ---
    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/projects/{project_id}"),
            Some(&json!({ "name": "Atlas v2", "status": "completed" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, archived) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{project_id}/archive"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(archived["status"].as_str(), Some("Archived"));
    assert!(archived["archived_at"].as_str().is_some());

    // --- Detalhe por id: 200 após arquivamento preserva archived_at ---
    let (status, archived_detail) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects/{project_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(archived_detail["status"].as_str(), Some("Archived"));
    assert!(archived_detail["archived_at"].as_str().is_some());

    // --- Arquivar novamente (400 — terminal) ---
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{project_id}/archive"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // --- Repositório sqlx: save/find/delete + vínculos (transação) ---
    let repo = ProjectSqlxRepository::new(pool.clone());
    let mut project = Project::create(
        ProjectId::new_v4(),
        ProjectName::try_new("Repo Project").unwrap(),
        ProjectDescription::try_new("repo").unwrap(),
        Some(Period::try_new(date("2026-01-01"), date("2026-02-01")).unwrap()),
        OwnerId::new_v4(),
    );
    project.link_team(TeamId::new_v4()).unwrap();
    project.link_technology(TechId::new_v4()).unwrap();
    let repo_project_id = *project.id().as_uuid();

    repo.save(&project).await.expect("save project");
    assert!(repo.exists(repo_project_id).await.expect("exists"));
    let loaded = repo
        .find_by_id(repo_project_id)
        .await
        .expect("find project")
        .expect("loaded");
    assert_eq!(loaded.status(), ProjectStatus::Planned);
    assert_eq!(loaded.team_ids().len(), 1);
    assert_eq!(loaded.tech_ids().len(), 1);

    repo.delete(repo_project_id).await.expect("delete project");
    assert!(!repo
        .exists(repo_project_id)
        .await
        .expect("exists after delete"));

    // --- Equipes/membros: criar → adicionar → duplicado → papel → remover ---
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/teams",
            Some(&json!({ "name": "No Auth" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, team) = send(
        &app,
        request(
            Method::POST,
            "/api/teams",
            Some(&json!({
                "name": "Core",
                "members": [{ "name": "Ana", "email": "ana@example.com", "role": "Developer" }]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let team_id = team["id"].as_str().expect("team id").to_string();
    assert_eq!(team["members"].as_array().map(Vec::len), Some(1));

    let (status, team) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/teams/{team_id}/members"),
            Some(&json!({ "name": "Bob", "email": "bob@example.com", "role": "QA" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let bob_id = team["members"]
        .as_array()
        .expect("members")
        .iter()
        .find(|member| member["email"] == "bob@example.com")
        .expect("bob")["id"]
        .as_str()
        .expect("bob id")
        .to_string();
    assert_eq!(team["members"].as_array().map(Vec::len), Some(2));

    let (status, body) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/teams/{team_id}/members"),
            Some(&json!({ "name": "Ana 2", "email": "ANA@example.com", "role": "Leader" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"]
        .as_array()
        .expect("errors")
        .iter()
        .any(|message| message.as_str() == Some("member email already exists in team")));

    let (status, team) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/teams/{team_id}/members/{bob_id}/role"),
            Some(&json!({ "role": "Leader" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let bob = team["members"]
        .as_array()
        .expect("members")
        .iter()
        .find(|member| member["email"] == "bob@example.com")
        .expect("bob");
    assert_eq!(bob["role"].as_str(), Some("Leader"));

    let (status, _) = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/teams/{team_id}/members/{bob_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, team) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/teams/{team_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(team["members"].as_array().map(Vec::len), Some(1));

    let (status, team) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/teams/{team_id}"),
            Some(&json!({ "name": "Platform" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(team["name"].as_str(), Some("Platform"));

    let (status, _) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/teams/{}", uuid::Uuid::new_v4()),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- 404 de escrita ---
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/teams/{}/members", uuid::Uuid::new_v4()),
            Some(&json!({ "name": "Xx", "email": "x@example.com", "role": "Other" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        request(
            Method::PUT,
            &format!("/api/teams/{team_id}/members/{}/role", uuid::Uuid::new_v4()),
            Some(&json!({ "role": "Leader" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        request(
            Method::DELETE,
            &format!(
                "/api/teams/{}/members/{}",
                uuid::Uuid::new_v4(),
                uuid::Uuid::new_v4()
            ),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- Tecnologias: 401, criar, duplicado (case/space), listar ---
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/technologies",
            Some(&json!({ "tag": "NoAuth" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send(&app, request(Method::GET, "/api/technologies", None, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, technology) = send(
        &app,
        request(
            Method::POST,
            "/api/technologies",
            Some(&json!({ "tag": "  Rust ", "category": "language" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(technology["tag"].as_str(), Some("rust"));
    assert_eq!(technology["category"].as_str(), Some("Language"));
    let tech_id = technology["id"].as_str().expect("tech id").to_string();

    let (status, body) = send(
        &app,
        request(
            Method::POST,
            "/api/technologies",
            Some(&json!({ "tag": "RUST" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["errors"]
        .as_array()
        .expect("errors")
        .iter()
        .any(|message| message.as_str() == Some("technology already exists")));

    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/technologies",
            Some(&json!({ "tag": "   " })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(
        &app,
        request(
            Method::POST,
            "/api/technologies",
            Some(&json!({ "tag": "kafka", "category": "scripting" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, list) = send(
        &app,
        request(Method::GET, "/api/technologies", None, Some(&token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(list
        .as_array()
        .expect("list")
        .iter()
        .any(|technology| technology["tag"] == "rust"));

    // --- Listagem de equipes (GET /api/teams) ---
    let (status, _) = send(&app, request(Method::GET, "/api/teams", None, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, teams) = send(&app, request(Method::GET, "/api/teams", None, Some(&token))).await;
    assert_eq!(status, StatusCode::OK);
    let listed = teams
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == team_id.as_str())
        .expect("team listed");
    assert!(listed["member_count"].as_i64().unwrap_or(0) >= 1);

    // --- Vínculos N:N idempotentes ---
    let (status, link_project) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&json!({ "name": "Linker", "owner_id": owner_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let link_project_id = link_project["id"]
        .as_str()
        .expect("link project id")
        .to_string();

    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/teams"),
            Some(&json!({ "team_id": team_id })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, linked) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/teams"),
            Some(&json!({ "team_id": team_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(linked["team_ids"].as_array().map(Vec::len), Some(1));

    // Vincular novamente não duplica.
    let (status, linked) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/teams"),
            Some(&json!({ "team_id": team_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(linked["team_ids"].as_array().map(Vec::len), Some(1));

    let (status, linked) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/techs"),
            Some(&json!({ "technology_id": tech_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(linked["tech_ids"].as_array().map(Vec::len), Some(1));

    // Vincular tecnologia novamente não duplica.
    let (status, linked) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/techs"),
            Some(&json!({ "technology_id": tech_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(linked["tech_ids"].as_array().map(Vec::len), Some(1));

    // Desvincular (204) e repetir (204 idempotente).
    let (status, _) = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/projects/{link_project_id}/teams/{team_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/projects/{link_project_id}/teams/{team_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        request(
            Method::DELETE,
            &format!("/api/projects/{link_project_id}/techs/{tech_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Vincular equipe/tecnologia/projeto inexistente → 404.
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/teams"),
            Some(&json!({ "team_id": uuid::Uuid::new_v4() })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{link_project_id}/techs"),
            Some(&json!({ "technology_id": uuid::Uuid::new_v4() })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{}/teams", uuid::Uuid::new_v4()),
            Some(&json!({ "team_id": team_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- Listagem/filtro/paginação ---
    let create_project = |name: &str| json!({ "name": name, "owner_id": owner_id });
    let (status, alpha) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&create_project("Filter Alpha")),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let alpha_id = alpha["id"].as_str().expect("alpha id").to_string();

    let (status, beta) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&create_project("Filter Beta")),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let beta_id = beta["id"].as_str().expect("beta id").to_string();

    let (status, gamma) = send(
        &app,
        request(
            Method::POST,
            "/api/projects",
            Some(&create_project("Filter Gamma")),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let gamma_id = gamma["id"].as_str().expect("gamma id").to_string();

    for (id, name) in [(&beta_id, "Filter Beta"), (&gamma_id, "Filter Gamma")] {
        let (status, _) = send(
            &app,
            request(
                Method::PUT,
                &format!("/api/projects/{id}"),
                Some(&json!({ "name": name, "status": "in_progress" })),
                Some(&token),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }

    // Filtro por status.
    let (status, page) = send(
        &app,
        request(
            Method::GET,
            "/api/projects?status=InProgress&per_page=100",
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = page["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["name"].as_str())
        .collect();
    assert!(names.contains(&"Filter Beta"));
    assert!(!names.contains(&"Filter Alpha"));

    // Filtro por equipe.
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{alpha_id}/teams"),
            Some(&json!({ "team_id": team_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, page) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects?team={team_id}&per_page=100"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(page["items"]
        .as_array()
        .expect("items")
        .iter()
        .any(|item| item["id"] == alpha_id));

    // Filtro por tecnologia.
    let (status, _) = send(
        &app,
        request(
            Method::POST,
            &format!("/api/projects/{gamma_id}/techs"),
            Some(&json!({ "technology_id": tech_id })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, page) = send(
        &app,
        request(
            Method::GET,
            &format!("/api/projects?tech={tech_id}&per_page=100"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(page["items"]
        .as_array()
        .expect("items")
        .iter()
        .any(|item| item["id"] == gamma_id));

    // Paginação estável: páginas não se sobrepõem e a ordem é determinística.
    let ids_of = |page: &Value| -> Vec<String> {
        page["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["id"].as_str().expect("item id").to_string())
            .collect()
    };

    let (status, page1) = send(
        &app,
        request(
            Method::GET,
            "/api/projects?page=1&per_page=2",
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page1["page"].as_u64(), Some(1));
    assert_eq!(page1["per_page"].as_u64(), Some(2));
    assert!(page1["total"].as_i64().is_some_and(|total| total >= 4));
    let page1_ids = ids_of(&page1);
    assert_eq!(page1_ids.len(), 2);

    let (status, page2) = send(
        &app,
        request(
            Method::GET,
            "/api/projects?page=2&per_page=2",
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page2["page"].as_u64(), Some(2));
    let page2_ids = ids_of(&page2);
    assert_eq!(page2_ids.len(), 2);
    for id in &page2_ids {
        assert!(!page1_ids.contains(id), "pages must not overlap");
    }

    let (status, page1_again) = send(
        &app,
        request(
            Method::GET,
            "/api/projects?page=1&per_page=2",
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page1_ids, ids_of(&page1_again));

    // Filtro inválido → 400.
    let (status, _) = send(
        &app,
        request(
            Method::GET,
            "/api/projects?status=unknown",
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // --- Dashboard de saúde (RF-008) ---
    let (status, _) = send(
        &app,
        request(Method::GET, "/api/health-dashboard", None, None),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, dashboard) = send(
        &app,
        request(Method::GET, "/api/health-dashboard", None, Some(&token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(dashboard["total_projects"].as_i64().is_some_and(|t| t >= 5));

    let by_status = dashboard["by_status"].as_array().expect("by_status");
    assert!(by_status.iter().any(|entry| {
        entry["status"] == "InProgress" && entry["total"].as_i64().is_some_and(|t| t >= 2)
    }));

    let by_team = dashboard["by_team"].as_array().expect("by_team");
    assert!(by_team
        .iter()
        .any(|entry| entry["team_id"] == team_id.as_str()
            && entry["total"].as_i64().unwrap_or(0) >= 1));

    let by_technology = dashboard["by_technology"]
        .as_array()
        .expect("by_technology");
    assert!(by_technology
        .iter()
        .any(|entry| entry["tech_id"] == tech_id.as_str()
            && entry["total"].as_i64().unwrap_or(0) >= 1));

    Ok(())
}
