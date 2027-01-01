use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use shared_kernel::DomainErrors;

use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::modules::pdf::application::{
    is_database_error, message_list, CustomReportInDTO, GenerateCustomReportUseCase,
    GeneratePortfolioReportUseCase, PortfolioReportParams,
};
use crate::modules::pdf::domain::ports::PortfolioReportSource;
use crate::modules::pdf::infrastructure::{CatalogPortfolioSource, PdfChunkStream};
use crate::telemetry::metrics;
use crate::AppState;

const TEMPLATE_PORTFOLIO: &str = "portfolio";
const TEMPLATE_CUSTOM: &str = "custom";

fn map_pdf_error(errors: DomainErrors) -> ApiError {
    if is_database_error(&errors) {
        return ApiError::Internal;
    }
    ApiError::BadRequest(message_list(&errors))
}

fn record_failed(template: &str) {
    metrics::record_pdf_document(template, "failed");
}

fn parse_query<T>(query: Result<Query<T>, QueryRejection>) -> Result<T, ApiError> {
    query
        .map(|Query(value)| value)
        .map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload
        .map(|Json(value)| value)
        .map_err(|rejection| ApiError::BadRequest(vec![rejection.body_text()]))
}

fn pdf_response(stream: PdfChunkStream, filename: &str) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .header(header::CACHE_CONTROL, "no-store")
        .header("x-content-type-options", "nosniff")
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// Gera o relatório PDF do portfólio em streaming (Bearer JWT).
#[utoipa::path(
    tag = "pdf",
    get,
    path = "/api/pdf/reports/portfolio",
    params(
        ("status", Query, description = "Filtro opcional de status do projeto (Planned, InProgress, Completed, Cancelled, Archived)")
    ),
    responses(
        (status = 200, description = "Relatório PDF em streaming", body = Vec<u8>, content_type = "application/pdf"),
        (status = 400, description = "Filtro inválido", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn generate_portfolio_pdf_report(
    State(state): State<AppState>,
    auth: AuthUser,
    query: Result<Query<PortfolioReportParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    let params = parse_query(query).inspect_err(|_| {
        record_failed(TEMPLATE_PORTFOLIO);
    })?;
    let source: Arc<dyn PortfolioReportSource> =
        Arc::new(CatalogPortfolioSource::from_pool(state.db.clone()));
    let use_case = GeneratePortfolioReportUseCase::new(source, state.pdf.settings.clone());
    let report = use_case
        .execute(auth.claims.sub, params)
        .await
        .map_err(|errors| {
            record_failed(TEMPLATE_PORTFOLIO);
            map_pdf_error(errors)
        })?;
    let stream = PdfChunkStream::new(report, state.pdf.settings.chunk_bytes);
    Ok(pdf_response(stream, "portfolio-report.pdf"))
}

/// Gera um relatório PDF customizado em streaming (Bearer JWT).
#[utoipa::path(
    tag = "pdf",
    post,
    path = "/api/pdf/reports/custom",
    request_body = CustomReportInDTO,
    responses(
        (status = 200, description = "Relatório PDF em streaming", body = Vec<u8>, content_type = "application/pdf"),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 500, description = "Falha interna", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn generate_custom_pdf_report(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: Result<Json<CustomReportInDTO>, JsonRejection>,
) -> Result<Response, ApiError> {
    let input = parse_json(payload).inspect_err(|_| {
        record_failed(TEMPLATE_CUSTOM);
    })?;
    let use_case = GenerateCustomReportUseCase::new(state.pdf.settings.clone());
    let report = use_case
        .execute(auth.claims.sub, input)
        .await
        .map_err(|errors| {
            record_failed(TEMPLATE_CUSTOM);
            map_pdf_error(errors)
        })?;
    let stream = PdfChunkStream::new(report, state.pdf.settings.chunk_bytes);
    Ok(pdf_response(stream, "custom-report.pdf"))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, Request};
    use axum::Router;
    use chrono::{Duration, Utc};
    use http_body_util::BodyExt;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::*;
    use crate::config::{AuthConfig, PdfSettings};
    use crate::modules::bulk::BulkRuntime;
    use crate::modules::flags::FlagsRuntime;
    use crate::modules::gateway::GatewayRuntime;
    use crate::modules::identity::domain::ports::Claims;
    use crate::modules::identity::domain::Role;
    use crate::modules::pdf::PdfRuntime;

    fn state(settings: PdfSettings) -> AppState {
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
            bulk: BulkRuntime::default(),
            flags: FlagsRuntime::default(),
            pdf: PdfRuntime::new(settings),
            pricing: crate::modules::ml_pricing::PricingRuntime::default(),
            showcase: crate::modules::showcase::ShowcaseRuntime::default(),
        }
    }

    fn app(settings: PdfSettings) -> Router {
        crate::modules::pdf::interfaces::http::pdf_routes().with_state(state(settings))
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

    async fn body_json(response: Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap_or_else(|_| serde_json::json!({}))
    }

    async fn body_bytes(response: Response) -> (HeaderMap, Vec<u8>) {
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (headers, bytes.to_vec())
    }

    fn custom_body() -> serde_json::Value {
        serde_json::json!({
            "title": "Relatório Custom",
            "subtitle": "Teste",
            "sections": [{
                "heading": "Projetos",
                "paragraphs": ["Texto de teste"],
                "table": {
                    "headers": ["Nome", "Status"],
                    "rows": [["Alpha", "Planned"]]
                }
            }]
        })
    }

    #[tokio::test]
    async fn pdf_endpoints_require_authentication() {
        let app = app(PdfSettings::default());
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/pdf/reports/portfolio")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(body_json(response).await["errors"].is_array());

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("content-type", "application/json")
                    .body(Body::from(custom_body().to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(body_json(response).await["errors"].is_array());
    }

    #[tokio::test]
    async fn custom_report_streams_pdf_with_required_headers() {
        let app = app(PdfSettings::default());
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("authorization", format!("Bearer {}", token(Role::Member)))
                    .header("content-type", "application/json")
                    .body(Body::from(custom_body().to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let (headers, bytes) = body_bytes(response).await;
        assert_eq!(
            headers.get(header::CONTENT_TYPE).unwrap(),
            "application/pdf"
        );
        assert_eq!(
            headers.get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"custom-report.pdf\""
        );
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
        assert!(headers.get(header::CONTENT_LENGTH).is_none());
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
    }

    #[tokio::test]
    async fn custom_validation_accumulates_errors_without_touching_database() {
        let app = app(PdfSettings::default());
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("authorization", format!("Bearer {}", token(Role::Admin)))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "title": "",
                            "sections": [{"heading": "", "paragraphs": []}]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        let errors = json["errors"].as_array().expect("errors");
        assert_eq!(errors.len(), 3);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("authorization", format!("Bearer {}", token(Role::Admin)))
                    .header("content-type", "application/json")
                    .body(Body::from("{not-json"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(body_json(response).await["errors"].is_array());
    }

    #[tokio::test]
    async fn custom_report_respects_configured_limits_and_chunk_size() {
        let settings = PdfSettings {
            max_sections: 1,
            max_rows: 1,
            chunk_bytes: 64,
        };
        let app = app(settings);
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("authorization", format!("Bearer {}", token(Role::Member)))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "title": "Limites",
                            "sections": [
                                {"heading": "A", "paragraphs": ["x"]},
                                {"heading": "B", "paragraphs": ["y"]}
                            ]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert!(json["errors"][0]
            .as_str()
            .expect("message")
            .contains("at most 1 sections"));

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pdf/reports/custom")
                    .header("authorization", format!("Bearer {}", token(Role::Member)))
                    .header("content-type", "application/json")
                    .body(Body::from(custom_body().to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let (_, bytes) = body_bytes(response).await;
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
    }

    #[tokio::test]
    async fn portfolio_invalid_status_and_query_errors_return_400() {
        let app = app(PdfSettings::default());
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/pdf/reports/portfolio?status=unknown")
                    .header("authorization", format!("Bearer {}", token(Role::Member)))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let json = body_json(response).await;
        assert_eq!(json["errors"][0], "invalid project status");

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/pdf/reports/portfolio?status=Completed&status=Planned")
                    .header("authorization", format!("Bearer {}", token(Role::Member)))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(body_json(response).await["errors"].is_array());
    }
}
