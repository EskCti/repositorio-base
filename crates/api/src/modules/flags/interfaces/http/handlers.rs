use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::Json;
use shared_kernel::DomainErrors;

use crate::modules::flags::application::dto::{
    CreateFlagInDTO, EvaluateFlagOutDTO, EvaluateFlagParams, FeatureFlagOutDTO,
    FeatureFlagPageOutDTO, FlagAuditPageOutDTO, ListFlagHistoryParams, ListFlagsParams,
    UpdateFlagInDTO,
};
use crate::modules::flags::application::{
    is_conflict, is_database_error, is_flag_not_found, is_forbidden, message_list,
    ArchiveFlagUseCase, CreateFlagUseCase, EvaluateFlagUseCase, GetFlagUseCase,
    ListFlagHistoryUseCase, ListFlagsUseCase, UpdateFlagUseCase,
};
use crate::modules::flags::domain::ports::{FeatureFlagRepository, FlagAuditRepository};
use crate::modules::flags::domain::FlagId;
use crate::modules::flags::infrastructure::{SqlxFeatureFlagRepository, SqlxFlagAuditRepository};
use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::AppState;

fn flags_repository(state: &AppState) -> Arc<dyn FeatureFlagRepository> {
    Arc::new(SqlxFeatureFlagRepository::new(state.db.clone()))
}

fn audit_repository(state: &AppState) -> Arc<dyn FlagAuditRepository> {
    Arc::new(SqlxFlagAuditRepository::new(state.db.clone()))
}

fn map_flags_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    let messages = message_list(&errors);
    if is_forbidden(&errors) {
        ApiError::Forbidden(messages)
    } else if is_flag_not_found(&errors) {
        ApiError::NotFound(messages)
    } else if is_conflict(&errors) {
        ApiError::Conflict(messages)
    } else {
        ApiError::BadRequest(messages)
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

fn parse_flag_path(path: Result<Path<String>, PathRejection>) -> Result<FlagId, ApiError> {
    let Path(raw) =
        path.map_err(|_| ApiError::BadRequest(vec!["invalid path parameter".into()]))?;
    FlagId::parse(&raw).map_err(ApiError::from)
}

fn parse_evaluate_path(
    path: Result<Path<(String, String)>, PathRejection>,
) -> Result<(String, String), ApiError> {
    path.map(|Path((environment, key))| (environment, key))
        .map_err(|_| ApiError::BadRequest(vec!["invalid path parameter".into()]))
}

/// Cria uma feature flag (apenas admin).
#[utoipa::path(
    tag = "flags",
    post,
    path = "/api/flags",
    request_body = CreateFlagInDTO,
    responses(
        (status = 201, description = "Flag criada", body = FeatureFlagOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Apenas admin", body = ErrorResponse),
        (status = 409, description = "Chave já existente no ambiente", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_flag(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: Result<Json<CreateFlagInDTO>, JsonRejection>,
) -> Result<(StatusCode, Json<FeatureFlagOutDTO>), ApiError> {
    let input = parse_json(payload)?;
    let output = CreateFlagUseCase::new(
        flags_repository(&state),
        audit_repository(&state),
        state.flags.cache.clone(),
    )
    .execute(auth.claims.role, auth.claims.sub, input)
    .await
    .map_err(map_flags_error)?;
    Ok((StatusCode::CREATED, Json(output)))
}

/// Lista feature flags com filtros opcionais e paginação.
#[utoipa::path(
    tag = "flags",
    get,
    path = "/api/flags",
    params(
        ("environment", Query, description = "Ambiente (development, staging, production)"),
        ("status", Query, description = "Status (active, archived)"),
        ("q", Query, description = "Busca textual em key e name (case-insensitive)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página de flags", body = FeatureFlagPageOutDTO),
        (status = 400, description = "Filtro ou paginação inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_flags(
    State(state): State<AppState>,
    _auth: AuthUser,
    query: Result<Query<ListFlagsParams>, QueryRejection>,
) -> Result<Json<FeatureFlagPageOutDTO>, ApiError> {
    let params = parse_query(query)?;
    let output = ListFlagsUseCase::new(flags_repository(&state))
        .execute(params)
        .await
        .map_err(map_flags_error)?;
    Ok(Json(output))
}

/// Consulta o detalhe de uma feature flag.
#[utoipa::path(
    tag = "flags",
    get,
    path = "/api/flags/{id}",
    params(("id", description = "ID da flag (UUID)")),
    responses(
        (status = 200, description = "Detalhe da flag", body = FeatureFlagOutDTO),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Flag não encontrada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_flag(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<FeatureFlagOutDTO>, ApiError> {
    let flag_id = parse_flag_path(path)?;
    let output = GetFlagUseCase::new(flags_repository(&state))
        .execute(flag_id)
        .await
        .map_err(map_flags_error)?;
    Ok(Json(output))
}

/// Atualiza parcialmente uma feature flag (apenas admin).
#[utoipa::path(
    tag = "flags",
    put,
    path = "/api/flags/{id}",
    params(("id", description = "ID da flag (UUID)")),
    request_body = UpdateFlagInDTO,
    responses(
        (status = 200, description = "Flag atualizada", body = FeatureFlagOutDTO),
        (status = 400, description = "Erro de validação ou campo imutável", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Apenas admin", body = ErrorResponse),
        (status = 404, description = "Flag não encontrada", body = ErrorResponse),
        (status = 409, description = "Flag arquivada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_flag(
    State(state): State<AppState>,
    auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
    payload: Result<Json<UpdateFlagInDTO>, JsonRejection>,
) -> Result<Json<FeatureFlagOutDTO>, ApiError> {
    let flag_id = parse_flag_path(path)?;
    let input = parse_json(payload)?;
    let output = UpdateFlagUseCase::new(
        flags_repository(&state),
        audit_repository(&state),
        state.flags.cache.clone(),
    )
    .execute(auth.claims.role, auth.claims.sub, flag_id, input)
    .await
    .map_err(map_flags_error)?;
    Ok(Json(output))
}

/// Arquiva uma feature flag (apenas admin).
#[utoipa::path(
    tag = "flags",
    post,
    path = "/api/flags/{id}/archive",
    params(("id", description = "ID da flag (UUID)")),
    responses(
        (status = 200, description = "Flag arquivada", body = FeatureFlagOutDTO),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Apenas admin", body = ErrorResponse),
        (status = 404, description = "Flag não encontrada", body = ErrorResponse),
        (status = 409, description = "Flag já arquivada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn archive_flag(
    State(state): State<AppState>,
    auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<FeatureFlagOutDTO>, ApiError> {
    let flag_id = parse_flag_path(path)?;
    let output = ArchiveFlagUseCase::new(
        flags_repository(&state),
        audit_repository(&state),
        state.flags.cache.clone(),
    )
    .execute(auth.claims.role, auth.claims.sub, flag_id)
    .await
    .map_err(map_flags_error)?;
    Ok(Json(output))
}

/// Lista o histórico paginado de auditoria de uma feature flag.
#[utoipa::path(
    tag = "flags",
    get,
    path = "/api/flags/{id}/history",
    params(
        ("id", description = "ID da flag (UUID)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Histórico paginado", body = FlagAuditPageOutDTO),
        (status = 400, description = "ID ou paginação inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Flag não encontrada", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_flag_history(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ListFlagHistoryParams>, QueryRejection>,
) -> Result<Json<FlagAuditPageOutDTO>, ApiError> {
    let flag_id = parse_flag_path(path)?;
    let params = parse_query(query)?;
    let output = ListFlagHistoryUseCase::new(flags_repository(&state), audit_repository(&state))
        .execute(flag_id, params)
        .await
        .map_err(map_flags_error)?;
    Ok(Json(output))
}

/// Avalia uma feature flag de forma determinística (Bearer JWT, header `X-Cache`).
#[utoipa::path(
    tag = "flags",
    get,
    path = "/api/flags/evaluate/{environment}/{key}",
    params(
        ("environment", Path, description = "Ambiente (development, staging, production)"),
        ("key", Path, description = "Chave da flag"),
        ("subject", Query, description = "Subject opcional (até 100 caracteres)"),
    ),
    responses(
        (status = 200, description = "Resultado da avaliação", body = EvaluateFlagOutDTO),
        (status = 400, description = "Ambiente, chave ou subject inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn evaluate_flag(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<EvaluateFlagParams>, QueryRejection>,
) -> Result<
    (
        [(header::HeaderName, &'static str); 1],
        Json<EvaluateFlagOutDTO>,
    ),
    ApiError,
> {
    let (environment, key) = parse_evaluate_path(path)?;
    let params = parse_query(query)?;
    let outcome = EvaluateFlagUseCase::new(flags_repository(&state), state.flags.cache.clone())
        .execute(&environment, &key, params.subject.as_deref())
        .await
        .map_err(map_flags_error)?;
    let cache_header = if outcome.cache_hit { "HIT" } else { "MISS" };
    Ok((
        [(header::HeaderName::from_static("x-cache"), cache_header)],
        Json(EvaluateFlagOutDTO::from_outcome(&outcome)),
    ))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use axum::response::IntoResponse;
    use axum::Router;
    use chrono::{Duration, Utc};
    use http_body_util::BodyExt;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::*;
    use crate::config::AuthConfig;
    use crate::modules::flags::FlagsRuntime;
    use crate::modules::identity::domain::ports::Claims;
    use crate::modules::identity::domain::Role;

    fn state() -> AppState {
        let db = sqlx::PgPool::connect_lazy(
            "postgres://postgres:postgres@localhost:5432/portfolio_base",
        )
        .expect("lazy pool");
        AppState {
            db,
            auth: AuthConfig {
                jwt_secret: "test-secret".into(),
                jwt_ttl_minutes: 60,
            },
            gateway: crate::modules::gateway::GatewayRuntime::default(),
            bulk: crate::modules::bulk::BulkRuntime::default(),
            flags: FlagsRuntime::default(),
            pdf: crate::modules::pdf::PdfRuntime::default(),
            pricing: crate::modules::ml_pricing::PricingRuntime::default(),
            showcase: crate::modules::showcase::ShowcaseRuntime::default(),
        }
    }

    fn app() -> Router {
        crate::modules::flags::interfaces::http::flags_routes().with_state(state())
    }

    fn token(role: Role) -> String {
        let claims = Claims {
            sub: Uuid::new_v4(),
            role,
            exp: (Utc::now() + Duration::minutes(5)).timestamp(),
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(b"test-secret"),
        )
        .unwrap()
    }

    async fn body_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap_or_else(
            |_| serde_json::json!({ "raw": String::from_utf8_lossy(&bytes).to_string() }),
        )
    }

    #[tokio::test]
    async fn all_flag_endpoints_require_authentication() {
        let app = app();
        for (method, uri) in [
            ("POST", "/api/flags"),
            ("GET", "/api/flags"),
            ("GET", "/api/flags/00000000-0000-0000-0000-000000000001"),
            ("PUT", "/api/flags/00000000-0000-0000-0000-000000000001"),
            (
                "POST",
                "/api/flags/00000000-0000-0000-0000-000000000001/archive",
            ),
            (
                "GET",
                "/api/flags/00000000-0000-0000-0000-000000000001/history",
            ),
            (
                "GET",
                "/api/flags/evaluate/production/checkout-v2?subject=alice",
            ),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(uri)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {uri}"
            );
            let json = body_json(response).await;
            assert!(json["errors"].is_array());
        }
    }

    #[tokio::test]
    async fn member_is_forbidden_on_writes_without_touching_database() {
        let app = app();
        let auth = format!("Bearer {}", token(Role::Member));
        let id = "00000000-0000-0000-0000-000000000001";

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/flags")
                    .header("authorization", &auth)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"key":"checkout-v2","environment":"production","name":"Checkout V2"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "forbidden");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!("/api/flags/{id}"))
                    .header("authorization", &auth)
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"enabled":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/flags/{id}/archive"))
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn path_query_and_json_validation_returns_400_without_database() {
        let app = app();
        let auth = format!("Bearer {}", token(Role::Admin));

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/flags/not-a-uuid")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid feature flag id");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/flags?status=unknown")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid flag status");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/flags/evaluate/qa/checkout-v2")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid flag environment");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/flags")
                    .header("authorization", &auth)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"key":"Invalid Key!","environment":"production","name":"","rollout_percentage":150}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"].as_array().unwrap().len(), 3);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/flags")
                    .header("authorization", &auth)
                    .header("content-type", "application/json")
                    .body(Body::from("not-json"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert!(json["errors"][0].is_string());
    }

    #[test]
    fn maps_error_categories_to_http_errors() {
        assert!(matches!(
            map_flags_error(DomainErrors::single("database error")),
            ApiError::Internal
        ));
        assert!(matches!(
            map_flags_error(DomainErrors::single("flag not found")),
            ApiError::NotFound(_)
        ));
        assert!(matches!(
            map_flags_error(DomainErrors::single("forbidden")),
            ApiError::Forbidden(_)
        ));
        assert!(matches!(
            map_flags_error(DomainErrors::single("flag key already exists")),
            ApiError::Conflict(_)
        ));
        assert!(matches!(
            map_flags_error(DomainErrors::single("flag is archived")),
            ApiError::Conflict(_)
        ));
        assert!(matches!(
            map_flags_error(DomainErrors::single("flag key is immutable")),
            ApiError::BadRequest(_)
        ));

        let response = ApiError::Conflict(vec!["conflict".into()]).into_response();
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }
}
