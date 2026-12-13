use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::user::User;
use super::value_objects::{Email, PasswordHash, RawPassword, Role, UserStatus};

/// Página genérica de leitura (CQRS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: u32, per_page: u32, total: i64) -> Self {
        Self {
            items,
            page,
            per_page,
            total,
        }
    }
}

/// Projeção de leitura de usuário (não expõe `password_hash`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub status: UserStatus,
}

/// Porta de persistência do aggregate `User`.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<User>>;
    async fn find_by_email(&self, email: &Email) -> DomainResult<Option<User>>;
    async fn exists_by_email(&self, email: &Email) -> DomainResult<bool>;
    async fn list(&self, page: u32, per_page: u32) -> DomainResult<Page<UserSummary>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}

/// Porta de leitura do diretório de usuários, publicada pelo Identity para
/// outros Bounded Contexts (DEC-013). Não expõe a entidade `User`.
#[async_trait]
pub trait UserDirectoryPort: Send + Sync {
    async fn user_exists(&self, id: Uuid) -> DomainResult<bool>;
    async fn get_summary(&self, id: Uuid) -> DomainResult<Option<UserSummary>>;
}

/// Porta de hashing de senha (implementação Argon2 na infraestrutura — RN-007).
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &RawPassword) -> DomainResult<PasswordHash>;
    fn verify(&self, password: &RawPassword, hash: &PasswordHash) -> DomainResult<bool>;
}

/// Claims do JWT (DEC-010): `sub`, `role`, `exp`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: Role,
    pub exp: i64,
}

/// Token emitido + tempo de expiração em segundos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedToken {
    pub token: String,
    pub expires_in: i64,
}

/// Porta de emissão/validação de token (implementação JWT HS256 na infraestrutura).
pub trait TokenIssuer: Send + Sync {
    fn issue(&self, user: &User) -> DomainResult<IssuedToken>;
    fn validate(&self, token: &str) -> DomainResult<Claims>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_exposes_its_fields() {
        let page = Page::new(vec![1, 2, 3], 2, 10, 42);
        assert_eq!(page.items, vec![1, 2, 3]);
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.total, 42);
    }

    #[test]
    fn claims_serialize_and_roundtrip() {
        let claims = Claims {
            sub: Uuid::new_v4(),
            role: Role::Admin,
            exp: 123,
        };
        let serialized = serde_json::to_string(&claims).unwrap();
        let decoded: Claims = serde_json::from_str(&serialized).unwrap();
        assert_eq!(decoded, claims);
    }
}
