use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::Json;
use shared_kernel::DomainErrors;

use crate::modules::catalog::domain::ports::ProjectLookupPort;
use crate::modules::catalog::infrastructure::SqlxProjectLookupAdapter;
use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::modules::showcase::application::dto::{
    ListShowcaseParams, ShowcaseEntryInDTO, ShowcaseEntryOutDTO, ShowcasePageOutDTO,
};
use crate::modules::showcase::application::list_showcase::{
    GetShowcaseEntryQuery, ListShowcaseQuery,
};
use crate::modules::showcase::application::parse_idea_number;
use crate::modules::showcase::application::protheus_track::{
    GetProtheusTrackQuery, ProtheusTrackOutDTO,
};
use crate::modules::showcase::application::update_showcase_entry::UpdateShowcaseEntryUseCase;
use crate::modules::showcase::application::{is_database_error, is_entry_not_found};
use crate::modules::showcase::domain::ports::{ShowcaseEntryRepository, ShowcaseReadRepository};
use crate::modules::showcase::infrastructure::{
    HttpProtheusTrackProofAdapter, ShowcaseReadSqlxRepository, ShowcaseSqlxRepository,
};
use crate::AppState;

fn dependencies(
    state: &AppState,
) -> (Arc<dyn ShowcaseEntryRepository>, Arc<dyn ProjectLookupPort>) {
    let entries: Arc<dyn ShowcaseEntryRepository> =
        Arc::new(ShowcaseSqlxRepository::new(state.db.clone()));
    let projects: Arc<dyn ProjectLookupPort> =
        Arc::new(SqlxProjectLookupAdapter::new(state.db.clone()));
    (entries, projects)
}

fn read_repository(state: &AppState) -> Arc<dyn ShowcaseReadRepository> {
    Arc::new(ShowcaseReadSqlxRepository::new(state.db.clone()))
}

/// Mapeia "entrada não encontrada" para 404, infra para 500 e o restante para 400.
fn map_showcase_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    if is_entry_not_found(&errors) {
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

fn parse_idea_path(raw: &str) -> Result<crate::modules::showcase::domain::IdeaNumber, ApiError> {
    parse_idea_number(raw).map_err(ApiError::from)
}

/// Lista a vitrine publicamente (filtro por release/status + paginação).
#[utoipa::path(
    tag = "showcase",
    get,
    path = "/api/showcase",
    params(
        ("release", Query, description = "Release (MVP, R1..R4)"),
        ("status", Query, description = "Status (Planned, InProgress, Done)"),
        ("track", Query, description = "Trilha (Portfolio, Protheus)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página da vitrine", body = ShowcasePageOutDTO),
        (status = 400, description = "Filtro inválido", body = ErrorResponse),
    )
)]
pub async fn list_showcase(
    State(state): State<AppState>,
    query: Result<Query<ListShowcaseParams>, QueryRejection>,
) -> Result<Json<ShowcasePageOutDTO>, ApiError> {
    let Query(params) =
        query.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let output = ListShowcaseQuery::new(read_repository(&state))
        .execute(params)
        .await
        .map_err(map_showcase_error)?;
    Ok(Json(output))
}

/// Detalhe público de uma entrada por número da ideia.
#[utoipa::path(
    tag = "showcase",
    get,
    path = "/api/showcase/{idea}",
    params(("idea", description = "Número da ideia (1..24)")),
    responses(
        (status = 200, description = "Detalhe da entrada", body = ShowcaseEntryOutDTO),
        (status = 400, description = "Número de ideia inválido", body = ErrorResponse),
        (status = 404, description = "Entrada não encontrada", body = ErrorResponse),
    )
)]
pub async fn get_showcase_entry(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<ShowcaseEntryOutDTO>, ApiError> {
    let Path(idea) = path.map_err(|_| map_path_rejection())?;
    let idea_number = parse_idea_path(&idea)?;
    let output = GetShowcaseEntryQuery::new(read_repository(&state))
        .execute(idea_number)
        .await
        .map_err(map_showcase_error)?;
    Ok(Json(output))
}

/// Edita status, links, descrição, README, `project_ref` e mídias (Bearer JWT).
#[utoipa::path(
    tag = "showcase",
    put,
    path = "/api/showcase/{idea}",
    params(("idea", description = "Número da ideia (1..24)")),
    request_body = ShowcaseEntryInDTO,
    responses(
        (status = 200, description = "Entrada atualizada", body = ShowcaseEntryOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Entrada não encontrada", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_showcase_entry(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
    body: Result<Json<ShowcaseEntryInDTO>, JsonRejection>,
) -> Result<Json<ShowcaseEntryOutDTO>, ApiError> {
    let Path(idea) = path.map_err(|_| map_path_rejection())?;
    let idea_number = parse_idea_path(&idea)?;
    let Json(input) = body.map_err(map_json_rejection)?;
    let (entries, projects) = dependencies(&state);
    let output = UpdateShowcaseEntryUseCase::with_settings(
        entries,
        projects,
        state.showcase.settings.clone(),
    )
    .execute(idea_number, input)
    .await
    .map_err(map_showcase_error)?;
    Ok(Json(output))
}

/// Trilha pública "Modernização Protheus" (4 passos + prova viva do mock).
#[utoipa::path(
    tag = "showcase",
    get,
    path = "/api/protheus-track",
    responses(
        (status = 200, description = "Trilha com passos e prova viva", body = ProtheusTrackOutDTO),
        (status = 500, description = "Erro interno", body = ErrorResponse),
    )
)]
pub async fn get_protheus_track(
    State(state): State<AppState>,
) -> Result<Json<ProtheusTrackOutDTO>, ApiError> {
    let read = read_repository(&state);
    let proof = Arc::new(HttpProtheusTrackProofAdapter::new(
        state.gateway.settings.mock_protheus_url.clone(),
    ));
    let output = GetProtheusTrackQuery::new(read, proof)
        .execute()
        .await
        .map_err(|errors| {
            tracing::error!(?errors, "protheus track query failed");
            ApiError::Internal
        })?;
    Ok(Json(output))
}
