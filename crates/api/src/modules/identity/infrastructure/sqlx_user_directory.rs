use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::ports::{UserDirectoryPort, UserSummary};
use crate::modules::identity::domain::{Role, UserStatus};

/// Adapter sqlx da porta `UserDirectoryPort` (DEC-013).
///
/// Lê apenas os campos necessários do diretório, sem expor a entidade `User`.
#[derive(Clone)]
pub struct SqlxUserDirectoryAdapter {
    pool: PgPool,
}

impl SqlxUserDirectoryAdapter {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct UserSummaryRow {
    id: Uuid,
    name: String,
    email: String,
    role: String,
    status: String,
}

impl UserSummaryRow {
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
    tracing::error!(%error, "user directory query failed");
    DomainErrors::single("database error")
}

#[async_trait]
impl UserDirectoryPort for SqlxUserDirectoryAdapter {
    async fn user_exists(&self, id: Uuid) -> DomainResult<bool> {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }

    async fn get_summary(&self, id: Uuid) -> DomainResult<Option<UserSummary>> {
        let row = sqlx::query_as::<_, UserSummaryRow>(
            "SELECT id, name, email, role, status FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        row.map(|row| row.to_summary()).transpose()
    }
}
