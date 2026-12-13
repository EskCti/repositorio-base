use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::{
    Page, ProjectFilter, ProjectReadRepository, ProjectSummary,
};
use crate::modules::catalog::domain::ProjectStatus;

/// Predicado único de filtro compartilhado por COUNT e SELECT (evita drift).
const PROJECT_FILTER_WHERE: &str = r#"
    ($1::text IS NULL OR p.status = $1)
    AND ($2::uuid IS NULL OR EXISTS (
        SELECT 1 FROM project_teams pt WHERE pt.project_id = p.id AND pt.team_id = $2))
    AND ($3::uuid IS NULL OR EXISTS (
        SELECT 1 FROM project_techs px WHERE px.project_id = p.id AND px.tech_id = $3))
"#;

/// Adapter sqlx de leitura paginada/filtrada de projetos (RF-007).
#[derive(Clone)]
pub struct ProjectReadSqlxRepository {
    pool: PgPool,
}

impl ProjectReadSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct ProjectSummaryRow {
    id: Uuid,
    name: String,
    status: String,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    owner_id: Uuid,
    team_ids: Vec<Uuid>,
    tech_ids: Vec<Uuid>,
}

impl ProjectSummaryRow {
    fn to_summary(&self) -> DomainResult<ProjectSummary> {
        Ok(ProjectSummary {
            id: self.id,
            name: self.name.clone(),
            status: ProjectStatus::parse(&self.status)?,
            start: self.start_date,
            end: self.end_date,
            owner_id: self.owner_id,
            team_ids: self.team_ids.clone(),
            tech_ids: self.tech_ids.clone(),
        })
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "project read error");
    DomainErrors::single("database error")
}

#[async_trait]
impl ProjectReadRepository for ProjectReadSqlxRepository {
    async fn list(
        &self,
        filter: &ProjectFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ProjectSummary>> {
        let status = filter.status.map(|status| status.as_str().to_string());
        let team_id = filter.team_id.map(|team_id| *team_id.as_uuid());
        let tech_id = filter.tech_id.map(|tech_id| *tech_id.as_uuid());

        let count_sql = format!("SELECT COUNT(*) FROM projects p WHERE {PROJECT_FILTER_WHERE}");
        let total: i64 = sqlx::query_scalar(&count_sql)
            .bind(&status)
            .bind(team_id)
            .bind(tech_id)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        let limit = per_page as i64;
        let offset = (page.saturating_sub(1) as i64) * limit;

        let list_sql = format!(
            r#"
            SELECT p.id, p.name, p.status, p.start_date, p.end_date, p.owner_id,
                   COALESCE((SELECT array_agg(pt.team_id ORDER BY pt.team_id)
                             FROM project_teams pt WHERE pt.project_id = p.id),
                            ARRAY[]::uuid[]) AS team_ids,
                   COALESCE((SELECT array_agg(px.tech_id ORDER BY px.tech_id)
                             FROM project_techs px WHERE px.project_id = p.id),
                            ARRAY[]::uuid[]) AS tech_ids
            FROM projects p
            WHERE {PROJECT_FILTER_WHERE}
            ORDER BY p.name, p.id
            LIMIT $4 OFFSET $5
            "#
        );
        let rows = sqlx::query_as::<_, ProjectSummaryRow>(&list_sql)
            .bind(&status)
            .bind(team_id)
            .bind(tech_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;

        let items = rows
            .iter()
            .map(ProjectSummaryRow::to_summary)
            .collect::<DomainResult<Vec<_>>>()?;

        Ok(Page::new(items, page, per_page, total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_maps_to_summary() {
        let row = ProjectSummaryRow {
            id: Uuid::new_v4(),
            name: "Atlas".into(),
            status: "InProgress".into(),
            start_date: NaiveDate::parse_from_str("2026-01-01", "%Y-%m-%d").ok(),
            end_date: NaiveDate::parse_from_str("2026-02-01", "%Y-%m-%d").ok(),
            owner_id: Uuid::new_v4(),
            team_ids: vec![Uuid::new_v4()],
            tech_ids: vec![Uuid::new_v4()],
        };
        let summary = row.to_summary().unwrap();
        assert_eq!(summary.name, "Atlas");
        assert_eq!(summary.status, ProjectStatus::InProgress);
        assert_eq!(summary.team_ids.len(), 1);
        assert_eq!(summary.tech_ids.len(), 1);
    }

    #[test]
    fn row_rejects_invalid_status() {
        let row = ProjectSummaryRow {
            id: Uuid::new_v4(),
            name: "Atlas".into(),
            status: "Unknown".into(),
            start_date: None,
            end_date: None,
            owner_id: Uuid::new_v4(),
            team_ids: Vec::new(),
            tech_ids: Vec::new(),
        };
        assert!(row.to_summary().is_err());
    }
}
