use std::sync::Arc;

use shared_kernel::DomainResult;

use super::super::domain::{ProfileGateway, UserProfile, UserProfileDraft};
use super::session::SessionManager;

/// Carrega o perfil do usuário autenticado.
pub struct LoadProfileUseCase {
    gateway: Arc<dyn ProfileGateway>,
}

impl LoadProfileUseCase {
    pub fn new(gateway: Arc<dyn ProfileGateway>) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self) -> DomainResult<UserProfile> {
        self.gateway.load_profile().await
    }
}

/// Atualiza o perfil e reflete os dados na sessão.
pub struct UpdateProfileUseCase {
    gateway: Arc<dyn ProfileGateway>,
    session: Arc<SessionManager>,
}

impl UpdateProfileUseCase {
    pub fn new(gateway: Arc<dyn ProfileGateway>, session: Arc<SessionManager>) -> Self {
        Self { gateway, session }
    }

    pub async fn execute(&self, name: &str, email: &str) -> DomainResult<UserProfile> {
        let draft = UserProfileDraft::try_new(name, email)?;
        let profile = self.gateway.update_profile(&draft).await?;
        self.session.update_user(profile.to_current_user());
        Ok(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::identity::application::session::InMemorySessionStorage;
    use crate::features::identity::application::test_support::{
        errors, sample_profile, sample_session, FakeProfileGateway,
    };

    #[tokio::test]
    async fn load_profile_returns_gateway_result_and_propagates_errors() {
        let gateway = Arc::new(FakeProfileGateway::new());
        let use_case = LoadProfileUseCase::new(gateway.clone());
        let profile = use_case.execute().await.unwrap();
        assert_eq!(profile.name(), "Ana");
        assert_eq!(gateway.load_calls(), 1);

        let failing = Arc::new(FakeProfileGateway::with_load_result(Err(errors(&[
            "unauthorized",
        ]))));
        let errors_found = LoadProfileUseCase::new(failing)
            .execute()
            .await
            .unwrap_err();
        assert_eq!(errors_found.as_slice()[0].message(), "unauthorized");
    }

    #[tokio::test]
    async fn update_profile_validates_locally_without_calling_gateway() {
        let gateway = Arc::new(FakeProfileGateway::new());
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        let use_case = UpdateProfileUseCase::new(gateway.clone(), manager);

        let errors_found = use_case.execute("", "bad").await.unwrap_err();
        assert_eq!(errors_found.as_slice().len(), 2);
        assert_eq!(gateway.update_calls(), 0);
    }

    #[tokio::test]
    async fn update_profile_reflects_result_in_session() {
        let gateway = Arc::new(FakeProfileGateway::new());
        let updated = UserProfile::new(
            "u1",
            "Ana Maria",
            "ana.maria@example.com",
            "Admin",
            "Active",
            "2026-01-01T00:00:00Z",
        );
        gateway.set_update_result(Ok(updated.clone()));
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        manager.set_session(sample_session());
        let use_case = UpdateProfileUseCase::new(gateway.clone(), manager.clone());

        let profile = use_case
            .execute("Ana Maria", "ANA.MARIA@example.com")
            .await
            .unwrap();
        assert_eq!(profile, updated);
        assert_eq!(gateway.update_calls(), 1);
        let draft = gateway.last_draft().expect("draft");
        assert_eq!(draft.name().as_str(), "Ana Maria");
        assert_eq!(draft.email().as_str(), "ana.maria@example.com");
        assert_eq!(manager.snapshot().user().unwrap().name(), "Ana Maria");
        assert_eq!(
            manager.snapshot().user().unwrap().email(),
            "ana.maria@example.com"
        );
    }

    #[tokio::test]
    async fn update_profile_keeps_session_on_gateway_error() {
        let gateway = Arc::new(FakeProfileGateway::with_update_result(Err(errors(&[
            "email already exists",
        ]))));
        let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
        manager.set_session(sample_session());
        let use_case = UpdateProfileUseCase::new(gateway, manager.clone());

        let errors_found = use_case
            .execute("Ana", "ana@example.com")
            .await
            .unwrap_err();
        assert_eq!(errors_found.as_slice()[0].message(), "email already exists");
        assert_eq!(manager.snapshot().user().unwrap().name(), "Ana");

        let _ = sample_profile();
    }
}
