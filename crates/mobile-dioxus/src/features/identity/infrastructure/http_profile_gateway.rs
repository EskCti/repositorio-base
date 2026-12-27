use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::application::dto::{UpdateProfileInDTO, UserOutDTO};
use super::super::domain::ports::ProfileGateway;
use super::super::domain::{UserProfile, UserProfileDraft};
use crate::services::api_client::ApiClient;

/// Adapter HTTP do perfil do usuário (`/api/me` autenticado).
pub struct HttpProfileGateway {
    client: ApiClient,
}

impl HttpProfileGateway {
    pub fn new(client: ApiClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl ProfileGateway for HttpProfileGateway {
    async fn load_profile(&self) -> DomainResult<UserProfile> {
        let response: UserOutDTO = self
            .client
            .get_authenticated("/api/me")
            .await
            .map_err(DomainErrors::from)?;
        Ok(UserProfile::from(&response))
    }

    async fn update_profile(&self, draft: &UserProfileDraft) -> DomainResult<UserProfile> {
        let body = UpdateProfileInDTO::from(draft);
        let response: UserOutDTO = self
            .client
            .put_authenticated("/api/me", &body)
            .await
            .map_err(DomainErrors::from)?;
        Ok(UserProfile::from(&response))
    }
}
