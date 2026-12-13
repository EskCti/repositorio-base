use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::TechnologyRepository;
use crate::modules::catalog::domain::{TechCategory, TechId, TechTag, Technology};

/// Adapter sqlx do catálogo global de tecnologias (DEC-016).
#[derive(Clone)]
pub struct TechnologySqlxRepository {
    pool: PgPool,
}

impl TechnologySqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct TechnologyRow {
    id: Uuid,
    tag: String,
    category: Option<String>,
}

impl TechnologyRow {
    fn to_domain(&self) -> DomainResult<Technology> {
        let category = match self.category.as_deref() {
            Some(raw) => Some(TechCategory::parse(raw)?),
            None => None,
        };
        Ok(Technology::restore(
            TechId::new(self.id),
            TechTag::try_new(&self.tag)?,
            category,
        ))
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return DomainErrors::single("technology already exists");
        }
    }
    tracing::error!(%error, "technology persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl TechnologyRepository for TechnologySqlxRepository {
    async fn save(&self, technology: &Technology) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO technologies (id, tag, category)
            VALUES ($1, $2, $3)
            ON CONFLICT (id) DO UPDATE SET
                tag = EXCLUDED.tag,
                category = EXCLUDED.category,
                updated_at = now()
            "#,
        )
        .bind(*technology.id().as_uuid())
        .bind(technology.tag().as_str())
        .bind(technology.category().map(|category| category.as_str()))
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Technology>> {
        let row = sqlx::query_as::<_, TechnologyRow>(
            "SELECT id, tag, category FROM technologies WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn find_by_tag(&self, tag: &TechTag) -> DomainResult<Option<Technology>> {
        let row = sqlx::query_as::<_, TechnologyRow>(
            "SELECT id, tag, category FROM technologies WHERE tag = $1",
        )
        .bind(tag.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn list(&self) -> DomainResult<Vec<Technology>> {
        let rows = sqlx::query_as::<_, TechnologyRow>(
            "SELECT id, tag, category FROM technologies ORDER BY tag",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        rows.iter().map(TechnologyRow::to_domain).collect()
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM technologies WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_maps_to_domain() {
        let row = TechnologyRow {
            id: Uuid::new_v4(),
            tag: "rust".into(),
            category: Some("Language".into()),
        };
        let technology = row.to_domain().unwrap();
        assert_eq!(technology.tag().as_str(), "rust");
        assert_eq!(technology.category(), Some(TechCategory::Language));
    }

    #[test]
    fn row_without_category_maps() {
        let row = TechnologyRow {
            id: Uuid::new_v4(),
            tag: "kafka".into(),
            category: None,
        };
        assert!(row.to_domain().unwrap().category().is_none());
    }

    #[test]
    fn row_rejects_invalid_category() {
        let row = TechnologyRow {
            id: Uuid::new_v4(),
            tag: "rust".into(),
            category: Some("scripting".into()),
        };
        assert!(row.to_domain().is_err());
    }
}
