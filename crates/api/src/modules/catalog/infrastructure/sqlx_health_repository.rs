use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::{
    HealthDashboard, HealthReadRepository, StatusTotal, TeamTotal, TechnologyTotal,
};
use crate::modules::catalog::domain::ProjectStatus;

/// Adapter sqlx das agregações do dashboard de saúde (RF-008).
#[derive(Clone)]
pub struct HealthSqlxRepository {
    pool: PgPool,
}

impl HealthSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct StatusTotalRow {
    status: String,
    total: i64,
}

#[derive(Debug, FromRow)]
struct IdTotalRow {
    id: Uuid,
    total: i64,
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "health dashboard query failed");
    DomainErrors::single("database error")
}

#[async_trait]
impl HealthReadRepository for HealthSqlxRepository {
    async fn dashboard(&self) -> DomainResult<HealthDashboard> {
        let total_projects: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        let status_rows = sqlx::query_as::<_, StatusTotalRow>(
            "SELECT status, COUNT(*) AS total FROM projects GROUP BY status ORDER BY status",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let team_rows = sqlx::query_as::<_, IdTotalRow>(
            "SELECT team_id AS id, COUNT(DISTINCT project_id) AS total
             FROM project_teams GROUP BY team_id ORDER BY total DESC, team_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let tech_rows = sqlx::query_as::<_, IdTotalRow>(
            "SELECT tech_id AS id, COUNT(DISTINCT project_id) AS total
             FROM project_techs GROUP BY tech_id ORDER BY total DESC, tech_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let mut by_status = Vec::with_capacity(status_rows.len());
        for row in &status_rows {
            by_status.push(StatusTotal {
                status: ProjectStatus::parse(&row.status)?,
                total: row.total,
            });
        }

        Ok(HealthDashboard {
            total_projects,
            by_status,
            by_team: team_rows
                .iter()
                .map(|row| TeamTotal {
                    team_id: row.id,
                    total: row.total,
                })
                .collect(),
            by_technology: tech_rows
                .iter()
                .map(|row| TechnologyTotal {
                    tech_id: row.id,
                    total: row.total,
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_row_parses_status() {
        let row = StatusTotalRow {
            status: "InProgress".into(),
            total: 3,
        };
        assert_eq!(
            ProjectStatus::parse(&row.status).unwrap(),
            ProjectStatus::InProgress
        );
        assert_eq!(row.total, 3);
    }

    #[test]
    fn status_row_rejects_invalid_status() {
        assert!(ProjectStatus::parse("Unknown").is_err());
    }
}
