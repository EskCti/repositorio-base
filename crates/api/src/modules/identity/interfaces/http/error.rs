use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use shared_kernel::DomainErrors;
use utoipa::ToSchema;

/// Contrato de erro da API — sempre a lista completa de mensagens (RN-008).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub errors: Vec<String>,
}

impl ErrorResponse {
    pub fn from_domain(errors: &DomainErrors) -> Self {
        Self {
            errors: errors
                .as_slice()
                .iter()
                .map(|error| error.message().to_string())
                .collect(),
        }
    }

    pub fn single(message: impl Into<String>) -> Self {
        Self {
            errors: vec![message.into()],
        }
    }
}

/// Erro HTTP tipado do BC Identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    BadRequest(Vec<String>),
    Unauthorized(Vec<String>),
    Forbidden(Vec<String>),
    NotFound(Vec<String>),
    Conflict(Vec<String>),
    PayloadTooLarge(Vec<String>),
    TooManyRequests {
        errors: Vec<String>,
        retry_after: u64,
    },
    BadGateway(Vec<String>),
    ServiceUnavailable(Vec<String>),
    Internal,
}

impl ApiError {
    pub fn bad_request(errors: DomainErrors) -> Self {
        Self::BadRequest(ErrorResponse::from_domain(&errors).errors)
    }
}

impl From<DomainErrors> for ApiError {
    fn from(errors: DomainErrors) -> Self {
        Self::bad_request(errors)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            Self::BadRequest(errors) => (StatusCode::BAD_REQUEST, ErrorResponse { errors }),
            Self::Unauthorized(errors) => (StatusCode::UNAUTHORIZED, ErrorResponse { errors }),
            Self::Forbidden(errors) => (StatusCode::FORBIDDEN, ErrorResponse { errors }),
            Self::NotFound(errors) => (StatusCode::NOT_FOUND, ErrorResponse { errors }),
            Self::Conflict(errors) => (StatusCode::CONFLICT, ErrorResponse { errors }),
            Self::PayloadTooLarge(errors) => {
                (StatusCode::PAYLOAD_TOO_LARGE, ErrorResponse { errors })
            }
            Self::TooManyRequests {
                errors,
                retry_after,
            } => {
                let mut response = (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(ErrorResponse { errors }),
                )
                    .into_response();
                if let Ok(value) = HeaderValue::from_str(&retry_after.to_string()) {
                    response.headers_mut().insert(header::RETRY_AFTER, value);
                }
                return response;
            }
            Self::BadGateway(errors) => (StatusCode::BAD_GATEWAY, ErrorResponse { errors }),
            Self::ServiceUnavailable(errors) => {
                (StatusCode::SERVICE_UNAVAILABLE, ErrorResponse { errors })
            }
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorResponse::single("internal error"),
            ),
        };
        (status, Json(body)).into_response()
    }
}
