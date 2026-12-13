use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use shared_kernel::DomainErrors;
use uuid::Uuid;

use crate::modules::catalog::application::archive_project::ArchiveProjectUseCase;
use crate::modules::catalog::application::create_project::CreateProjectUseCase;
use crate::modules::catalog::application::dto::{ProjectInDTO, ProjectOutDTO, ProjectUpdateInDTO};
use crate::modules::catalog::application::is_project_not_found;
use crate::modules::catalog::application::update_project::UpdateProjectUseCase;
use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::infrastructure::ProjectSqlxRepository;
use crate::modules::identity::domain::ports::UserDirectoryPort;
use crate::modules::identity::infrastructure::SqlxUserDirectoryAdapter;
use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::AppState;

fn dependencies(state: &AppState) -> (Arc<dyn ProjectRepository>, Arc<dyn UserDirectoryPort>) {
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(ProjectSqlxRepository::new(state.db.clone()));
    let users: Arc<dyn UserDirectoryPort> =
        Arc::new(SqlxUserDirectoryAdapter::new(state.db.clone()));
    (projects, users)
}

/// Mapeia "project not found" para 404 e o restante para 400 (RN-008).
fn map_projects_error(errors: DomainErrors) -> ApiError {
    if is_project_not_found(&errors) {
        ApiError::NotFound(errors.iter().map(|e| e.message().to_string()).collect())
    } else {
        ApiError::from(errors)
    }
}

fn map_json_rejection(rejection: JsonRejection) -> ApiError {
    ApiError::BadRequest(vec![rejection.body_text()])
}

fn map_path_rejection() -> ApiError {
    ApiError::BadRequest(vec!["invalid project id".into()])
}

/// Cria um projeto (owner validado via Identity).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/projects",
    request_body = ProjectInDTO,
    responses(
        (status = 201, description = "Projeto criado", body = ProjectOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_project(
    State(state): State<AppState>,
    _auth: AuthUser,
    body: Result<Json<ProjectInDTO>, JsonRejection>,
) -> Result<(StatusCode, Json<ProjectOutDTO>), ApiError> {
    let Json(input) = body.map_err(map_json_rejection)?;
    let (projects, users) = dependencies(&state);
    let output = CreateProjectUseCase::new(projects, users)
        .execute(input)
        .await
        .map_err(map_projects_error)?;
    Ok((StatusCode::CREATED, Json(output)))
}

/// Edita um projeto existente.
#[utoipa::path(
    tag = "catalog",
    put,
    path = "/api/projects/{id}",
    params(("id", description = "ID do projeto")),
    request_body = ProjectUpdateInDTO,
    responses(
        (status = 200, description = "Projeto atualizado", body = ProjectOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_project(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<ProjectUpdateInDTO>, JsonRejection>,
) -> Result<Json<ProjectOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let (projects, users) = dependencies(&state);
    let output = UpdateProjectUseCase::new(projects, users)
        .execute(id, input)
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}

/// Arquiva um projeto (somente `Completed|Cancelled` — RN-001).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/projects/{id}/archive",
    params(("id", description = "ID do projeto")),
    responses(
        (status = 200, description = "Projeto arquivado", body = ProjectOutDTO),
        (status = 400, description = "Arquivamento inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn archive_project(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ProjectOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(ProjectSqlxRepository::new(state.db.clone()));
    let output = ArchiveProjectUseCase::new(projects)
        .execute(id)
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}
