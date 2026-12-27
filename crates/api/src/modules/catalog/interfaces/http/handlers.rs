use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use shared_kernel::DomainErrors;
use uuid::Uuid;

use crate::modules::catalog::application::add_member::AddMemberUseCase;
use crate::modules::catalog::application::archive_project::ArchiveProjectUseCase;
use crate::modules::catalog::application::change_member_role::ChangeMemberRoleUseCase;
use crate::modules::catalog::application::create_project::CreateProjectUseCase;
use crate::modules::catalog::application::create_team::CreateTeamUseCase;
use crate::modules::catalog::application::create_technology::CreateTechnologyUseCase;
use crate::modules::catalog::application::dto::{
    HealthDashboardOutDTO, LinkTeamInDTO, LinkTechnologyInDTO, ListProjectsParams, MemberInDTO,
    MemberRoleInDTO, ProjectInDTO, ProjectOutDTO, ProjectPageOutDTO, ProjectUpdateInDTO, TeamInDTO,
    TeamOutDTO, TeamSummaryOutDTO, TeamUpdateInDTO, TechnologyInDTO, TechnologyOutDTO,
};
use crate::modules::catalog::application::get_health_dashboard::GetHealthDashboardQuery;
use crate::modules::catalog::application::get_project::GetProjectUseCase;
use crate::modules::catalog::application::get_team::GetTeamUseCase;
use crate::modules::catalog::application::link_project_team::LinkProjectTeamUseCase;
use crate::modules::catalog::application::link_project_technology::LinkProjectTechnologyUseCase;
use crate::modules::catalog::application::list_projects::ListProjectsQuery;
use crate::modules::catalog::application::list_teams::ListTeamsQuery;
use crate::modules::catalog::application::list_technologies::ListTechnologiesUseCase;
use crate::modules::catalog::application::remove_member::RemoveMemberUseCase;
use crate::modules::catalog::application::unlink_project_team::UnlinkProjectTeamUseCase;
use crate::modules::catalog::application::unlink_project_technology::UnlinkProjectTechnologyUseCase;
use crate::modules::catalog::application::update_project::UpdateProjectUseCase;
use crate::modules::catalog::application::update_team::UpdateTeamUseCase;
use crate::modules::catalog::application::{
    is_database_error, is_member_not_found, is_project_not_found, is_team_not_found,
    is_technology_not_found,
};
use crate::modules::catalog::domain::ports::{
    HealthReadRepository, ProjectReadRepository, ProjectRepository, TeamReadRepository,
    TeamRepository, TechnologyRepository,
};
use crate::modules::catalog::domain::{TeamId, TechId};
use crate::modules::catalog::infrastructure::{
    HealthSqlxRepository, ProjectReadSqlxRepository, ProjectSqlxRepository, TeamReadSqlxRepository,
    TeamSqlxRepository, TechnologySqlxRepository,
};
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

fn project_repository(state: &AppState) -> Arc<dyn ProjectRepository> {
    Arc::new(ProjectSqlxRepository::new(state.db.clone()))
}

/// Mapeia "project not found" para 404 e o restante para 400 (RN-008).
fn map_projects_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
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
    ApiError::BadRequest(vec!["invalid path parameter".into()])
}

/// Mapeia "team/member not found" para 404 e o restante para 400.
fn map_teams_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    if is_team_not_found(&errors) || is_member_not_found(&errors) {
        ApiError::NotFound(errors.iter().map(|e| e.message().to_string()).collect())
    } else {
        ApiError::from(errors)
    }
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

/// Lê um projeto por id (detalhe/edição).
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/projects/{id}",
    params(("id", description = "ID do projeto")),
    responses(
        (status = 200, description = "Projeto", body = ProjectOutDTO),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_project(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ProjectOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let output = GetProjectUseCase::new(project_repository(&state))
        .execute(id)
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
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
    let projects = project_repository(&state);
    let output = ArchiveProjectUseCase::new(projects)
        .execute(id)
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}

fn team_repository(state: &AppState) -> Arc<dyn TeamRepository> {
    Arc::new(TeamSqlxRepository::new(state.db.clone()))
}

/// Mapeia not found (projeto/equipe/tecnologia) para 404 e infra para 500.
fn map_link_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    if is_project_not_found(&errors)
        || is_team_not_found(&errors)
        || is_member_not_found(&errors)
        || is_technology_not_found(&errors)
    {
        ApiError::NotFound(errors.iter().map(|e| e.message().to_string()).collect())
    } else {
        ApiError::from(errors)
    }
}

/// Cria uma equipe (opcionalmente com membros).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/teams",
    request_body = TeamInDTO,
    responses(
        (status = 201, description = "Equipe criada", body = TeamOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_team(
    State(state): State<AppState>,
    _auth: AuthUser,
    body: Result<Json<TeamInDTO>, JsonRejection>,
) -> Result<(StatusCode, Json<TeamOutDTO>), ApiError> {
    let Json(input) = body.map_err(map_json_rejection)?;
    let output = CreateTeamUseCase::new(team_repository(&state))
        .execute(input)
        .await
        .map_err(map_teams_error)?;
    Ok((StatusCode::CREATED, Json(output)))
}

/// Lê uma equipe por id.
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/teams/{id}",
    params(("id", description = "ID da equipe")),
    responses(
        (status = 200, description = "Equipe", body = TeamOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Equipe não encontrada", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_team(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<TeamOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let output = GetTeamUseCase::new(team_repository(&state))
        .execute(id)
        .await
        .map_err(map_teams_error)?;
    Ok(Json(output))
}

/// Renomeia uma equipe.
#[utoipa::path(
    tag = "catalog",
    put,
    path = "/api/teams/{id}",
    params(("id", description = "ID da equipe")),
    request_body = TeamUpdateInDTO,
    responses(
        (status = 200, description = "Equipe atualizada", body = TeamOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Equipe não encontrada", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_team(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<TeamUpdateInDTO>, JsonRejection>,
) -> Result<Json<TeamOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let output = UpdateTeamUseCase::new(team_repository(&state))
        .execute(id, input)
        .await
        .map_err(map_teams_error)?;
    Ok(Json(output))
}

/// Adiciona um membro à equipe (dedupe por e-mail — RN-004).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/teams/{id}/members",
    params(("id", description = "ID da equipe")),
    request_body = MemberInDTO,
    responses(
        (status = 200, description = "Membro adicionado", body = TeamOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Equipe não encontrada", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn add_member(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<MemberInDTO>, JsonRejection>,
) -> Result<Json<TeamOutDTO>, ApiError> {
    let Path(id) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let output = AddMemberUseCase::new(team_repository(&state))
        .execute(id, input)
        .await
        .map_err(map_teams_error)?;
    Ok(Json(output))
}

/// Remove um membro da equipe (idempotente).
#[utoipa::path(
    tag = "catalog",
    delete,
    path = "/api/teams/{id}/members/{member_id}",
    params(
        ("id", description = "ID da equipe"),
        ("member_id", description = "ID do membro"),
    ),
    responses(
        (status = 204, description = "Membro removido"),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Equipe não encontrada", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn remove_member(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path((team_id, member_id)) = path.map_err(|_| map_path_rejection())?;
    RemoveMemberUseCase::new(team_repository(&state))
        .execute(team_id, member_id)
        .await
        .map_err(map_teams_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Altera o papel de um membro.
#[utoipa::path(
    tag = "catalog",
    put,
    path = "/api/teams/{id}/members/{member_id}/role",
    params(
        ("id", description = "ID da equipe"),
        ("member_id", description = "ID do membro"),
    ),
    request_body = MemberRoleInDTO,
    responses(
        (status = 200, description = "Papel atualizado", body = TeamOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Equipe ou membro não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn change_member_role(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Json<MemberRoleInDTO>, JsonRejection>,
) -> Result<Json<TeamOutDTO>, ApiError> {
    let Path((team_id, member_id)) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let output = ChangeMemberRoleUseCase::new(team_repository(&state))
        .execute(team_id, member_id, input)
        .await
        .map_err(map_teams_error)?;
    Ok(Json(output))
}

fn technology_repository(state: &AppState) -> Arc<dyn TechnologyRepository> {
    Arc::new(TechnologySqlxRepository::new(state.db.clone()))
}

/// Cria uma tecnologia normalizada (unicidade global — DEC-016).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/technologies",
    request_body = TechnologyInDTO,
    responses(
        (status = 201, description = "Tecnologia criada", body = TechnologyOutDTO),
        (status = 400, description = "Erro de validação/duplicidade", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_technology(
    State(state): State<AppState>,
    _auth: AuthUser,
    body: Result<Json<TechnologyInDTO>, JsonRejection>,
) -> Result<(StatusCode, Json<TechnologyOutDTO>), ApiError> {
    let Json(input) = body.map_err(map_json_rejection)?;
    let output = CreateTechnologyUseCase::new(technology_repository(&state))
        .execute(input)
        .await
        .map_err(map_projects_error)?;
    Ok((StatusCode::CREATED, Json(output)))
}

/// Lista o catálogo global de tecnologias.
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/technologies",
    responses(
        (status = 200, description = "Tecnologias", body = Vec<TechnologyOutDTO>),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_technologies(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<Vec<TechnologyOutDTO>>, ApiError> {
    let output = ListTechnologiesUseCase::new(technology_repository(&state))
        .execute()
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}

/// Vincula uma equipe ao projeto (idempotente).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/projects/{id}/teams",
    params(("id", description = "ID do projeto")),
    request_body = LinkTeamInDTO,
    responses(
        (status = 200, description = "Equipe vinculada", body = ProjectOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto ou equipe não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn link_project_team(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<LinkTeamInDTO>, JsonRejection>,
) -> Result<Json<ProjectOutDTO>, ApiError> {
    let Path(project_id) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let team_id = TeamId::parse(&input.team_id).map_err(ApiError::from)?;
    let projects = project_repository(&state);
    let output = LinkProjectTeamUseCase::new(projects, team_repository(&state))
        .execute(project_id, *team_id.as_uuid())
        .await
        .map_err(map_link_error)?;
    Ok(Json(output))
}

/// Desvincula uma equipe do projeto (idempotente).
#[utoipa::path(
    tag = "catalog",
    delete,
    path = "/api/projects/{id}/teams/{team_id}",
    params(
        ("id", description = "ID do projeto"),
        ("team_id", description = "ID da equipe"),
    ),
    responses(
        (status = 204, description = "Equipe desvinculada"),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn unlink_project_team(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path((project_id, team_id)) = path.map_err(|_| map_path_rejection())?;
    let projects = project_repository(&state);
    UnlinkProjectTeamUseCase::new(projects)
        .execute(project_id, team_id)
        .await
        .map_err(map_link_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Vincula uma tecnologia ao projeto (idempotente).
#[utoipa::path(
    tag = "catalog",
    post,
    path = "/api/projects/{id}/techs",
    params(("id", description = "ID do projeto")),
    request_body = LinkTechnologyInDTO,
    responses(
        (status = 200, description = "Tecnologia vinculada", body = ProjectOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto ou tecnologia não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn link_project_technology(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<LinkTechnologyInDTO>, JsonRejection>,
) -> Result<Json<ProjectOutDTO>, ApiError> {
    let Path(project_id) = path.map_err(|_| map_path_rejection())?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let tech_id = TechId::parse(&input.technology_id).map_err(ApiError::from)?;
    let projects = project_repository(&state);
    let output = LinkProjectTechnologyUseCase::new(projects, technology_repository(&state))
        .execute(project_id, *tech_id.as_uuid())
        .await
        .map_err(map_link_error)?;
    Ok(Json(output))
}

/// Desvincula uma tecnologia do projeto (idempotente).
#[utoipa::path(
    tag = "catalog",
    delete,
    path = "/api/projects/{id}/techs/{tech_id}",
    params(
        ("id", description = "ID do projeto"),
        ("tech_id", description = "ID da tecnologia"),
    ),
    responses(
        (status = 204, description = "Tecnologia desvinculada"),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Projeto não encontrado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn unlink_project_technology(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path((project_id, tech_id)) = path.map_err(|_| map_path_rejection())?;
    let projects = project_repository(&state);
    UnlinkProjectTechnologyUseCase::new(projects)
        .execute(project_id, tech_id)
        .await
        .map_err(map_link_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Lista projetos com filtros por status/equipe/tecnologia e paginação (RF-007).
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/projects",
    params(
        ("status", Query, description = "Status do projeto"),
        ("team", Query, description = "ID da equipe"),
        ("tech", Query, description = "ID da tecnologia"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página de projetos", body = ProjectPageOutDTO),
        (status = 400, description = "Filtro inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_projects(
    State(state): State<AppState>,
    _auth: AuthUser,
    query: Result<Query<ListProjectsParams>, QueryRejection>,
) -> Result<Json<ProjectPageOutDTO>, ApiError> {
    let Query(params) =
        query.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let read: Arc<dyn ProjectReadRepository> =
        Arc::new(ProjectReadSqlxRepository::new(state.db.clone()));
    let output = ListProjectsQuery::new(read)
        .execute(params)
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}

/// Dashboard de saúde do portfólio (totais por status/equipe/tecnologia).
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/health-dashboard",
    responses(
        (status = 200, description = "Dashboard", body = HealthDashboardOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_health_dashboard(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<HealthDashboardOutDTO>, ApiError> {
    let read: Arc<dyn HealthReadRepository> = Arc::new(HealthSqlxRepository::new(state.db.clone()));
    let output = GetHealthDashboardQuery::new(read)
        .execute()
        .await
        .map_err(map_projects_error)?;
    Ok(Json(output))
}

/// Lista equipes (nome + quantidade de membros).
#[utoipa::path(
    tag = "catalog",
    get,
    path = "/api/teams",
    responses(
        (status = 200, description = "Equipes", body = Vec<TeamSummaryOutDTO>),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_teams(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<Vec<TeamSummaryOutDTO>>, ApiError> {
    let read: Arc<dyn TeamReadRepository> = Arc::new(TeamReadSqlxRepository::new(state.db.clone()));
    let output = ListTeamsQuery::new(read)
        .execute()
        .await
        .map_err(map_teams_error)?;
    Ok(Json(output))
}
