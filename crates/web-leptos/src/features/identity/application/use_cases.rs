//! Casos de uso de apresentação (application service do cliente).
//!
//! São structs Rust puras (sem `leptos`), com uma porta injetada via
//! `Arc<dyn Trait>` e `execute()` async retornando `DomainResult<T>`. Não
//! duplicam regra de negócio do backend (RN-001..RN-009) — apenas orquestram o
//! transporte e propagam a lista completa de erros.

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::identity::application::ports::{IAuthApi, IProfileApi, IUserApi};
use crate::features::identity::domain::{
    AuthSession, ChangePasswordForm, LoginForm, ProfileForm, Role, UserForm, UserPage, UserSummary,
};

/// `POST /api/auth/login` → cria a sessão (token + identidade).
pub struct LoginUseCase {
    api: Arc<dyn IAuthApi>,
}

impl LoginUseCase {
    pub fn new(api: Arc<dyn IAuthApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, form: LoginForm) -> DomainResult<AuthSession> {
        self.api.login(form).await
    }
}

/// `POST /api/auth/logout` → encerra a sessão lógica.
pub struct LogoutUseCase {
    api: Arc<dyn IAuthApi>,
}

impl LogoutUseCase {
    pub fn new(api: Arc<dyn IAuthApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str) -> DomainResult<()> {
        self.api.logout(token).await
    }
}

/// `GET /api/users` (admin).
pub struct ListUsersUseCase {
    api: Arc<dyn IUserApi>,
}

impl ListUsersUseCase {
    pub fn new(api: Arc<dyn IUserApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, page: u32, per_page: u32) -> DomainResult<UserPage> {
        self.api.list(token, page, per_page).await
    }
}

/// `POST /api/users` (admin).
pub struct CreateUserUseCase {
    api: Arc<dyn IUserApi>,
}

impl CreateUserUseCase {
    pub fn new(api: Arc<dyn IUserApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: UserForm) -> DomainResult<UserSummary> {
        self.api.create(token, form).await
    }
}

/// `PUT /api/users/{id}/role` (admin).
pub struct AssignRoleUseCase {
    api: Arc<dyn IUserApi>,
}

impl AssignRoleUseCase {
    pub fn new(api: Arc<dyn IUserApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        user_id: &str,
        role: Role,
    ) -> DomainResult<UserSummary> {
        self.api.assign_role(token, user_id, role).await
    }
}

/// `GET /api/me`.
pub struct LoadProfileUseCase {
    api: Arc<dyn IProfileApi>,
}

impl LoadProfileUseCase {
    pub fn new(api: Arc<dyn IProfileApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str) -> DomainResult<UserSummary> {
        self.api.load(token).await
    }
}

/// `PUT /api/me`.
pub struct UpdateProfileUseCase {
    api: Arc<dyn IProfileApi>,
}

impl UpdateProfileUseCase {
    pub fn new(api: Arc<dyn IProfileApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: ProfileForm) -> DomainResult<UserSummary> {
        self.api.update(token, form).await
    }
}

/// `PUT /api/me/password`.
pub struct ChangePasswordUseCase {
    api: Arc<dyn IProfileApi>,
}

impl ChangePasswordUseCase {
    pub fn new(api: Arc<dyn IProfileApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: ChangePasswordForm) -> DomainResult<()> {
        self.api.change_password(token, form).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::identity::domain::{Role, UserStatus};

    fn sample_user() -> UserSummary {
        UserSummary {
            id: "u-1".into(),
            name: "Ana".into(),
            email: "ana@example.com".into(),
            role: Role::Admin,
            status: UserStatus::Active,
        }
    }

    fn sample_session() -> AuthSession {
        AuthSession::new("jwt", "u-1", "Ana", Role::Admin)
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("email inválido"),
            DomainError::validation("senha curta"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|e| e.message().to_string())
            .collect()
    }

    /// Fake de `IAuthApi` que devolve sessão ou erro pré-configurado.
    struct FakeAuthApi {
        login_ok: bool,
        logout_ok: bool,
    }

    #[async_trait]
    impl IAuthApi for FakeAuthApi {
        async fn login(&self, _form: LoginForm) -> DomainResult<AuthSession> {
            if self.login_ok {
                Ok(sample_session())
            } else {
                Err(two_errors())
            }
        }

        async fn logout(&self, _token: &str) -> DomainResult<()> {
            if self.logout_ok {
                Ok(())
            } else {
                Err(DomainErrors::single("falha no logout"))
            }
        }
    }

    /// Fake de `IUserApi` (lista/cria/atribui papel).
    struct FakeUserApi {
        ok: bool,
    }

    #[async_trait]
    impl IUserApi for FakeUserApi {
        async fn list(&self, _token: &str, page: u32, per_page: u32) -> DomainResult<UserPage> {
            if self.ok {
                Ok(UserPage {
                    items: vec![sample_user()],
                    page,
                    per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn create(&self, _token: &str, _form: UserForm) -> DomainResult<UserSummary> {
            if self.ok {
                Ok(sample_user())
            } else {
                Err(two_errors())
            }
        }

        async fn assign_role(
            &self,
            _token: &str,
            _user_id: &str,
            _role: Role,
        ) -> DomainResult<UserSummary> {
            if self.ok {
                Ok(sample_user())
            } else {
                Err(two_errors())
            }
        }
    }

    /// Fake de `IProfileApi` (perfil/senha).
    struct FakeProfileApi {
        ok: bool,
    }

    #[async_trait]
    impl IProfileApi for FakeProfileApi {
        async fn load(&self, _token: &str) -> DomainResult<UserSummary> {
            if self.ok {
                Ok(sample_user())
            } else {
                Err(two_errors())
            }
        }

        async fn update(&self, _token: &str, _form: ProfileForm) -> DomainResult<UserSummary> {
            if self.ok {
                Ok(sample_user())
            } else {
                Err(two_errors())
            }
        }

        async fn change_password(
            &self,
            _token: &str,
            _form: ChangePasswordForm,
        ) -> DomainResult<()> {
            if self.ok {
                Ok(())
            } else {
                Err(two_errors())
            }
        }
    }

    #[tokio::test]
    async fn login_success_and_error_preserve_list() {
        let ok = LoginUseCase::new(Arc::new(FakeAuthApi {
            login_ok: true,
            logout_ok: true,
        }));
        let session = ok.execute(LoginForm::default()).await.unwrap();
        assert_eq!(session.token, "jwt");
        assert!(session.is_admin());

        let failing = LoginUseCase::new(Arc::new(FakeAuthApi {
            login_ok: false,
            logout_ok: true,
        }));
        let errors = failing.execute(LoginForm::default()).await.unwrap_err();
        assert_eq!(messages(errors), vec!["email inválido", "senha curta"]);
    }

    #[tokio::test]
    async fn logout_success_and_error() {
        let ok = LogoutUseCase::new(Arc::new(FakeAuthApi {
            login_ok: true,
            logout_ok: true,
        }));
        assert!(ok.execute("jwt").await.is_ok());

        let failing = LogoutUseCase::new(Arc::new(FakeAuthApi {
            login_ok: true,
            logout_ok: false,
        }));
        assert_eq!(
            messages(failing.execute("jwt").await.unwrap_err()),
            vec!["falha no logout"]
        );
    }

    #[tokio::test]
    async fn list_users_success_and_error_preserve_list() {
        let ok = ListUsersUseCase::new(Arc::new(FakeUserApi { ok: true }));
        let page = ok.execute("jwt", 2, 50).await.unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 50);
        assert_eq!(page.items.len(), 1);

        let failing = ListUsersUseCase::new(Arc::new(FakeUserApi { ok: false }));
        assert_eq!(
            messages(failing.execute("jwt", 1, 20).await.unwrap_err()),
            vec!["email inválido", "senha curta"]
        );
    }

    #[tokio::test]
    async fn create_user_success_and_error_preserve_list() {
        let ok = CreateUserUseCase::new(Arc::new(FakeUserApi { ok: true }));
        assert!(ok.execute("jwt", UserForm::default()).await.is_ok());

        let failing = CreateUserUseCase::new(Arc::new(FakeUserApi { ok: false }));
        assert_eq!(
            messages(
                failing
                    .execute("jwt", UserForm::default())
                    .await
                    .unwrap_err()
            ),
            vec!["email inválido", "senha curta"]
        );
    }

    #[tokio::test]
    async fn assign_role_success_and_error_preserve_list() {
        let ok = AssignRoleUseCase::new(Arc::new(FakeUserApi { ok: true }));
        assert_eq!(
            ok.execute("jwt", "u-1", Role::Admin).await.unwrap().id,
            "u-1"
        );

        let failing = AssignRoleUseCase::new(Arc::new(FakeUserApi { ok: false }));
        assert_eq!(
            messages(
                failing
                    .execute("jwt", "u-1", Role::Admin)
                    .await
                    .unwrap_err()
            ),
            vec!["email inválido", "senha curta"]
        );
    }

    #[tokio::test]
    async fn load_and_update_profile_success_and_error() {
        let ok = LoadProfileUseCase::new(Arc::new(FakeProfileApi { ok: true }));
        assert_eq!(ok.execute("jwt").await.unwrap().name, "Ana");

        let update_ok = UpdateProfileUseCase::new(Arc::new(FakeProfileApi { ok: true }));
        assert_eq!(
            update_ok
                .execute("jwt", ProfileForm::default())
                .await
                .unwrap()
                .email,
            "ana@example.com"
        );

        let failing = LoadProfileUseCase::new(Arc::new(FakeProfileApi { ok: false }));
        assert_eq!(
            messages(failing.execute("jwt").await.unwrap_err()),
            vec!["email inválido", "senha curta"]
        );
    }

    #[tokio::test]
    async fn change_password_success_and_error_preserve_list() {
        let ok = ChangePasswordUseCase::new(Arc::new(FakeProfileApi { ok: true }));
        assert!(ok
            .execute("jwt", ChangePasswordForm::default())
            .await
            .is_ok());

        let failing = ChangePasswordUseCase::new(Arc::new(FakeProfileApi { ok: false }));
        assert_eq!(
            messages(
                failing
                    .execute("jwt", ChangePasswordForm::default())
                    .await
                    .unwrap_err()
            ),
            vec!["email inválido", "senha curta"]
        );
    }
}
