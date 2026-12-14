use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::ProjectLookupPort;

/// Adapter sqlx da porta `ProjectLookupPort` (consulta por ID, sem join cross-BC).
#[derive(Clone)]
pub struct SqlxProjectLookupAdapter {
    pool: PgPool,
}

impl SqlxProjectLookupAdapter {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "project lookup error");
    DomainErrors::single("database error")
}

#[async_trait]
impl ProjectLookupPort for SqlxProjectLookupAdapter {
    async fn project_exists(&self, id: Uuid) -> DomainResult<bool> {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM projects WHERE id = $1)")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }
}
