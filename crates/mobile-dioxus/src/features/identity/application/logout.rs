use std::sync::Arc;

use shared_kernel::DomainResult;

use super::super::domain::AuthGateway;
use super::session::SessionManager;

/// Encerra a sessão local mesmo se o endpoint de logout falhar (best-effort).
pub struct LogoutUseCase {
    gateway: Arc<dyn AuthGateway>,
    session: Arc<SessionManager>,
}

impl LogoutUseCase {
    pub fn new(gateway: Arc<dyn AuthGateway>, session: Arc<SessionManager>) -> Self {
        Self { gateway, session }
    }

    pub async fn execute(&self) -> DomainResult<()> {
        let _ = self.gateway.logout().await;
        self.session.clear();
        Ok(())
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
    async fn logout_clears_session_on_success() {
        let gateway = Arc::new(FakeAuthGateway::new());
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        manager.set_session(sample_session());
        let use_case = LogoutUseCase::new(gateway.clone(), manager.clone());

        use_case.execute().await.unwrap();
        assert_eq!(gateway.logout_calls(), 1);
        assert!(!manager.snapshot().is_authenticated());
    }

    #[tokio::test]
    async fn logout_clears_session_even_when_api_fails() {
        let gateway = Arc::new(FakeAuthGateway::with_logout_result(Err(errors(&[
            "network down",
        ]))));
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        manager.set_session(sample_session());
        let use_case = LogoutUseCase::new(gateway, manager.clone());

        assert!(use_case.execute().await.is_ok());
        assert!(!manager.snapshot().is_authenticated());
    }
}
