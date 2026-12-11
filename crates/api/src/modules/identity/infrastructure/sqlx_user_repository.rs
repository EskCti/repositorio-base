use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::ports::{Page, UserRepository, UserSummary};
use crate::modules::identity::domain::{
    Email, PasswordHash, Role, User, UserId, UserName, UserStatus,
};

/// Adapter sqlx do aggregate `User`.
#[derive(Clone)]
pub struct UserSqlxRepository {
    pool: PgPool,
}

impl UserSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct UserRow {
    id: Uuid,
    name: String,
    email: String,
    password_hash: String,
    role: String,
    status: String,
    created_at: DateTime<Utc>,
}

impl UserRow {
    fn to_domain(&self) -> DomainResult<User> {
        Ok(User::restore(
            UserId::new(self.id),
            UserName::try_new(&self.name)?,
            Email::try_new(&self.email)?,
            PasswordHash::new(self.password_hash.clone())?,
            Role::parse(&self.role)?,
            UserStatus::parse(&self.status)?,
            self.created_at,
        ))
    }

    fn to_summary(&self) -> DomainResult<UserSummary> {
        Ok(UserSummary {
            id: self.id,
            name: self.name.clone(),
            email: self.email.clone(),
            role: Role::parse(&self.role)?,
            status: UserStatus::parse(&self.status)?,
        })
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return DomainErrors::single("email already exists");
        }
    }
    DomainErrors::single("database error")
}

#[async_trait]
impl UserRepository for UserSqlxRepository {
    async fn save(&self, user: &User) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO users (id, name, email, password_hash, role, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                email = EXCLUDED.email,
                password_hash = EXCLUDED.password_hash,
                role = EXCLUDED.role,
                status = EXCLUDED.status
            "#,
        )
        .bind(user.id().as_uuid())
        .bind(user.name().as_str())
        .bind(user.email().as_str())
        .bind(user.password_hash().as_str())
        .bind(user.role().as_str())
        .bind(user.status().as_str())
        .bind(user.created_at())
        .execute(&self.pool)
        .await
        .map(|_| ())
        .map_err(db_error)
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<User>> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, name, email, password_hash, role, status, created_at \
             FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        match row {
            Some(row) => Ok(Some(row.to_domain()?)),
            None => Ok(None),
        }
    }

    async fn find_by_email(&self, email: &Email) -> DomainResult<Option<User>> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, name, email, password_hash, role, status, created_at \
             FROM users WHERE email = $1",
        )
        .bind(email.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        match row {
            Some(row) => Ok(Some(row.to_domain()?)),
            None => Ok(None),
        }
    }

    async fn exists_by_email(&self, email: &Email) -> DomainResult<bool> {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
            .bind(email.as_str())
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }

    async fn list(&self, page: u32, per_page: u32) -> DomainResult<Page<UserSummary>> {
        let limit = i64::from(per_page);
        let offset = i64::from(page.saturating_sub(1)) * limit;

        let rows = sqlx::query_as::<_, UserRow>(
            "SELECT id, name, email, password_hash, role, status, created_at \
             FROM users ORDER BY created_at ASC, id ASC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        let items = rows
            .iter()
            .map(UserRow::to_summary)
            .collect::<DomainResult<Vec<_>>>()?;
        Ok(Page::new(items, page, per_page, total))
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(db_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(role: &str, status: &str) -> UserRow {
        UserRow {
            id: Uuid::new_v4(),
            name: "Ana Silva".into(),
            email: "ana@example.com".into(),
            password_hash: "hash".into(),
            role: role.into(),
            status: status.into(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn maps_row_to_domain_and_summary() {
        let row = row("Admin", "Active");
        let user = row.to_domain().unwrap();
        assert_eq!(user.email().as_str(), "ana@example.com");
        assert_eq!(user.role(), Role::Admin);

        let summary = row.to_summary().unwrap();
        assert_eq!(summary.email, "ana@example.com");
        assert_eq!(summary.status, UserStatus::Active);
    }

    #[test]
    fn rejects_invalid_enum_values() {
        assert!(row("Owner", "Active").to_domain().is_err());
        assert!(row("Admin", "Disabled").to_summary().is_err());
    }
}
