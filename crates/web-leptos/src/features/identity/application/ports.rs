//! Portas (traits) que isolam a camada de aplicação do transporte HTTP.
//!
//! A implementação real vive em `infrastructure::http_api` (via `#[server]` +
//! `reqwest`); os testes injetam fakes. Todos os métodos devolvem
//! `DomainResult<T>` e **preservam a lista completa de erros** (RN-008).

use async_trait::async_trait;
use shared_kernel::DomainResult;

use crate::features::identity::domain::{
    AuthSession, ChangePasswordForm, LoginForm, ProfileForm, Role, UserForm, UserPage, UserSummary,
};

/// Autenticação: login/logout.
#[async_trait]
pub trait IAuthApi: Send + Sync {
    async fn login(&self, form: LoginForm) -> DomainResult<AuthSession>;
    async fn logout(&self, token: &str) -> DomainResult<()>;
}

/// Gestão de usuários (rotas admin).
#[async_trait]
pub trait IUserApi: Send + Sync {
    async fn list(&self, token: &str, page: u32, per_page: u32) -> DomainResult<UserPage>;
    async fn create(&self, token: &str, form: UserForm) -> DomainResult<UserSummary>;
    async fn assign_role(
        &self,
        token: &str,
        user_id: &str,
        role: Role,
    ) -> DomainResult<UserSummary>;
}

/// Perfil e troca de senha do próprio usuário.
#[async_trait]
pub trait IProfileApi: Send + Sync {
    async fn load(&self, token: &str) -> DomainResult<UserSummary>;
    async fn update(&self, token: &str, form: ProfileForm) -> DomainResult<UserSummary>;
    async fn change_password(&self, token: &str, form: ChangePasswordForm) -> DomainResult<()>;
}
