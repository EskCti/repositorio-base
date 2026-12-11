use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::ports::{PasswordHasher, TokenIssuer, UserRepository};
use crate::modules::identity::domain::{Email, RawPassword};

use super::dto::{AuthTokenOutDTO, LoginInDTO, UserOutDTO};

/// Autenticação e emissão de JWT (RF-010). Falhas são sempre genéricas (401).
pub struct LoginUseCase {
    repository: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    token_issuer: Arc<dyn TokenIssuer>,
}

impl LoginUseCase {
    pub fn new(
        repository: Arc<dyn UserRepository>,
        hasher: Arc<dyn PasswordHasher>,
        token_issuer: Arc<dyn TokenIssuer>,
    ) -> Self {
        Self {
            repository,
            hasher,
            token_issuer,
        }
    }

    pub async fn execute(&self, input: LoginInDTO) -> DomainResult<AuthTokenOutDTO> {
        let email = Email::try_new(&input.email).map_err(|_| invalid_credentials())?;
        let password = RawPassword::try_new(&input.password).map_err(|_| invalid_credentials())?;

        let user = self
            .repository
            .find_by_email(&email)
            .await?
            .ok_or_else(invalid_credentials)?;

        if !user.status().is_active() {
            return Err(invalid_credentials());
        }

        if !self.hasher.verify(&password, user.password_hash())? {
            return Err(invalid_credentials());
        }

        let issued = self.token_issuer.issue(&user)?;
        Ok(AuthTokenOutDTO {
            token: issued.token,
            token_type: "Bearer".into(),
            expires_in: issued.expires_in,
            user: UserOutDTO::from_user(&user),
        })
    }
}

fn invalid_credentials() -> DomainErrors {
    DomainErrors::single("invalid credentials")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        hasher, repository, sample_user, token_issuer, FailingTokenIssuer, FakeTokenIssuer,
        FakeUserRepository,
    };
    use crate::modules::identity::domain::Role;

    fn login(email: &str, password: &str) -> LoginInDTO {
        LoginInDTO {
            email: email.into(),
            password: password.into(),
        }
    }

    async fn run_case(
        repo: Arc<FakeUserRepository>,
        issuer: Arc<dyn TokenIssuer>,
    ) -> DomainResult<AuthTokenOutDTO> {
        LoginUseCase::new(repository(repo), hasher(), issuer)
            .execute(login("ana@example.com", "password123"))
            .await
    }

    #[tokio::test]
    async fn logs_in_with_valid_credentials() {
        let repo = Arc::new(FakeUserRepository::with_user(sample_user(
            Role::Admin,
            "ana@example.com",
        )));
        let token = run_case(repo, token_issuer()).await.unwrap();
        assert!(token.token.starts_with("token:"));
        assert_eq!(token.token_type, "Bearer");
        assert_eq!(token.expires_in, 3600);
        assert_eq!(token.user.email, "ana@example.com");
        assert_eq!(token.user.role, "Admin");
    }

    #[tokio::test]
    async fn rejects_wrong_password() {
        let repo = Arc::new(FakeUserRepository::with_user(sample_user(
            Role::Member,
            "ana@example.com",
        )));
        let use_case = LoginUseCase::new(repository(repo), hasher(), token_issuer());
        let errors = use_case
            .execute(login("ana@example.com", "wrongpassword"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid credentials");
    }

    #[tokio::test]
    async fn rejects_unknown_email() {
        let repo = Arc::new(FakeUserRepository::new());
        let errors = run_case(repo, token_issuer()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid credentials");
    }

    #[tokio::test]
    async fn rejects_inactive_user() {
        let mut user = sample_user(Role::Member, "ana@example.com");
        user.deactivate();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let errors = run_case(repo, token_issuer()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid credentials");
    }

    #[tokio::test]
    async fn rejects_invalid_email_format_and_short_password() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = LoginUseCase::new(repository(repo.clone()), hasher(), token_issuer());
        assert!(use_case
            .execute(login("not-an-email", "password123"))
            .await
            .is_err());
        assert!(use_case
            .execute(login("ana@example.com", "short"))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn propagates_token_issuer_errors() {
        let repo = Arc::new(FakeUserRepository::with_user(sample_user(
            Role::Member,
            "ana@example.com",
        )));
        let errors = run_case(repo, Arc::new(FailingTokenIssuer))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "token failure");
    }

    #[tokio::test]
    async fn fake_token_issuer_is_usable_directly() {
        let issuer = FakeTokenIssuer;
        let user = sample_user(Role::Member, "ana@example.com");
        assert!(issuer.issue(&user).unwrap().token.starts_with("token:"));
    }
}
