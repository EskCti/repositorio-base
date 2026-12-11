//! Fakes in-memory para testes de domain/application (sem Postgres).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};
use uuid::Uuid;

use crate::modules::identity::domain::ports::{
    Claims, IssuedToken, Page, PasswordHasher, TokenIssuer, UserRepository, UserSummary,
};
use crate::modules::identity::domain::{
    Email, PasswordHash, RawPassword, Role, User, UserId, UserName,
};

/// Repositório fake em memória.
#[derive(Clone, Default)]
pub struct FakeUserRepository {
    users: Arc<Mutex<HashMap<Uuid, User>>>,
}

impl FakeUserRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_user(user: User) -> Self {
        let repository = Self::new();
        repository.insert(user);
        repository
    }

    pub fn insert(&self, user: User) {
        self.users
            .lock()
            .expect("fake repository lock")
            .insert(*user.id().as_uuid(), user);
    }

    pub fn count(&self) -> usize {
        self.users.lock().expect("fake repository lock").len()
    }

    pub fn find_by_email_str(&self, email: &str) -> Option<User> {
        self.users
            .lock()
            .expect("fake repository lock")
            .values()
            .find(|user| user.email().as_str() == email)
            .cloned()
    }
}

#[async_trait]
impl UserRepository for FakeUserRepository {
    async fn save(&self, user: &User) -> DomainResult<()> {
        self.insert(user.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<User>> {
        Ok(self
            .users
            .lock()
            .expect("fake repository lock")
            .get(&id)
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> DomainResult<Option<User>> {
        Ok(self
            .users
            .lock()
            .expect("fake repository lock")
            .values()
            .find(|user| user.email() == email)
            .cloned())
    }

    async fn exists_by_email(&self, email: &Email) -> DomainResult<bool> {
        Ok(self
            .users
            .lock()
            .expect("fake repository lock")
            .values()
            .any(|user| user.email() == email))
    }

    async fn list(&self, page: u32, per_page: u32) -> DomainResult<Page<UserSummary>> {
        let guard = self.users.lock().expect("fake repository lock");
        let mut users: Vec<&User> = guard.values().collect();
        users.sort_by_key(|user| *user.id().as_uuid());
        let total = users.len() as i64;
        let start = (page.saturating_sub(1) as usize) * per_page as usize;
        let items = users
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .map(|user| UserSummary {
                id: *user.id().as_uuid(),
                name: user.name().as_str().to_string(),
                email: user.email().as_str().to_string(),
                role: user.role(),
                status: user.status(),
            })
            .collect();
        Ok(Page::new(items, page, per_page, total))
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.users.lock().expect("fake repository lock").remove(&id);
        Ok(())
    }
}

/// Hasher fake determinístico: `hashed:<raw>`.
#[derive(Clone, Default)]
pub struct FakePasswordHasher;

impl PasswordHasher for FakePasswordHasher {
    fn hash(&self, password: &RawPassword) -> DomainResult<PasswordHash> {
        PasswordHash::new(format!("hashed:{}", password.expose_secret()))
    }

    fn verify(&self, password: &RawPassword, hash: &PasswordHash) -> DomainResult<bool> {
        Ok(hash.as_str() == format!("hashed:{}", password.expose_secret()))
    }
}

/// Hasher que sempre falha (simula erro de infraestrutura).
#[derive(Clone, Default)]
pub struct FailingPasswordHasher;

impl PasswordHasher for FailingPasswordHasher {
    fn hash(&self, _: &RawPassword) -> DomainResult<PasswordHash> {
        Err(DomainErrors::single("hash failure"))
    }

    fn verify(&self, _: &RawPassword, _: &PasswordHash) -> DomainResult<bool> {
        Err(DomainErrors::single("verify failure"))
    }
}

/// Emissor de token fake determinístico.
#[derive(Clone, Default)]
pub struct FakeTokenIssuer;

impl TokenIssuer for FakeTokenIssuer {
    fn issue(&self, user: &User) -> DomainResult<IssuedToken> {
        Ok(IssuedToken {
            token: format!("token:{}", user.id()),
            expires_in: 3600,
        })
    }

    fn validate(&self, _: &str) -> DomainResult<Claims> {
        Err(DomainErrors::single("not implemented in fake"))
    }
}

/// Emissor de token que sempre falha.
#[derive(Clone, Default)]
pub struct FailingTokenIssuer;

impl TokenIssuer for FailingTokenIssuer {
    fn issue(&self, _: &User) -> DomainResult<IssuedToken> {
        Err(DomainErrors::single("token failure"))
    }

    fn validate(&self, _: &str) -> DomainResult<Claims> {
        Err(DomainErrors::single("token failure"))
    }
}

/// Usuário de exemplo com hash fake.
pub fn sample_user(role: Role, email: &str) -> User {
    User::register(
        UserId::new_v4(),
        UserName::try_new("Sample User").expect("valid name"),
        Email::try_new(email).expect("valid email"),
        &RawPassword::try_new("password123").expect("valid password"),
        &FakePasswordHasher,
        role,
    )
    .expect("user registered")
}

/// Helper para coercionar para os ports.
pub fn repository(repository: Arc<FakeUserRepository>) -> Arc<dyn UserRepository> {
    repository
}

pub fn hasher() -> Arc<dyn PasswordHasher> {
    Arc::new(FakePasswordHasher)
}

pub fn token_issuer() -> Arc<dyn TokenIssuer> {
    Arc::new(FakeTokenIssuer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_repository_supports_all_operations() {
        let repository = FakeUserRepository::new();
        let user = sample_user(Role::Member, "sample@example.com");
        let id = *user.id().as_uuid();

        repository.save(&user).await.unwrap();
        assert_eq!(repository.count(), 1);
        assert!(repository.exists_by_email(user.email()).await.unwrap());
        assert!(repository
            .find_by_email(user.email())
            .await
            .unwrap()
            .is_some());
        assert!(repository.find_by_id(id).await.unwrap().is_some());

        let page = repository.list(1, 10).await.unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items.len(), 1);

        repository.delete(id).await.unwrap();
        assert_eq!(repository.count(), 0);
        assert!(repository.find_by_id(id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn fakes_fail_as_configured() {
        let hasher = FailingPasswordHasher;
        let password = RawPassword::try_new("password123").unwrap();
        assert!(hasher.hash(&password).is_err());
        assert!(hasher
            .verify(&password, &PasswordHash::new("x").unwrap())
            .is_err());

        let issuer = FailingTokenIssuer;
        assert!(issuer
            .issue(&sample_user(Role::Member, "x@example.com"))
            .is_err());
        assert!(issuer.validate("token").is_err());

        let fake_issuer = FakeTokenIssuer;
        assert!(fake_issuer.validate("token").is_err());
    }
}
