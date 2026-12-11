use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::identity::domain::ports::{PasswordHasher, UserRepository};
use crate::modules::identity::domain::{Action, RbacPolicy, Role, User, UserId};

use super::dto::{CreateUserInDTO, UserOutDTO};
use super::{email_already_exists, forbidden, parse_name_email_password};

/// Criação de usuário por admin (RN-006), com papel escolhido explicitamente.
pub struct CreateUserUseCase {
    repository: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl CreateUserUseCase {
    pub fn new(repository: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { repository, hasher }
    }

    pub async fn execute(
        &self,
        actor_role: Role,
        input: CreateUserInDTO,
    ) -> DomainResult<UserOutDTO> {
        if !RbacPolicy::can(actor_role, Action::CreateUser) {
            return Err(forbidden());
        }

        let role = Role::parse(&input.role)?;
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
            role,
        )?;
        self.repository.save(&user).await?;
        Ok(UserOutDTO::from_user(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        hasher, repository, sample_user, FailingPasswordHasher, FakeUserRepository,
    };

    fn input(role: &str) -> CreateUserInDTO {
        CreateUserInDTO {
            name: "New User".into(),
            email: "new@example.com".into(),
            password: "password123".into(),
            role: role.into(),
        }
    }

    #[tokio::test]
    async fn admin_creates_user_with_requested_role() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = CreateUserUseCase::new(repository(repo.clone()), hasher());

        let output = use_case.execute(Role::Admin, input("Admin")).await.unwrap();
        assert_eq!(output.role, "Admin");
        assert_eq!(repo.count(), 1);
    }

    #[tokio::test]
    async fn member_is_forbidden() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = CreateUserUseCase::new(repository(repo.clone()), hasher());

        let errors = use_case
            .execute(Role::Member, input("Member"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn rejects_invalid_role() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = CreateUserUseCase::new(repository(repo), hasher());
        let errors = use_case
            .execute(Role::Admin, input("Owner"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid role");
    }

    #[tokio::test]
    async fn rejects_duplicate_email_and_weak_password() {
        let repo = Arc::new(FakeUserRepository::with_user(sample_user(
            Role::Member,
            "new@example.com",
        )));
        let use_case = CreateUserUseCase::new(repository(repo.clone()), hasher());
        assert_eq!(
            use_case
                .execute(Role::Admin, input("Member"))
                .await
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "email already exists"
        );

        let repo = Arc::new(FakeUserRepository::new());
        let use_case = CreateUserUseCase::new(repository(repo), hasher());
        let mut weak = input("Member");
        weak.password = "short".into();
        assert!(use_case
            .execute(Role::Admin, weak)
            .await
            .unwrap_err()
            .as_slice()[0]
            .message()
            .contains("at least 8"));
    }

    #[tokio::test]
    async fn propagates_hasher_errors() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = CreateUserUseCase::new(repository(repo), Arc::new(FailingPasswordHasher));
        assert!(use_case
            .execute(Role::Admin, input("Member"))
            .await
            .is_err());
    }
}
