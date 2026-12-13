use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::{TeamReadRepository, TeamSummary};

/// Adapter sqlx da listagem de equipes.
#[derive(Clone)]
pub struct TeamReadSqlxRepository {
    pool: PgPool,
}

impl TeamReadSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct TeamSummaryRow {
    id: Uuid,
    name: String,
    member_count: i64,
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "team read error");
    DomainErrors::single("database error")
}

#[async_trait]
impl TeamReadRepository for TeamReadSqlxRepository {
    async fn list(&self) -> DomainResult<Vec<TeamSummary>> {
        let rows = sqlx::query_as::<_, TeamSummaryRow>(
            "SELECT t.id, t.name, COUNT(m.id) AS member_count
             FROM teams t LEFT JOIN members m ON m.team_id = t.id
             GROUP BY t.id, t.name ORDER BY t.name, t.id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        Ok(rows
            .into_iter()
            .map(|row| TeamSummary {
                id: row.id,
                name: row.name,
                member_count: row.member_count,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_row_fields() {
        let row = TeamSummaryRow {
            id: Uuid::new_v4(),
            name: "Core".into(),
            member_count: 2,
        };
        assert_eq!(row.member_count, 2);
        assert_eq!(row.name, "Core");
    }
}
