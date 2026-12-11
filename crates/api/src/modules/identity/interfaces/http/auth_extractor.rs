use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use crate::modules::identity::domain::ports::{Claims, TokenIssuer};
use crate::modules::identity::infrastructure::JwtTokenIssuer;
use crate::AppState;

use super::error::ApiError;

/// Usuário autenticado extraído do Bearer JWT (RNF-004).
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub claims: Claims,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| ApiError::Unauthorized(vec!["missing authorization header".into()]))?;

        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::Unauthorized(vec!["invalid authorization header".into()]))?;

        let issuer = JwtTokenIssuer::new(state.auth.jwt_secret.clone(), state.auth.jwt_ttl_minutes);
        let claims = issuer
            .validate(token)
            .map_err(|_| ApiError::Unauthorized(vec!["invalid or expired token".into()]))?;

        Ok(AuthUser { claims })
    }
}
