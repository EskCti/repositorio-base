use std::sync::Arc;

use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::Json;
use shared_kernel::DomainErrors;

use crate::config::GatewaySettings;
use crate::modules::gateway::application::dto::{CustomersPageOutDTO, OrdersPageOutDTO};
use crate::modules::gateway::application::use_cases::{
    is_rate_limit_exceeded, is_rate_limiter_unavailable, is_upstream_unavailable, message_list,
    GetProtheusCustomersUseCase, GetProtheusOrdersUseCase,
};
use crate::modules::gateway::application::{current_unix_seconds, retry_after_seconds};
use crate::modules::gateway::domain::ports::{GatewayStore, ProtheusGatewayPort};
use crate::modules::gateway::infrastructure::HttpProtheusAdapter;
use crate::modules::identity::interfaces::http::auth_extractor::AuthUser;
use crate::modules::identity::interfaces::http::error::{ApiError, ErrorResponse};
use crate::AppState;

fn dependencies(
    state: &AppState,
) -> (
    Arc<dyn ProtheusGatewayPort>,
    Arc<dyn GatewayStore>,
    GatewaySettings,
) {
    let protheus: Arc<dyn ProtheusGatewayPort> = Arc::new(HttpProtheusAdapter::new(
        state.gateway.settings.mock_protheus_url.clone(),
    ));
    (
        protheus,
        state.gateway.store.clone(),
        state.gateway.settings.clone(),
    )
}

fn map_gateway_error(errors: DomainErrors, settings: &GatewaySettings) -> ApiError {
    let messages = message_list(&errors);
    if is_rate_limit_exceeded(&errors) {
        ApiError::TooManyRequests {
            errors: messages,
            retry_after: retry_after_seconds(
                settings.rate_limit_window_seconds,
                current_unix_seconds(),
            ),
        }
    } else if is_upstream_unavailable(&errors) {
        ApiError::BadGateway(messages)
    } else if is_rate_limiter_unavailable(&errors) {
        ApiError::ServiceUnavailable(messages)
    } else {
        ApiError::from(errors)
    }
}

fn cache_headers(cache_hit: bool) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        HeaderName::from_static("x-cache"),
        HeaderValue::from_static(if cache_hit { "HIT" } else { "MISS" }),
    );
    headers
}

fn query_string(query: RawQuery) -> String {
    query.0.unwrap_or_default()
}

/// Consulta pedidos do Protheus mock (Bearer JWT + rate limit + cache + ACL).
#[utoipa::path(
    tag = "gateway",
    get,
    path = "/api/gateway/protheus/pedidos",
    responses(
        (status = 200, description = "Pedidos traduzidos pela ACL", body = OrdersPageOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 429, description = "Limite de requisições excedido", body = ErrorResponse),
        (status = 502, description = "Falha no upstream Protheus", body = ErrorResponse),
        (status = 503, description = "Rate limiter indisponível", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_protheus_orders(
    State(state): State<AppState>,
    auth: AuthUser,
    query: RawQuery,
) -> Result<(HeaderMap, Json<OrdersPageOutDTO>), ApiError> {
    let (protheus, store, settings) = dependencies(&state);
    let outcome = GetProtheusOrdersUseCase::new(protheus, store, settings.clone())
        .execute(auth.claims.sub, &query_string(query))
        .await
        .map_err(|errors| map_gateway_error(errors, &settings))?;
    Ok((cache_headers(outcome.cache_hit), Json(outcome.data)))
}

/// Consulta clientes do Protheus mock (Bearer JWT + rate limit + cache + ACL).
#[utoipa::path(
    tag = "gateway",
    get,
    path = "/api/gateway/protheus/clientes",
    responses(
        (status = 200, description = "Clientes traduzidos pela ACL", body = CustomersPageOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 429, description = "Limite de requisições excedido", body = ErrorResponse),
        (status = 502, description = "Falha no upstream Protheus", body = ErrorResponse),
        (status = 503, description = "Rate limiter indisponível", body = ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_protheus_customers(
    State(state): State<AppState>,
    auth: AuthUser,
    query: RawQuery,
) -> Result<(HeaderMap, Json<CustomersPageOutDTO>), ApiError> {
    let (protheus, store, settings) = dependencies(&state);
    let outcome = GetProtheusCustomersUseCase::new(protheus, store, settings.clone())
        .execute(auth.claims.sub, &query_string(query))
        .await
        .map_err(|errors| map_gateway_error(errors, &settings))?;
    Ok((cache_headers(outcome.cache_hit), Json(outcome.data)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_gateway_errors_to_http_variants() {
        let settings = GatewaySettings {
            rate_limit_window_seconds: 60,
            ..GatewaySettings::default()
        };

        let rate = map_gateway_error(
            crate::modules::gateway::application::use_cases::rate_limit_exceeded(),
            &settings,
        );
        assert!(matches!(rate, ApiError::TooManyRequests { retry_after, .. } if retry_after >= 1));

        let upstream = map_gateway_error(
            crate::modules::gateway::application::use_cases::upstream_unavailable(),
            &settings,
        );
        assert!(matches!(upstream, ApiError::BadGateway(_)));

        let unavailable = map_gateway_error(
            crate::modules::gateway::application::use_cases::rate_limiter_unavailable(),
            &settings,
        );
        assert!(matches!(unavailable, ApiError::ServiceUnavailable(_)));

        let other = map_gateway_error(DomainErrors::single("other"), &settings);
        assert!(matches!(other, ApiError::BadRequest(_)));
    }

    #[test]
    fn cache_headers_and_query_extraction() {
        assert_eq!(cache_headers(true).get("x-cache").unwrap(), "HIT");
        assert_eq!(cache_headers(false).get("x-cache").unwrap(), "MISS");
        assert_eq!(query_string(RawQuery(None)), "");
        assert_eq!(query_string(RawQuery(Some("a=1".into()))), "a=1");
    }
}
