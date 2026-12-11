use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::identity::domain::ports::{PasswordHasher, UserRepository};
use crate::modules::identity::domain::{Role, User, UserId};

use super::dto::{RegisterInDTO, UserOutDTO};
use super::{email_already_exists, parse_name_email_password};

/// Registro público de usuário — sempre cria `Member` com hash (RN-007/RN-009).
pub struct RegisterUserUseCase {
    repository: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl RegisterUserUseCase {
    pub fn new(repository: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { repository, hasher }
    }

    pub async fn execute(&self, input: RegisterInDTO) -> DomainResult<UserOutDTO> {
        let (name, email, password) =
            parse_name_email_password(&input.name, &input.email, &input.password)?;

        if self.repository.exists_by_email(&email).await? {
            return Err(email_already_exists());
        }

        let user = User::register(
            UserId::new_v4(),
            name,
            email,
            &password,
            self.hasher.as_ref(),
            Role::Member,
        )?;
        self.repository.save(&user).await?;
        Ok(UserOutDTO::from_user(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        hasher, repository, FailingPasswordHasher, FakeUserRepository,
    };

    fn input(email: &str, password: &str) -> RegisterInDTO {
        RegisterInDTO {
            name: "Ana Silva".into(),
            email: email.into(),
            password: password.into(),
        }
    }

    #[tokio::test]
    async fn registers_user_with_hashed_password() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = RegisterUserUseCase::new(repository(repo.clone()), hasher());

        let output = use_case
            .execute(input("ana@example.com", "password123"))
            .await
            .unwrap();

        assert_eq!(output.email, "ana@example.com");
        assert_eq!(output.role, "Member");
        assert_eq!(repo.count(), 1);
        let stored = repo.find_by_email_str("ana@example.com").unwrap();
        assert_eq!(stored.password_hash().as_str(), "hashed:password123");
        assert_ne!(stored.password_hash().as_str(), "password123");
    }

    #[tokio::test]
    async fn rejects_duplicate_email() {
        let repo = Arc::new(FakeUserRepository::with_user(
            super::super::test_support::sample_user(Role::Member, "ana@example.com"),
        ));
        let use_case = RegisterUserUseCase::new(repository(repo), hasher());

        let errors = use_case
            .execute(input("ana@example.com", "password123"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "email already exists");
    }

    #[tokio::test]
    async fn rejects_weak_password() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = RegisterUserUseCase::new(repository(repo.clone()), hasher());

        let errors = use_case
            .execute(input("ana@example.com", "short"))
            .await
            .unwrap_err();
        assert!(errors.as_slice()[0].message().contains("at least 8"));
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn accumulates_all_validation_errors() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = RegisterUserUseCase::new(repository(repo), hasher());

        let errors = use_case
            .execute(RegisterInDTO {
                name: " ".into(),
                email: "not-an-email".into(),
                password: "x".into(),
            })
            .await
            .unwrap_err();
        // name: blank + min length (2) · email: invalid format (1) · password: too short (1)
        assert_eq!(errors.as_slice().len(), 4);
    }

    #[tokio::test]
    async fn propagates_hasher_errors() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = RegisterUserUseCase::new(repository(repo), Arc::new(FailingPasswordHasher));

        let errors = use_case
            .execute(input("ana@example.com", "password123"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "hash failure");
    }
}
