use std::sync::Arc;

use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::identity::domain::ports::{PasswordHasher, UserRepository};
use crate::modules::identity::domain::{Action, RbacPolicy, Role};

use super::dto::{ChangePasswordInDTO, UserOutDTO};
use super::{forbidden, parse_passwords, user_not_found};

/// Troca da própria senha validando a senha atual (RN-007).
pub struct ChangePasswordUseCase {
    repository: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl ChangePasswordUseCase {
    pub fn new(repository: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { repository, hasher }
    }

    pub async fn execute(
        &self,
        user_id: Uuid,
        actor_role: Role,
        input: ChangePasswordInDTO,
    ) -> DomainResult<UserOutDTO> {
        if !RbacPolicy::can(actor_role, Action::ChangeOwnPassword) {
            return Err(forbidden());
        }

        let (current, new_password) =
            parse_passwords(&input.current_password, &input.new_password)?;

        let mut user = self
            .repository
            .find_by_id(user_id)
            .await?
            .ok_or_else(user_not_found)?;

        user.change_password(&current, &new_password, self.hasher.as_ref())?;
        self.repository.save(&user).await?;
        Ok(UserOutDTO::from_user(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        hasher, repository, sample_user, FakeUserRepository,
    };

    fn input(current: &str, new_password: &str) -> ChangePasswordInDTO {
        ChangePasswordInDTO {
            current_password: current.into(),
            new_password: new_password.into(),
        }
    }

    #[tokio::test]
    async fn member_changes_own_password() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = ChangePasswordUseCase::new(repository(repo.clone()), hasher());

        let output = use_case
            .execute(id, Role::Member, input("password123", "newpassword123"))
            .await
            .unwrap();
        assert_eq!(output.email, "ana@example.com");

        let stored = repo.find_by_email_str("ana@example.com").unwrap();
        assert_eq!(stored.password_hash().as_str(), "hashed:newpassword123");
    }

    #[tokio::test]
    async fn rejects_wrong_current_password() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = ChangePasswordUseCase::new(repository(repo), hasher());

        let errors = use_case
            .execute(id, Role::Member, input("wrongpass", "newpassword123"))
            .await
            .unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "current password is incorrect"
        );
    }

    #[tokio::test]
    async fn rejects_weak_new_password() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = ChangePasswordUseCase::new(repository(repo), hasher());

        let errors = use_case
            .execute(id, Role::Member, input("password123", "short"))
            .await
            .unwrap_err();
        assert!(errors.as_slice()[0].message().contains("at least 8"));
    }

    #[tokio::test]
    async fn returns_not_found() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = ChangePasswordUseCase::new(repository(repo), hasher());

        let errors = use_case
            .execute(
                Uuid::new_v4(),
                Role::Admin,
                input("password123", "newpassword123"),
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "user not found");
    }
}
