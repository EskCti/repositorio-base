use std::collections::BTreeSet;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::ProjectRepository;
use crate::modules::catalog::domain::{
    OwnerId, Period, Project, ProjectDescription, ProjectId, ProjectName, ProjectStatus, TeamId,
    TechId,
};

/// Adapter sqlx do aggregate `Project` (inclui vínculos N:N).
#[derive(Clone)]
pub struct ProjectSqlxRepository {
    pool: PgPool,
}

impl ProjectSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct ProjectRow {
    id: Uuid,
    name: String,
    description: String,
    status: String,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    owner_id: Uuid,
    archived_at: Option<DateTime<Utc>>,
}

impl ProjectRow {
    fn to_domain(
        &self,
        team_ids: BTreeSet<TeamId>,
        tech_ids: BTreeSet<TechId>,
    ) -> DomainResult<Project> {
        let period = match (self.start_date, self.end_date) {
            (Some(start), Some(end)) => Some(Period::try_new(start, end)?),
            _ => None,
        };
        Project::restore(
            ProjectId::new(self.id),
            ProjectName::try_new(&self.name)?,
            ProjectDescription::try_new(&self.description)?,
            ProjectStatus::parse(&self.status)?,
            period,
            OwnerId::new(self.owner_id),
            self.archived_at,
            team_ids,
            tech_ids,
        )
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "project persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl ProjectRepository for ProjectSqlxRepository {
    async fn save(&self, project: &Project) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let id = *project.id().as_uuid();
        let period = project.period();

        sqlx::query(
            r#"
            INSERT INTO projects (id, name, description, status, start_date, end_date, owner_id, archived_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                description = EXCLUDED.description,
                status = EXCLUDED.status,
                start_date = EXCLUDED.start_date,
                end_date = EXCLUDED.end_date,
                owner_id = EXCLUDED.owner_id,
                archived_at = EXCLUDED.archived_at,
                updated_at = now()
            "#,
        )
        .bind(id)
        .bind(project.name().as_str())
        .bind(project.description().as_str())
        .bind(project.status().as_str())
        .bind(period.map(|p| p.start()))
        .bind(period.map(|p| p.end()))
        .bind(*project.owner_id().as_uuid())
        .bind(project.archived_at())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

        sqlx::query("DELETE FROM project_teams WHERE project_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        for team_id in project.team_ids() {
            sqlx::query("INSERT INTO project_teams (project_id, team_id) VALUES ($1, $2)")
                .bind(id)
                .bind(*team_id.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }

        sqlx::query("DELETE FROM project_techs WHERE project_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        for tech_id in project.tech_ids() {
            sqlx::query("INSERT INTO project_techs (project_id, tech_id) VALUES ($1, $2)")
                .bind(id)
                .bind(*tech_id.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }

        tx.commit().await.map_err(db_error)
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Project>> {
        let row = sqlx::query_as::<_, ProjectRow>(
            r#"
            SELECT id, name, description, status, start_date, end_date, owner_id, archived_at
            FROM projects WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };

        let team_ids = load_team_ids(&self.pool, id).await?;
        let tech_ids = load_tech_ids(&self.pool, id).await?;
        row.to_domain(team_ids, tech_ids).map(Some)
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        sqlx::query("DELETE FROM project_teams WHERE project_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        sqlx::query("DELETE FROM project_techs WHERE project_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        sqlx::query("DELETE FROM projects WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)
    }

    async fn exists(&self, id: Uuid) -> DomainResult<bool> {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM projects WHERE id = $1)")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }
}

async fn load_team_ids(pool: &PgPool, project_id: Uuid) -> DomainResult<BTreeSet<TeamId>> {
    let ids =
        sqlx::query_scalar::<_, Uuid>("SELECT team_id FROM project_teams WHERE project_id = $1")
            .bind(project_id)
            .fetch_all(pool)
            .await
            .map_err(db_error)?;
    Ok(ids.into_iter().map(TeamId::new).collect())
}

async fn load_tech_ids(pool: &PgPool, project_id: Uuid) -> DomainResult<BTreeSet<TechId>> {
    let ids =
        sqlx::query_scalar::<_, Uuid>("SELECT tech_id FROM project_techs WHERE project_id = $1")
            .bind(project_id)
            .fetch_all(pool)
            .await
            .map_err(db_error)?;
    Ok(ids.into_iter().map(TechId::new).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(status: &str) -> ProjectRow {
        ProjectRow {
            id: Uuid::new_v4(),
            name: "Atlas".into(),
            description: "desc".into(),
            status: status.into(),
            start_date: NaiveDate::parse_from_str("2026-01-01", "%Y-%m-%d").ok(),
            end_date: NaiveDate::parse_from_str("2026-02-01", "%Y-%m-%d").ok(),
            owner_id: Uuid::new_v4(),
            archived_at: None,
        }
    }

    #[test]
    fn row_maps_to_domain_with_period_and_links() {
        let row = row("InProgress");
        let team = TeamId::new_v4();
        let tech = TechId::new_v4();
        let mut teams = BTreeSet::new();
        teams.insert(team);
        let mut techs = BTreeSet::new();
        techs.insert(tech);

        let project = row.to_domain(teams, techs).unwrap();
        assert_eq!(project.name().as_str(), "Atlas");
        assert_eq!(project.status(), ProjectStatus::InProgress);
        assert_eq!(project.period().unwrap().start().to_string(), "2026-01-01");
        assert!(project.team_ids().contains(&team));
        assert!(project.tech_ids().contains(&tech));
    }

    #[test]
    fn row_without_dates_has_no_period() {
        let mut row = row("Planned");
        row.start_date = None;
        row.end_date = None;
        let project = row.to_domain(BTreeSet::new(), BTreeSet::new()).unwrap();
        assert!(project.period().is_none());
    }

    #[test]
    fn row_rejects_invalid_status_and_inconsistent_archive() {
        let invalid = row("Unknown").to_domain(BTreeSet::new(), BTreeSet::new());
        assert!(invalid.is_err());

        let mut archived = row("Archived");
        archived.archived_at = None;
        assert!(archived
            .to_domain(BTreeSet::new(), BTreeSet::new())
            .is_err());
    }
}
