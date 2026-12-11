use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::identity::domain::ports::UserRepository;
use crate::modules::identity::domain::{Action, Email, RbacPolicy, Role, UserName};

use super::dto::{UpdateProfileInDTO, UserOutDTO};
use super::{email_already_exists, forbidden, user_not_found};

/// Atualização do próprio perfil (nome/e-mail), com e-mail único.
pub struct UpdateProfileUseCase {
    repository: Arc<dyn UserRepository>,
}

impl UpdateProfileUseCase {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        user_id: Uuid,
        actor_role: Role,
        input: UpdateProfileInDTO,
    ) -> DomainResult<UserOutDTO> {
        if !RbacPolicy::can(actor_role, Action::ManageOwnProfile) {
            return Err(forbidden());
        }

        let mut errors = DomainErrors::new();
        let name = match UserName::try_new(&input.name) {
            Ok(value) => Some(value),
            Err(found) => {
                errors.extend(found);
                None
            }
        };
        let email = match Email::try_new(&input.email) {
            Ok(value) => Some(value),
            Err(found) => {
                errors.extend(found);
                None
            }
        };
        let (name, email) = match (name, email) {
            (Some(name), Some(email)) => (name, email),
            _ => return Err(errors),
        };

        let mut user = self
            .repository
            .find_by_id(user_id)
            .await?
            .ok_or_else(user_not_found)?;

        if user.email() != &email && self.repository.exists_by_email(&email).await? {
            return Err(email_already_exists());
        }

        user.update_profile(name, email);
        self.repository.save(&user).await?;
        Ok(UserOutDTO::from_user(&user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        repository, sample_user, FakeUserRepository,
    };

    fn input(name: &str, email: &str) -> UpdateProfileInDTO {
        UpdateProfileInDTO {
            name: name.into(),
            email: email.into(),
        }
    }

    #[tokio::test]
    async fn updates_name_and_email() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = UpdateProfileUseCase::new(repository(repo.clone()));

        let output = use_case
            .execute(
                id,
                Role::Member,
                input("Ana Souza", "ana.souza@example.com"),
            )
            .await
            .unwrap();
        assert_eq!(output.name, "Ana Souza");
        assert_eq!(output.email, "ana.souza@example.com");
        assert!(repo.find_by_email_str("ana.souza@example.com").is_some());
    }

    #[tokio::test]
    async fn keeps_same_email_without_conflict_check() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = UpdateProfileUseCase::new(repository(repo));

        let output = use_case
            .execute(id, Role::Member, input("Ana Silva", "ana@example.com"))
            .await
            .unwrap();
        assert_eq!(output.name, "Ana Silva");
    }

    #[tokio::test]
    async fn rejects_email_already_used_by_another_user() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        repo.insert(sample_user(Role::Member, "taken@example.com"));
        let use_case = UpdateProfileUseCase::new(repository(repo));

        let errors = use_case
            .execute(id, Role::Member, input("Ana", "taken@example.com"))
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "email already exists");
    }

    #[tokio::test]
    async fn accumulates_validation_errors() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = UpdateProfileUseCase::new(repository(repo));

        let errors = use_case
            .execute(id, Role::Member, input(" ", "invalid"))
            .await
            .unwrap_err();
        assert!(errors.as_slice().len() >= 2);
    }

    #[tokio::test]
    async fn returns_not_found() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = UpdateProfileUseCase::new(repository(repo));

        let errors = use_case
            .execute(
                Uuid::new_v4(),
                Role::Admin,
                input("Ana Silva", "ana@example.com"),
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "user not found");
    }
}
