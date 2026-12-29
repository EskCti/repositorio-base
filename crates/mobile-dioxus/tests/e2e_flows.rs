//! E2E de contrato do app mobile contra um stub HTTP local (sem Postgres/device).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

use mobile_dioxus::features::catalog::domain::ProjectDraft;
use mobile_dioxus::features::identity::application::InMemorySessionStorage;
use mobile_dioxus::features::identity::domain::{AuthSession, CurrentUser};
use mobile_dioxus::services::{ApiClient, ApiError, AppServices, RetryPolicy};
use shared_kernel::DomainErrors;

#[derive(Clone)]
struct StubState {
    user: Arc<Mutex<Value>>,
    projects: Arc<Mutex<Vec<Value>>>,
    last_create: Arc<Mutex<Option<Value>>>,
    last_update: Arc<Mutex<Option<Value>>>,
    flaky_attempts: Arc<AtomicUsize>,
    bad_attempts: Arc<AtomicUsize>,
    logout_calls: Arc<AtomicUsize>,
    showcase_auth_violation: Arc<AtomicBool>,
    next_project: Arc<AtomicUsize>,
}

impl StubState {
    fn new() -> Self {
        let user = json!({
            "id": "u1",
            "name": "Ana",
            "email": "ana@example.com",
            "role": "Member",
            "status": "Active",
            "created_at": "2026-01-01T00:00:00Z"
        });
        let projects = vec![
            json!({
                "id": "p1",
                "name": "Atlas",
                "description": "projeto principal",
                "status": "Planned",
                "start": "2026-01-01",
                "end": "2026-02-01",
                "owner_id": "u1",
                "archived_at": null,
                "team_ids": ["t1"],
                "tech_ids": ["x1"]
            }),
            json!({
                "id": "p2",
                "name": "Boreal",
                "description": "em andamento",
                "status": "InProgress",
                "start": null,
                "end": null,
                "owner_id": "u1",
                "archived_at": null,
                "team_ids": [],
                "tech_ids": []
            }),
            json!({
                "id": "p3",
                "name": "Coral",
                "description": "arquivado",
                "status": "Archived",
                "start": null,
                "end": null,
                "owner_id": "u1",
                "archived_at": "2026-03-01T00:00:00Z",
                "team_ids": [],
                "tech_ids": []
            }),
        ];
        Self {
            user: Arc::new(Mutex::new(user)),
            projects: Arc::new(Mutex::new(projects)),
            last_create: Arc::new(Mutex::new(None)),
            last_update: Arc::new(Mutex::new(None)),
            flaky_attempts: Arc::new(AtomicUsize::new(0)),
            bad_attempts: Arc::new(AtomicUsize::new(0)),
            logout_calls: Arc::new(AtomicUsize::new(0)),
            showcase_auth_violation: Arc::new(AtomicBool::new(false)),
            next_project: Arc::new(AtomicUsize::new(1)),
        }
    }

    fn last_create(&self) -> Option<Value> {
        self.last_create.lock().expect("last create").clone()
    }

    fn last_update(&self) -> Option<Value> {
        self.last_update.lock().expect("last update").clone()
    }

    fn flaky_attempts(&self) -> usize {
        self.flaky_attempts.load(Ordering::SeqCst)
    }

    fn bad_attempts(&self) -> usize {
        self.bad_attempts.load(Ordering::SeqCst)
    }

    fn logout_calls(&self) -> usize {
        self.logout_calls.load(Ordering::SeqCst)
    }

    fn showcase_auth_violation(&self) -> bool {
        self.showcase_auth_violation.load(Ordering::SeqCst)
    }
}

fn error_response(status: StatusCode, messages: &[&str]) -> Response {
    (status, Json(json!({ "errors": messages }))).into_response()
}

fn is_authorized(headers: &HeaderMap) -> bool {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        == Some("Bearer token-123")
}

fn unauthorized() -> Response {
    error_response(StatusCode::UNAUTHORIZED, &["unauthorized"])
}

fn normalize(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-'))
        .collect()
}

async fn login(State(state): State<StubState>, Json(body): Json<Value>) -> Response {
    let email = body["email"].as_str().unwrap_or_default();
    let password = body["password"].as_str().unwrap_or_default();
    if email == "ana@example.com" && password == "secret" {
        let user = state.user.lock().expect("user").clone();
        (
            StatusCode::OK,
            Json(json!({
                "token": "token-123",
                "token_type": "Bearer",
                "expires_in": 3600,
                "user": user
            })),
        )
            .into_response()
    } else {
        error_response(StatusCode::UNAUTHORIZED, &["invalid credentials"])
    }
}

async fn logout(State(state): State<StubState>) -> Response {
    state.logout_calls.fetch_add(1, Ordering::SeqCst);
    StatusCode::NO_CONTENT.into_response()
}

async fn get_me(State(state): State<StubState>, headers: HeaderMap) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    let user = state.user.lock().expect("user").clone();
    (StatusCode::OK, Json(user)).into_response()
}

async fn update_me(
    State(state): State<StubState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    let email = body["email"].as_str().unwrap_or_default();
    if email == "taken@example.com" {
        return error_response(
            StatusCode::BAD_REQUEST,
            &["email already exists", "name invalid"],
        );
    }
    let name = body["name"].as_str().unwrap_or_default();
    let mut user = state.user.lock().expect("user");
    user["name"] = json!(name);
    user["email"] = json!(email);
    (StatusCode::OK, Json(user.clone())).into_response()
}

async fn health_dashboard(State(_state): State<StubState>, headers: HeaderMap) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    (
        StatusCode::OK,
        Json(json!({
            "total_projects": 3,
            "by_status": [
                {"status": "Planned", "total": 1},
                {"status": "InProgress", "total": 1},
                {"status": "Archived", "total": 1}
            ],
            "by_team": [{"team_id": "t1", "total": 1}],
            "by_technology": [{"tech_id": "x1", "total": 1}]
        })),
    )
        .into_response()
}

async fn list_projects(
    State(state): State<StubState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    let page = params
        .get("page")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("per_page")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let status = params
        .get("status")
        .map(|value| normalize(value))
        .filter(|value| !value.is_empty());

    let projects = state.projects.lock().expect("projects");
    let filtered: Vec<Value> = projects
        .iter()
        .filter(|project| match &status {
            Some(status) => project["status"]
                .as_str()
                .map(|value| normalize(value) == *status)
                .unwrap_or(false),
            None => true,
        })
        .map(|project| {
            json!({
                "id": project["id"].clone(),
                "name": project["name"].clone(),
                "status": project["status"].clone(),
                "start": project["start"].clone(),
                "end": project["end"].clone(),
                "owner_id": project["owner_id"].clone(),
                "team_ids": project["team_ids"].clone(),
                "tech_ids": project["tech_ids"].clone()
            })
        })
        .collect();
    let total = filtered.len() as i64;
    let items: Vec<Value> = filtered
        .into_iter()
        .skip(((page - 1) * per_page) as usize)
        .take(per_page as usize)
        .collect();
    (
        StatusCode::OK,
        Json(json!({
            "items": items,
            "page": page,
            "per_page": per_page,
            "total": total
        })),
    )
        .into_response()
}

async fn create_project(
    State(state): State<StubState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    *state.last_create.lock().expect("last create") = Some(body.clone());
    if body["owner_id"].as_str() == Some("missing") {
        return error_response(StatusCode::BAD_REQUEST, &["owner not found"]);
    }
    let sequence = state.next_project.fetch_add(1, Ordering::SeqCst);
    let project = json!({
        "id": format!("p-new-{sequence}"),
        "name": body["name"].clone(),
        "description": body["description"].clone(),
        "status": "Planned",
        "start": body["start"].clone(),
        "end": body["end"].clone(),
        "owner_id": body["owner_id"].clone(),
        "archived_at": null,
        "team_ids": body.get("team_ids").cloned().unwrap_or_else(|| json!([])),
        "tech_ids": body.get("tech_ids").cloned().unwrap_or_else(|| json!([]))
    });
    state
        .projects
        .lock()
        .expect("projects")
        .push(project.clone());
    (StatusCode::CREATED, Json(project)).into_response()
}

async fn get_project(
    State(state): State<StubState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    let project = state
        .projects
        .lock()
        .expect("projects")
        .iter()
        .find(|project| project["id"].as_str() == Some(id.as_str()))
        .cloned();
    match project {
        Some(project) => (StatusCode::OK, Json(project)).into_response(),
        None => error_response(StatusCode::NOT_FOUND, &["project not found"]),
    }
}

async fn update_project(
    State(state): State<StubState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Response {
    if !is_authorized(&headers) {
        return unauthorized();
    }
    *state.last_update.lock().expect("last update") = Some(body.clone());
    let mut projects = state.projects.lock().expect("projects");
    let Some(project) = projects
        .iter_mut()
        .find(|project| project["id"].as_str() == Some(id.as_str()))
    else {
        return error_response(StatusCode::NOT_FOUND, &["project not found"]);
    };
    if let Some(name) = body.get("name") {
        project["name"] = name.clone();
    }
    if let Some(description) = body.get("description") {
        if !description.is_null() {
            project["description"] = description.clone();
        }
    }
    if let Some(start) = body.get("start") {
        project["start"] = start.clone();
    }
    if let Some(end) = body.get("end") {
        project["end"] = end.clone();
    }
    if let Some(owner_id) = body.get("owner_id") {
        if !owner_id.is_null() {
            project["owner_id"] = owner_id.clone();
        }
    }
    if let Some(status) = body.get("status") {
        if !status.is_null() {
            project["status"] = status.clone();
        }
    }
    (StatusCode::OK, Json(project.clone())).into_response()
}

fn showcase_cards() -> Vec<Value> {
    vec![
        json!({
            "id": "s1",
            "idea_number": 1,
            "title": "Gateway",
            "summary": "resumo gateway",
            "status": "Planned",
            "release": "Mvp",
            "track": "Portfolio",
            "demo_link": "https://demo.example.com",
            "project_ref": "p1"
        }),
        json!({
            "id": "s2",
            "idea_number": 2,
            "title": "Bulk",
            "summary": "resumo bulk",
            "status": "Done",
            "release": "R1",
            "track": "Portfolio",
            "demo_link": null,
            "project_ref": null
        }),
        json!({
            "id": "s21",
            "idea_number": 21,
            "title": "API REST TLPP",
            "summary": "resumo trilha",
            "status": "Planned",
            "release": "R2",
            "track": "Protheus",
            "demo_link": null,
            "project_ref": null
        }),
    ]
}

async fn list_showcase(
    State(state): State<StubState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if headers.contains_key("authorization") {
        state.showcase_auth_violation.store(true, Ordering::SeqCst);
    }
    let release = params
        .get("release")
        .map(|value| normalize(value))
        .filter(|value| !value.is_empty());
    let status = params
        .get("status")
        .map(|value| normalize(value))
        .filter(|value| !value.is_empty());
    if let Some(release) = &release {
        if !matches!(release.as_str(), "mvp" | "r1" | "r2" | "r3" | "r4") {
            return error_response(StatusCode::BAD_REQUEST, &["invalid release tag"]);
        }
    }
    if let Some(status) = &status {
        if !matches!(status.as_str(), "planned" | "inprogress" | "done") {
            return error_response(StatusCode::BAD_REQUEST, &["invalid showcase status"]);
        }
    }
    let page = params
        .get("page")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("per_page")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(20)
        .clamp(1, 100);

    let filtered: Vec<Value> = showcase_cards()
        .into_iter()
        .filter(|card| match &release {
            Some(release) => card["release"]
                .as_str()
                .map(|value| normalize(value) == *release)
                .unwrap_or(false),
            None => true,
        })
        .filter(|card| match &status {
            Some(status) => card["status"]
                .as_str()
                .map(|value| normalize(value) == *status)
                .unwrap_or(false),
            None => true,
        })
        .collect();
    let total = filtered.len() as i64;
    let items: Vec<Value> = filtered
        .into_iter()
        .skip(((page - 1) * per_page) as usize)
        .take(per_page as usize)
        .collect();
    (
        StatusCode::OK,
        Json(json!({
            "items": items,
            "page": page,
            "per_page": per_page,
            "total": total
        })),
    )
        .into_response()
}

async fn get_showcase_entry(
    State(state): State<StubState>,
    headers: HeaderMap,
    Path(raw_idea): Path<String>,
) -> Response {
    if headers.contains_key("authorization") {
        state.showcase_auth_violation.store(true, Ordering::SeqCst);
    }
    let idea = match raw_idea.trim().parse::<u8>() {
        Ok(idea) if (1..=24).contains(&idea) => idea,
        _ => return error_response(StatusCode::BAD_REQUEST, &["invalid idea number"]),
    };
    match idea {
        1 => (
            StatusCode::OK,
            Json(json!({
                "id": "s1",
                "idea_number": 1,
                "title": "Gateway",
                "summary": "resumo gateway",
                "status": "Planned",
                "release": "Mvp",
                "track": "Portfolio",
                "demo_link": "https://demo.example.com",
                "readme_md": "# Gateway\nPor que...",
                "project_ref": "p1"
            })),
        )
            .into_response(),
        2 => (
            StatusCode::OK,
            Json(json!({
                "id": "s2",
                "idea_number": 2,
                "title": "Bulk",
                "summary": "resumo bulk",
                "status": "Done",
                "release": "R1",
                "track": "Portfolio",
                "demo_link": null,
                "readme_md": "# Bulk\nPor que...",
                "project_ref": null
            })),
        )
            .into_response(),
        21 => (
            StatusCode::OK,
            Json(json!({
                "id": "s21",
                "idea_number": 21,
                "title": "API REST TLPP",
                "summary": "resumo trilha",
                "status": "Planned",
                "release": "R2",
                "track": "Protheus",
                "demo_link": null,
                "readme_md": "# API REST TLPP\nPor que...",
                "project_ref": null
            })),
        )
            .into_response(),
        _ => error_response(StatusCode::NOT_FOUND, &["showcase entry not found"]),
    }
}

async fn flaky(State(state): State<StubState>) -> Response {
    let attempt = state.flaky_attempts.fetch_add(1, Ordering::SeqCst);
    if attempt == 0 {
        (StatusCode::SERVICE_UNAVAILABLE, "down").into_response()
    } else {
        (StatusCode::OK, Json(json!({ "ok": true }))).into_response()
    }
}

async fn bad(State(state): State<StubState>) -> Response {
    state.bad_attempts.fetch_add(1, Ordering::SeqCst);
    error_response(StatusCode::BAD_REQUEST, &["a", "b"])
}

async fn spawn_stub() -> (String, StubState) {
    let state = StubState::new();
    let app = Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/me", get(get_me).put(update_me))
        .route("/api/health-dashboard", get(health_dashboard))
        .route("/api/projects", get(list_projects).post(create_project))
        .route("/api/projects/{id}", get(get_project).put(update_project))
        .route("/api/showcase", get(list_showcase))
        .route("/api/showcase/{idea}", get(get_showcase_entry))
        .route("/flaky", get(flaky))
        .route("/bad", get(bad))
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}"), state)
}

fn services_for(base_url: &str) -> AppServices {
    AppServices::new(
        base_url,
        Arc::new(InMemorySessionStorage::new()),
        RetryPolicy::fast(),
    )
}

async fn authenticated_services(base_url: &str) -> AppServices {
    let services = services_for(base_url);
    services
        .login
        .execute("ana@example.com", "secret")
        .await
        .expect("login");
    services
}

fn messages(errors: &DomainErrors) -> Vec<String> {
    errors
        .iter()
        .map(|error| error.message().to_string())
        .collect()
}

#[tokio::test]
async fn login_success_invalid_credentials_and_session_preservation() {
    let (base, _state) = spawn_stub().await;

    let anonymous = services_for(&base);
    let invalid = anonymous
        .login
        .execute("ana@example.com", "wrong")
        .await
        .unwrap_err();
    assert_eq!(messages(&invalid), vec!["invalid credentials"]);
    assert!(!anonymous.session.snapshot().is_authenticated());

    let services = services_for(&base);
    let session = services
        .login
        .execute("ana@example.com", "secret")
        .await
        .unwrap();
    assert_eq!(session.token(), "token-123");
    assert_eq!(session.user().id(), "u1");
    assert!(services.session.snapshot().is_authenticated());

    let invalid_again = services
        .login
        .execute("ana@example.com", "wrong")
        .await
        .unwrap_err();
    assert_eq!(messages(&invalid_again), vec!["invalid credentials"]);
    assert!(services.session.snapshot().is_authenticated());
}

#[tokio::test]
async fn authenticated_401_clears_session() {
    let (base, _state) = spawn_stub().await;
    let services = services_for(&base);
    services.session.set_session(AuthSession::new(
        "expired-token",
        "Bearer",
        3600,
        CurrentUser::new("u1", "Ana", "ana@example.com", "Member"),
    ));

    let errors = services.load_profile.execute().await.unwrap_err();
    assert_eq!(messages(&errors), vec!["unauthorized"]);
    assert!(!services.session.snapshot().is_authenticated());
}

#[tokio::test]
async fn logout_204_clears_session_and_calls_endpoint() {
    let (base, state) = spawn_stub().await;
    let services = authenticated_services(&base).await;
    assert!(services.session.snapshot().is_authenticated());

    services.logout.execute().await.unwrap();
    assert!(!services.session.snapshot().is_authenticated());
    assert_eq!(state.logout_calls(), 1);
}

#[tokio::test]
async fn profile_load_update_reflects_session_and_preserves_errors() {
    let (base, _state) = spawn_stub().await;
    let services = authenticated_services(&base).await;

    let profile = services.load_profile.execute().await.unwrap();
    assert_eq!(profile.name(), "Ana");
    assert_eq!(profile.email(), "ana@example.com");

    let updated = services
        .update_profile
        .execute("Ana Maria", "ana.maria@example.com")
        .await
        .unwrap();
    assert_eq!(updated.name(), "Ana Maria");
    assert_eq!(
        services.session.snapshot().user().unwrap().name(),
        "Ana Maria"
    );

    let errors = services
        .update_profile
        .execute("Ana", "taken@example.com")
        .await
        .unwrap_err();
    assert_eq!(
        messages(&errors),
        vec!["email already exists", "name invalid"]
    );
    assert_eq!(
        services.session.snapshot().user().unwrap().email(),
        "ana.maria@example.com"
    );
}

#[tokio::test]
async fn dashboard_and_projects_list_support_filters_and_pagination() {
    let (base, _state) = spawn_stub().await;
    let services = authenticated_services(&base).await;

    let dashboard = services.get_health_dashboard.execute().await.unwrap();
    assert_eq!(dashboard.total_projects, 3);
    assert_eq!(dashboard.by_status.len(), 3);
    assert_eq!(dashboard.by_team[0].team_id, "t1");
    assert_eq!(dashboard.by_technology[0].tech_id, "x1");

    let page_one = services.list_projects.execute(None, 1, 2).await.unwrap();
    assert_eq!(page_one.items.len(), 2);
    assert_eq!(page_one.page, 1);
    assert_eq!(page_one.per_page, 2);
    assert_eq!(page_one.total, 3);

    let page_two = services.list_projects.execute(None, 2, 2).await.unwrap();
    assert_eq!(page_two.items.len(), 1);
    assert_eq!(page_two.page, 2);

    let filtered = services
        .list_projects
        .execute(Some("in_progress"), 1, 20)
        .await
        .unwrap();
    assert_eq!(filtered.items.len(), 1);
    assert_eq!(filtered.items[0].status, "InProgress");
}

#[tokio::test]
async fn project_detail_create_update_and_errors() {
    let (base, state) = spawn_stub().await;
    let services = authenticated_services(&base).await;

    let detail = services.load_project.execute("p1").await.unwrap();
    assert_eq!(detail.name, "Atlas");
    assert_eq!(detail.description, "projeto principal");
    assert_eq!(detail.team_ids, vec!["t1".to_string()]);

    let missing = services.load_project.execute("missing").await.unwrap_err();
    assert_eq!(messages(&missing), vec!["project not found"]);

    let draft = ProjectDraft::try_new("Novo", "desc nova", "", "", "u1", None).unwrap();
    let created = services.save_project.execute(None, draft).await.unwrap();
    assert_eq!(created.name, "Novo");
    assert_eq!(created.status, "Planned");
    let payload = state.last_create().expect("create payload");
    assert!(payload["start"].is_null());
    assert!(payload["end"].is_null());
    assert_eq!(payload["team_ids"], json!([]));
    assert_eq!(payload["tech_ids"], json!([]));

    let created_detail = services.load_project.execute(&created.id).await.unwrap();
    assert_eq!(created_detail.name, "Novo");

    let update_draft = ProjectDraft::try_new(
        "Atlas v2",
        "projeto principal",
        "2026-01-01",
        "2026-02-01",
        "u1",
        Some("InProgress"),
    )
    .unwrap();
    let updated = services
        .save_project
        .execute(Some("p1"), update_draft)
        .await
        .unwrap();
    assert_eq!(updated.name, "Atlas v2");
    assert_eq!(updated.status, "InProgress");
    let payload = state.last_update().expect("update payload");
    assert_eq!(payload["description"], "projeto principal");
    assert_eq!(payload["status"], "InProgress");

    let same_status = ProjectDraft::try_new(
        "Atlas v3",
        "projeto principal",
        "",
        "",
        "u1",
        Some("InProgress"),
    )
    .unwrap();
    services
        .save_project
        .execute(Some("p1"), same_status)
        .await
        .unwrap();
    assert!(state.last_update().unwrap()["status"].is_null());

    let archived = services
        .save_project
        .execute(
            Some("p3"),
            ProjectDraft::try_new("Coral", "arquivado", "", "", "u1", Some("Completed")).unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        messages(&archived),
        vec!["Projeto arquivado não pode ser editado."]
    );

    let invalid_owner = services
        .save_project
        .execute(
            None,
            ProjectDraft::try_new("Bad", "", "", "", "missing", None).unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(messages(&invalid_owner), vec!["owner not found"]);

    let update_missing = services
        .save_project
        .execute(
            Some("missing"),
            ProjectDraft::try_new("X", "", "", "", "u1", None).unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(messages(&update_missing), vec!["project not found"]);
}

#[tokio::test]
async fn showcase_is_public_filters_details_and_maps_errors() {
    let (base, state) = spawn_stub().await;
    let services = services_for(&base);

    let page = services
        .list_showcase
        .execute(None, None, 1, 24)
        .await
        .unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.items.len(), 3);
    assert!(page
        .items
        .iter()
        .any(|card| card.idea_number == 21 && card.track.as_deref() == Some("Protheus")));

    let filtered = services
        .list_showcase
        .execute(Some("MVP"), Some("planned"), 1, 24)
        .await
        .unwrap();
    assert_eq!(filtered.items.len(), 1);
    assert_eq!(filtered.items[0].idea_number, 1);
    assert_eq!(filtered.items[0].release, "Mvp");

    let entry = services.get_showcase_entry.execute("1").await.unwrap();
    assert_eq!(entry.title, "Gateway");
    assert_eq!(entry.track.as_deref(), Some("Portfolio"));
    assert_eq!(entry.readme_md, "# Gateway\nPor que...");
    assert_eq!(entry.demo_link.as_deref(), Some("https://demo.example.com"));

    let track_entry = services.get_showcase_entry.execute("21").await.unwrap();
    assert_eq!(track_entry.title, "API REST TLPP");
    assert_eq!(track_entry.track.as_deref(), Some("Protheus"));

    let invalid = services.get_showcase_entry.execute("99").await.unwrap_err();
    assert_eq!(
        messages(&invalid),
        vec!["Número de ideia inválido: use um valor entre 1 e 24."]
    );
    let invalid_boundary = services.get_showcase_entry.execute("25").await.unwrap_err();
    assert_eq!(
        messages(&invalid_boundary),
        vec!["Número de ideia inválido: use um valor entre 1 e 24."]
    );

    let not_found = services.get_showcase_entry.execute("3").await.unwrap_err();
    assert_eq!(messages(&not_found), vec!["showcase entry not found"]);

    let invalid_release = services
        .list_showcase
        .execute(Some("bogus"), None, 1, 20)
        .await
        .unwrap_err();
    assert_eq!(messages(&invalid_release), vec!["invalid release tag"]);

    let authenticated = authenticated_services(&base).await;
    authenticated
        .list_showcase
        .execute(None, None, 1, 20)
        .await
        .unwrap();
    authenticated.get_showcase_entry.execute("2").await.unwrap();

    assert!(!state.showcase_auth_violation());
}

#[tokio::test]
async fn api_client_retries_5xx_and_never_retries_4xx() {
    let (base, state) = spawn_stub().await;
    let client = ApiClient::new(&base, None, None, RetryPolicy::fast());

    let value: Value = client.get_public("/flaky").await.unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(state.flaky_attempts(), 2);

    let error = client.get_public::<Value>("/bad").await.unwrap_err();
    assert_eq!(
        error,
        ApiError::External(vec!["a".to_string(), "b".to_string()])
    );
    assert_eq!(state.bad_attempts(), 1);
}
