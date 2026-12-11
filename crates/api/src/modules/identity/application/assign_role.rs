use std::sync::Arc;

use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::identity::domain::ports::UserRepository;
use crate::modules::identity::domain::{Action, RbacPolicy, Role};

use super::dto::{AssignRoleInDTO, UserOutDTO};
use super::{forbidden, user_not_found};

/// Alteração de papel por admin (RN-006).
pub struct AssignRoleUseCase {
    repository: Arc<dyn UserRepository>,
}

impl AssignRoleUseCase {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        actor_role: Role,
        user_id: Uuid,
        input: AssignRoleInDTO,
    ) -> DomainResult<UserOutDTO> {
        if !RbacPolicy::can(actor_role, Action::AssignRole) {
            return Err(forbidden());
        }

        let new_role = Role::parse(&input.role)?;
        let mut user = self
            .repository
            .find_by_id(user_id)
            .await?
            .ok_or_else(user_not_found)?;

        user.assign_role(new_role);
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

    #[tokio::test]
    async fn admin_changes_role() {
        let user = sample_user(Role::Member, "target@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = AssignRoleUseCase::new(repository(repo));

        let output = use_case
            .execute(
                Role::Admin,
                id,
                AssignRoleInDTO {
                    role: "Admin".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(output.role, "Admin");
    }

    #[tokio::test]
    async fn member_is_forbidden() {
        let user = sample_user(Role::Member, "target@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let use_case = AssignRoleUseCase::new(repository(repo));

        let errors = use_case
            .execute(
                Role::Member,
                id,
                AssignRoleInDTO {
                    role: "Admin".into(),
                },
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");
    }

    #[tokio::test]
    async fn returns_not_found_and_invalid_role() {
        let repo = Arc::new(FakeUserRepository::new());
        let use_case = AssignRoleUseCase::new(repository(repo.clone()));

        let errors = use_case
            .execute(
                Role::Admin,
                Uuid::new_v4(),
                AssignRoleInDTO {
                    role: "Member".into(),
                },
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "user not found");

        let user = sample_user(Role::Member, "target@example.com");
        let id = *user.id().as_uuid();
        repo.insert(user);
        let errors = use_case
            .execute(
                Role::Admin,
                id,
                AssignRoleInDTO {
                    role: "Owner".into(),
                },
            )
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid role");
    }
}
