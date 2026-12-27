use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::application::dto::{AuthTokenOutDTO, LoginInDTO};
use super::super::domain::ports::AuthGateway;
use super::super::domain::{AuthSession, LoginCredentials};
use crate::services::api_client::ApiClient;

/// Adapter HTTP de autenticação (login público, logout autenticado).
pub struct HttpAuthGateway {
    client: ApiClient,
}

impl HttpAuthGateway {
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl AuthGateway for HttpAuthGateway {
    async fn login(&self, credentials: LoginCredentials) -> DomainResult<AuthSession> {
        let body = LoginInDTO {
            email: credentials.email().to_string(),
            password: credentials.password().to_string(),
        };
        let response: AuthTokenOutDTO = self
            .client
            .post_public("/api/auth/login", &body)
            .await
            .map_err(DomainErrors::from)?;
        Ok(AuthSession::from(&response))
    }

    async fn logout(&self) -> DomainResult<()> {
        self.client
            .post_authenticated_no_content("/api/auth/logout")
            .await
            .map_err(DomainErrors::from)
    }
}
