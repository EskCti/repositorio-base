use std::sync::Arc;

use axum::extract::multipart::{Multipart, MultipartError, MultipartRejection};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use shared_kernel::DomainErrors;

use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::modules::ml_pricing::application::dto::{
    DivergenceReportDTO, ListDivergencesParams, ListOffersParams, OfferImportReportDTO, OfferInDTO,
    OfferOutDTO, OfferPageOutDTO, PricingImportForm, PricingSimulationInDTO,
    PricingSimulationOutDTO,
};
use crate::modules::ml_pricing::application::{
    is_database_error, is_offer_conflict, is_offer_not_found, message_list, CreateOfferUseCase,
    DeleteOfferUseCase, GetOfferQuery, ImportOffersUseCase, ListDivergencesQuery, ListOffersQuery,
    SimulatePricingUseCase, UpdateOfferUseCase,
};
use crate::modules::ml_pricing::domain::ports::{OfferReadRepository, OfferRepository};
use crate::modules::ml_pricing::domain::OfferId;
use crate::modules::ml_pricing::infrastructure::{
    CsvOfferImportSource, SqlxOfferReadRepository, SqlxOfferRepository,
};
use crate::AppState;

fn offer_repository(state: &AppState) -> Arc<dyn OfferRepository> {
    Arc::new(SqlxOfferRepository::new(state.db.clone()))
}

fn offer_read_repository(state: &AppState) -> Arc<dyn OfferReadRepository> {
    Arc::new(SqlxOfferReadRepository::new(state.db.clone()))
}

fn map_pricing_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    let messages = message_list(&errors);
    if is_offer_not_found(&errors) {
        ApiError::NotFound(messages)
    } else if is_offer_conflict(&errors) {
        ApiError::Conflict(messages)
    } else {
        ApiError::BadRequest(messages)
    }
}

fn map_multipart_error(error: MultipartError) -> ApiError {
    let status = error.status();
    let message = error.body_text();
    if status == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::PayloadTooLarge(vec![message])
    } else if status.is_server_error() {
        ApiError::Internal
    } else {
        ApiError::BadRequest(vec![message])
    }
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload
        .map(|Json(value)| value)
        .map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))
}

fn parse_query<T>(query: Result<Query<T>, QueryRejection>) -> Result<T, ApiError> {
    query
        .map(|Query(value)| value)
        .map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))
}

fn parse_offer_path(path: Result<Path<String>, PathRejection>) -> Result<OfferId, ApiError> {
    let Path(raw) =
        path.map_err(|_| ApiError::BadRequest(vec!["invalid path parameter".into()]))?;
    OfferId::parse(&raw).map_err(ApiError::from)
}

/// Cria uma oferta (Bearer JWT; `admin` ou `member`).
#[utoipa::path(
    tag = "ml-pricing",
    post,
    path = "/api/pricing/offers",
    request_body = OfferInDTO,
    responses(
        (status = 201, description = "Oferta criada", body = OfferOutDTO),
        (status = 400, description = "Erro de validação acumulado", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 409, description = "Código de oferta já existente", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_offer(
    State(state): State<AppState>,
    _auth: AuthUser,
    payload: Result<Json<OfferInDTO>, JsonRejection>,
) -> Result<(StatusCode, Json<OfferOutDTO>), ApiError> {
    let input = parse_json(payload)?;
    let output = CreateOfferUseCase::new(offer_repository(&state))
        .execute(input)
        .await
        .map_err(map_pricing_error)?;
    Ok((StatusCode::CREATED, Json(output)))
}

/// Lista ofertas do painel de margens com filtros e paginação (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    get,
    path = "/api/pricing/offers",
    params(
        ("code", Query, description = "Filtro por código (ILIKE)"),
        ("title", Query, description = "Filtro por título (ILIKE)"),
        ("status", Query, description = "Status (Active, Inactive)"),
        ("severity", Query, description = "Severidade de divergência (Low, Medium, High, Critical)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página de ofertas com margens calculadas", body = OfferPageOutDTO),
        (status = 400, description = "Filtro ou paginação inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_offers(
    State(state): State<AppState>,
    _auth: AuthUser,
    query: Result<Query<ListOffersParams>, QueryRejection>,
) -> Result<Json<OfferPageOutDTO>, ApiError> {
    let params = parse_query(query)?;
    let output = ListOffersQuery::new(offer_read_repository(&state))
        .execute(params)
        .await
        .map_err(map_pricing_error)?;
    Ok(Json(output))
}

/// Consulta o detalhe de uma oferta com cálculo e divergências (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    get,
    path = "/api/pricing/offers/{id}",
    params(("id", description = "ID da oferta (UUID)")),
    responses(
        (status = 200, description = "Detalhe da oferta", body = OfferOutDTO),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Oferta não encontrada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_offer(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<OfferOutDTO>, ApiError> {
    let id = parse_offer_path(path)?;
    let output = GetOfferQuery::new(offer_read_repository(&state))
        .execute(id)
        .await
        .map_err(map_pricing_error)?;
    Ok(Json(output))
}

/// Atualiza uma oferta existente (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    put,
    path = "/api/pricing/offers/{id}",
    params(("id", description = "ID da oferta (UUID)")),
    request_body = OfferInDTO,
    responses(
        (status = 200, description = "Oferta atualizada", body = OfferOutDTO),
        (status = 400, description = "Erro de validação acumulado", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Oferta não encontrada", body = ErrorResponse),
        (status = 409, description = "Código de oferta já existente", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_offer(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
    payload: Result<Json<OfferInDTO>, JsonRejection>,
) -> Result<Json<OfferOutDTO>, ApiError> {
    let id = parse_offer_path(path)?;
    let input = parse_json(payload)?;
    let output = UpdateOfferUseCase::new(offer_repository(&state))
        .execute(id, input)
        .await
        .map_err(map_pricing_error)?;
    Ok(Json(output))
}

/// Exclui uma oferta existente (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    delete,
    path = "/api/pricing/offers/{id}",
    params(("id", description = "ID da oferta (UUID)")),
    responses(
        (status = 204, description = "Oferta excluída"),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Oferta não encontrada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_offer(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let id = parse_offer_path(path)?;
    DeleteOfferUseCase::new(offer_repository(&state))
        .execute(id)
        .await
        .map_err(map_pricing_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Simula o cálculo de "você recebe"/lucro/margem/preço sugerido (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    post,
    path = "/api/pricing/simulate",
    request_body = PricingSimulationInDTO,
    responses(
        (status = 200, description = "Cálculo da simulação", body = PricingSimulationOutDTO),
        (status = 400, description = "Erro de validação/preço sugerido inviável", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn simulate_pricing(
    State(_state): State<AppState>,
    _auth: AuthUser,
    payload: Result<Json<PricingSimulationInDTO>, JsonRejection>,
) -> Result<Json<PricingSimulationOutDTO>, ApiError> {
    let input = parse_json(payload)?;
    let output = SimulatePricingUseCase::new()
        .execute(input)
        .map_err(map_pricing_error)?;
    Ok(Json(output))
}

/// Importa ofertas de CSV multipart (`file`) com relatório de rejeitadas (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    post,
    path = "/api/pricing/import",
    request_body(
        content = inline(PricingImportForm),
        content_type = "multipart/form-data",
        description = "Arquivo CSV no campo `file` com o cabeçalho canônico de 11 colunas"
    ),
    responses(
        (status = 200, description = "Relatório de importação", body = OfferImportReportDTO),
        (status = 400, description = "Cabeçalho inválido, arquivo vazio ou limite de linhas excedido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 413, description = "Arquivo acima do limite", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn import_offers(
    State(state): State<AppState>,
    _auth: AuthUser,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Json<OfferImportReportDTO>, ApiError> {
    let mut multipart =
        multipart.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let mut content: Option<Vec<u8>> = None;
    while let Some(field) = multipart.next_field().await.map_err(map_multipart_error)? {
        if field.name() != Some("file") {
            continue;
        }
        let bytes = field.bytes().await.map_err(map_multipart_error)?;
        content = Some(bytes.to_vec());
        break;
    }
    let content =
        content.ok_or_else(|| ApiError::BadRequest(vec!["file field is required".into()]))?;
    if content.len() > state.pricing.settings.import_max_bytes {
        return Err(ApiError::PayloadTooLarge(vec![
            "import file exceeds maximum size".into(),
        ]));
    }
    let output = ImportOffersUseCase::new(
        offer_repository(&state),
        Arc::new(CsvOfferImportSource::new()),
        state.pricing.settings.import_max_rows,
    )
    .execute(&content)
    .await
    .map_err(map_pricing_error)?;
    Ok(Json(output))
}

/// Lista o relatório de divergências com filtros e paginação (Bearer JWT).
#[utoipa::path(
    tag = "ml-pricing",
    get,
    path = "/api/pricing/divergences",
    params(
        ("severity", Query, description = "Severidade (Low, Medium, High, Critical)"),
        ("kind", Query, description = "Tipo (Loss, MarginBelowTarget, MissingCost, MissingTaxData, InvalidTaxData)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Relatório de divergências", body = DivergenceReportDTO),
        (status = 400, description = "Filtro ou paginação inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_divergences(
    State(state): State<AppState>,
    _auth: AuthUser,
    query: Result<Query<ListDivergencesParams>, QueryRejection>,
) -> Result<Json<DivergenceReportDTO>, ApiError> {
    let params = parse_query(query)?;
    let output = ListDivergencesQuery::new(offer_read_repository(&state))
        .execute(params)
        .await
        .map_err(map_pricing_error)?;
    Ok(Json(output))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_pricing_error_maps_domain_classifications() {
        assert!(matches!(
            map_pricing_error(DomainErrors::single("database error")),
            ApiError::Internal
        ));
        assert!(matches!(
            map_pricing_error(DomainErrors::single("offer not found")),
            ApiError::NotFound(_)
        ));
        assert!(matches!(
            map_pricing_error(DomainErrors::single("offer code already exists")),
            ApiError::Conflict(_)
        ));
        assert!(matches!(
            map_pricing_error(DomainErrors::single("other")),
            ApiError::BadRequest(_)
        ));
    }

    #[test]
    fn parse_offer_path_validates_uuid() {
        assert!(parse_offer_path(Ok(Path("not-a-uuid".into()))).is_err());
        let id = uuid::Uuid::new_v4();
        assert_eq!(
            parse_offer_path(Ok(Path(id.to_string())))
                .unwrap()
                .into_inner(),
            id
        );
    }
}
