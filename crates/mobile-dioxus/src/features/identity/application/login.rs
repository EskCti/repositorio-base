use std::sync::Arc;

use shared_kernel::DomainResult;

use super::super::domain::{AuthGateway, AuthSession, LoginCredentials};
use super::session::SessionManager;

/// Autentica o usuário e guarda a sessão somente em sucesso.
pub struct LoginUseCase {
    gateway: Arc<dyn AuthGateway>,
    session: Arc<SessionManager>,
}

impl LoginUseCase {
    pub fn new(gateway: Arc<dyn AuthGateway>, session: Arc<SessionManager>) -> Self {
        Self { gateway, session }
    }

    pub async fn execute(&self, email: &str, password: &str) -> DomainResult<AuthSession> {
        let credentials = LoginCredentials::try_new(email, password)?;
        let session = self.gateway.login(credentials).await?;
        self.session.set_session(session.clone());
        Ok(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::identity::application::session::InMemorySessionStorage;
    use crate::features::identity::application::test_support::{
        errors, sample_session, FakeAuthGateway,
    };

    #[tokio::test]
    async fn validates_locally_without_calling_gateway() {
        let gateway = Arc::new(FakeAuthGateway::new());
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        let use_case = LoginUseCase::new(gateway.clone(), manager.clone());

        let err = use_case.execute(" ", "").await.unwrap_err();
        assert_eq!(err.as_slice().len(), 2);
        assert_eq!(gateway.login_calls(), 0);
        assert!(!manager.snapshot().is_authenticated());
    }

    #[tokio::test]
    async fn stores_session_on_success() {
        let gateway = Arc::new(FakeAuthGateway::new());
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        let use_case = LoginUseCase::new(gateway.clone(), manager.clone());

        let session = use_case.execute("ana@example.com", "secret").await.unwrap();
        assert_eq!(session, sample_session());
        assert_eq!(gateway.login_calls(), 1);
        assert_eq!(manager.snapshot().user(), Some(sample_session().user()));
    }

    #[tokio::test]
    async fn unauthorized_error_preserves_errors_and_existing_session() {
        let gateway = Arc::new(FakeAuthGateway::with_login_result(Err(errors(&[
            "invalid credentials",
        ]))));
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        manager.set_session(sample_session());
        let use_case = LoginUseCase::new(gateway, manager.clone());

        let err = use_case
            .execute("ana@example.com", "wrong")
            .await
            .unwrap_err();
        assert_eq!(err.as_slice()[0].message(), "invalid credentials");
        assert!(manager.snapshot().is_authenticated());
    }
}
