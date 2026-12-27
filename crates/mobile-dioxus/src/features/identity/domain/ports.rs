use async_trait::async_trait;
use shared_kernel::DomainResult;

use super::entities::{AuthSession, UserProfile, UserProfileDraft};
use super::value_objects::LoginCredentials;

/// Fornece o token Bearer corrente para chamadas autenticadas.
pub trait TokenProvider: Send + Sync {
    fn token(&self) -> Option<String>;
}

/// Limpa a sessão quando uma chamada autenticada recebe 401.
pub trait SessionInvalidatorPort: Send + Sync {
    fn invalidate(&self);
}

/// Persistência da sessão (in-memory no EP-100; adapter nativo no futuro).
pub trait SessionStoragePort: Send + Sync {
    fn load(&self) -> Option<AuthSession>;
    fn save(&self, session: &AuthSession);
    fn clear(&self);
}

#[async_trait]
pub trait AuthGateway: Send + Sync {
    async fn login(&self, credentials: LoginCredentials) -> DomainResult<AuthSession>;
    async fn logout(&self) -> DomainResult<()>;
}

#[async_trait]
pub trait ProfileGateway: Send + Sync {
    async fn load_profile(&self) -> DomainResult<UserProfile>;
    async fn update_profile(&self, draft: &UserProfileDraft) -> DomainResult<UserProfile>;
}
