use std::sync::Arc;

use shared_kernel::DomainResult;
use uuid::Uuid;

use crate::modules::identity::domain::ports::{Page, UserRepository, UserSummary};
use crate::modules::identity::domain::{Action, RbacPolicy, Role};

use super::dto::UserOutDTO;
use super::{forbidden, user_not_found};

/// Leitura paginada de usuários (admin-only — RN-006).
pub struct ListUsersQuery {
    repository: Arc<dyn UserRepository>,
}

impl ListUsersQuery {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        actor_role: Role,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<UserSummary>> {
        if !RbacPolicy::can(actor_role, Action::ListUsers) {
            return Err(forbidden());
        }
        self.repository.list(page, per_page).await
    }
}

/// Perfil do usuário autenticado (claims.sub).
pub struct GetProfileQuery {
    repository: Arc<dyn UserRepository>,
}

impl GetProfileQuery {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, user_id: Uuid) -> DomainResult<Option<UserOutDTO>> {
        match self.repository.find_by_id(user_id).await? {
            Some(user) => Ok(Some(UserOutDTO::from_user(&user))),
            None => Ok(None),
        }
    }
}

/// Converte uma busca obrigatória de perfil em erro `user not found`.
pub fn require_profile(profile: Option<UserOutDTO>) -> DomainResult<UserOutDTO> {
    profile.ok_or_else(user_not_found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::application::test_support::{
        repository, sample_user, FakeUserRepository,
    };

    #[tokio::test]
    async fn admin_lists_users_with_pagination() {
        let repo = Arc::new(FakeUserRepository::new());
        repo.insert(sample_user(Role::Admin, "admin@example.com"));
        repo.insert(sample_user(Role::Member, "member@example.com"));
        let query = ListUsersQuery::new(repository(repo));

        let page = query.execute(Role::Admin, 1, 10).await.unwrap();
        assert_eq!(page.total, 2);
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 10);
    }

    #[tokio::test]
    async fn member_is_forbidden_to_list() {
        let repo = Arc::new(FakeUserRepository::new());
        let query = ListUsersQuery::new(repository(repo));

        let errors = query.execute(Role::Member, 1, 10).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "forbidden");
    }

    #[tokio::test]
    async fn get_profile_returns_user_or_none() {
        let user = sample_user(Role::Member, "ana@example.com");
        let id = *user.id().as_uuid();
        let repo = Arc::new(FakeUserRepository::with_user(user));
        let query = GetProfileQuery::new(repository(repo));

        let profile = query.execute(id).await.unwrap().expect("profile");
        assert_eq!(profile.email, "ana@example.com");
        assert!(query.execute(Uuid::new_v4()).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn require_profile_maps_none_to_error() {
        assert!(require_profile(None).is_err());
        let user = sample_user(Role::Member, "ana@example.com");
        let dto = UserOutDTO::from_user(&user);
        assert_eq!(require_profile(Some(dto.clone())).unwrap(), dto);
    }
}
