use std::sync::Arc;

use axum::extract::multipart::{Multipart, MultipartError, MultipartRejection};
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use shared_kernel::DomainErrors;

use crate::modules::bulk::application::create_bulk_job::CreateBulkJobInput;
use crate::modules::bulk::application::dto::{
    BulkJobCreatedOutDTO, BulkJobOutDTO, BulkJobPageOutDTO, BulkRowErrorPageOutDTO, BulkUploadForm,
    ListBulkJobErrorsParams, ListBulkJobsParams,
};
use crate::modules::bulk::application::{
    is_database_error, is_file_too_large, is_job_not_found, message_list, CreateBulkJobUseCase,
    GetBulkJobUseCase, ListBulkJobErrorsUseCase, ListBulkJobsUseCase,
};
use crate::modules::bulk::domain::ports::{BulkJobRepository, BulkRowErrorRepository};
use crate::modules::bulk::domain::JobId;
use crate::modules::bulk::infrastructure::{SqlxBulkJobRepository, SqlxBulkRowErrorRepository};
use crate::modules::bulk::processor_from_pool;
use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::AppState;

fn jobs_repository(state: &AppState) -> Arc<dyn BulkJobRepository> {
    Arc::new(SqlxBulkJobRepository::new(state.db.clone()))
}

fn row_errors_repository(state: &AppState) -> Arc<dyn BulkRowErrorRepository> {
    Arc::new(SqlxBulkRowErrorRepository::new(state.db.clone()))
}

fn map_bulk_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    let messages = message_list(&errors);
    if is_file_too_large(&errors) {
        ApiError::PayloadTooLarge(messages)
    } else if is_job_not_found(&errors) {
        ApiError::NotFound(messages)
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

fn parse_job_path(path: Result<Path<String>, PathRejection>) -> Result<JobId, ApiError> {
    let Path(raw) =
        path.map_err(|_| ApiError::BadRequest(vec!["invalid path parameter".into()]))?;
    JobId::parse(&raw).map_err(ApiError::from)
}

async fn dispatch_job(state: &AppState, job_id: JobId) -> Result<(), ApiError> {
    if let Some(runner) = &state.bulk.runner {
        return runner.enqueue(job_id).await.map_err(map_bulk_error);
    }
    let processor = processor_from_pool(state.db.clone(), state.bulk.settings.max_rows);
    if state.bulk.settings.sync_processing {
        processor.process(job_id).await.map_err(map_bulk_error)?;
    } else {
        tokio::spawn(async move {
            if let Err(errors) = processor.process(job_id).await {
                tracing::error!(job_id = %job_id, ?errors, "bulk job processing failed");
            }
        });
    }
    Ok(())
}

/// Envia um arquivo CSV/XML de pedidos (multipart `file`) e cria um job (Bearer JWT).
#[utoipa::path(
    tag = "bulk",
    post,
    path = "/api/bulk/jobs",
    request_body(
        content = inline(BulkUploadForm),
        content_type = "multipart/form-data",
        description = "Arquivo CSV ou XML no campo `file`"
    ),
    responses(
        (status = 202, description = "Job criado e enfileirado", body = BulkJobCreatedOutDTO),
        (status = 200, description = "Conteúdo idêntico já enviado pelo usuário", body = BulkJobCreatedOutDTO),
        (status = 400, description = "Arquivo inválido ou formato não suportado", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 413, description = "Arquivo acima do limite", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_bulk_job(
    State(state): State<AppState>,
    auth: AuthUser,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<(StatusCode, Json<BulkJobCreatedOutDTO>), ApiError> {
    let mut multipart =
        multipart.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let mut uploaded: Option<CreateBulkJobInput> = None;
    while let Some(field) = multipart.next_field().await.map_err(map_multipart_error)? {
        if field.name() != Some("file") {
            continue;
        }
        let file_name = field.file_name().map(str::to_string).ok_or_else(|| {
            ApiError::BadRequest(vec!["file field must include a file name".into()])
        })?;
        let content = field.bytes().await.map_err(map_multipart_error)?.to_vec();
        uploaded = Some(CreateBulkJobInput { file_name, content });
        break;
    }
    let input =
        uploaded.ok_or_else(|| ApiError::BadRequest(vec!["file field is required".into()]))?;

    let created =
        CreateBulkJobUseCase::new(jobs_repository(&state), state.bulk.settings.max_file_bytes)
            .execute(auth.claims.sub, input)
            .await
            .map_err(map_bulk_error)?;
    if !created.deduplicated {
        let job_id = JobId::parse(&created.job.id).map_err(ApiError::from)?;
        dispatch_job(&state, job_id).await?;
        return Ok((StatusCode::ACCEPTED, Json(created)));
    }
    Ok((StatusCode::OK, Json(created)))
}

/// Lista jobs em lote com filtro opcional por status e paginação (Bearer JWT).
#[utoipa::path(
    tag = "bulk",
    get,
    path = "/api/bulk/jobs",
    params(
        ("status", Query, description = "Status (Pending, Processing, Completed, CompletedWithErrors, Failed)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página de jobs", body = BulkJobPageOutDTO),
        (status = 400, description = "Filtro ou paginação inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_bulk_jobs(
    State(state): State<AppState>,
    _auth: AuthUser,
    query: Result<Query<ListBulkJobsParams>, QueryRejection>,
) -> Result<Json<BulkJobPageOutDTO>, ApiError> {
    let Query(params) =
        query.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let output = ListBulkJobsUseCase::new(jobs_repository(&state))
        .execute(params)
        .await
        .map_err(map_bulk_error)?;
    Ok(Json(output))
}

/// Consulta o detalhe de um job em lote (Bearer JWT).
#[utoipa::path(
    tag = "bulk",
    get,
    path = "/api/bulk/jobs/{id}",
    params(("id", description = "ID do job (UUID)")),
    responses(
        (status = 200, description = "Detalhe do job", body = BulkJobOutDTO),
        (status = 400, description = "ID inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Job não encontrado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_bulk_job(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<BulkJobOutDTO>, ApiError> {
    let job_id = parse_job_path(path)?;
    let output = GetBulkJobUseCase::new(jobs_repository(&state))
        .execute(job_id)
        .await
        .map_err(map_bulk_error)?;
    Ok(Json(output))
}

/// Lista o relatório paginado de erros de linha de um job (Bearer JWT).
#[utoipa::path(
    tag = "bulk",
    get,
    path = "/api/bulk/jobs/{id}/errors",
    params(
        ("id", description = "ID do job (UUID)"),
        ("page", Query, description = "Página (>= 1)"),
        ("per_page", Query, description = "Itens por página (1..100)"),
    ),
    responses(
        (status = 200, description = "Página de erros do job", body = BulkRowErrorPageOutDTO),
        (status = 400, description = "ID ou parâmetros inválidos", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Job não encontrado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_bulk_job_errors(
    State(state): State<AppState>,
    _auth: AuthUser,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ListBulkJobErrorsParams>, QueryRejection>,
) -> Result<Json<BulkRowErrorPageOutDTO>, ApiError> {
    let job_id = parse_job_path(path)?;
    let Query(params) =
        query.map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))?;
    let output =
        ListBulkJobErrorsUseCase::new(jobs_repository(&state), row_errors_repository(&state))
            .execute(job_id, params)
            .await
            .map_err(map_bulk_error)?;
    Ok(Json(output))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::response::IntoResponse;
    use chrono::{Duration, Utc};
    use http_body_util::BodyExt;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::*;
    use crate::config::{AuthConfig, BulkSettings};
    use crate::modules::bulk::BulkRuntime;
    use crate::modules::flags::FlagsRuntime;
    use crate::modules::gateway::GatewayRuntime;
    use crate::modules::identity::domain::ports::Claims;
    use crate::modules::identity::domain::Role;

    fn state(settings: BulkSettings) -> AppState {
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
            gateway: GatewayRuntime::default(),
            bulk: BulkRuntime::new(settings),
            flags: FlagsRuntime::default(),
            pdf: crate::modules::pdf::PdfRuntime::default(),
            pricing: crate::modules::ml_pricing::PricingRuntime::default(),
            showcase: crate::modules::showcase::ShowcaseRuntime::default(),
        }
    }

    fn token() -> String {
        let claims = Claims {
            sub: Uuid::new_v4(),
            role: Role::Member,
            exp: (Utc::now() + Duration::minutes(5)).timestamp(),
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(b"test-secret"),
        )
        .unwrap()
    }

    fn app(settings: BulkSettings) -> Router {
        crate::modules::bulk::interfaces::http::bulk_routes(&settings).with_state(state(settings))
    }

    use axum::Router;

    async fn body_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap_or_else(
            |_| serde_json::json!({ "raw": String::from_utf8_lossy(&bytes).to_string() }),
        )
    }

    fn multipart_body(filename: &str, content: &[u8]) -> (String, Vec<u8>) {
        let boundary = "----BULKTESTBOUNDARY";
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(content);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        (format!("multipart/form-data; boundary={boundary}"), body)
    }

    #[tokio::test]
    async fn all_bulk_endpoints_require_authentication() {
        let app = app(BulkSettings::default());
        for (method, uri) in [
            ("POST", "/api/bulk/jobs"),
            ("GET", "/api/bulk/jobs"),
            ("GET", "/api/bulk/jobs/00000000-0000-0000-0000-000000000001"),
            (
                "GET",
                "/api/bulk/jobs/00000000-0000-0000-0000-000000000001/errors",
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
    async fn upload_rejects_bad_requests_before_touching_database() {
        let settings = BulkSettings {
            max_file_bytes: 4,
            ..BulkSettings::default()
        };
        let app = app(settings);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/bulk/jobs")
                    .header("authorization", format!("Bearer {}", token()))
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert!(json["errors"][0].is_string());

        let boundary = "----BULKTESTBOUNDARY";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"other\"\r\n\r\nvalue\r\n--{boundary}--\r\n"
        );
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/bulk/jobs")
                    .header("authorization", format!("Bearer {}", token()))
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "file field is required");

        let (content_type, body) = multipart_body("a.csv", b"12345");
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/bulk/jobs")
                    .header("authorization", format!("Bearer {}", token()))
                    .header("content-type", content_type)
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "file exceeds maximum size of 4 bytes");
    }

    #[tokio::test]
    async fn path_query_and_status_validation_returns_400_without_database() {
        let app = app(BulkSettings::default());
        let auth = format!("Bearer {}", token());

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bulk/jobs/not-a-uuid")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid bulk job id");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bulk/jobs/not-a-uuid/errors")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bulk/jobs?status=invalid")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid bulk job status");

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bulk/jobs?page=nope")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/bulk/jobs/00000000-0000-0000-0000-000000000001/errors?page=nope")
                    .header("authorization", &auth)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn maps_error_categories_and_multipart_payload_limit() {
        assert!(matches!(
            map_bulk_error(DomainErrors::single("database error")),
            ApiError::Internal
        ));
        assert!(matches!(
            map_bulk_error(DomainErrors::single("bulk job not found")),
            ApiError::NotFound(_)
        ));
        assert!(matches!(
            map_bulk_error(DomainErrors::single("file exceeds maximum size of 4 bytes")),
            ApiError::PayloadTooLarge(_)
        ));
        assert!(matches!(
            map_bulk_error(DomainErrors::single("invalid file")),
            ApiError::BadRequest(_)
        ));
        let response = ApiError::PayloadTooLarge(vec!["too large".into()]).into_response();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
