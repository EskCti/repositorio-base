use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::flags::domain::ports::{FeatureFlagRepository, FlagFilter, Page};
use crate::modules::flags::domain::{
    FeatureFlag, FlagDescription, FlagEnvironment, FlagId, FlagKey, FlagName, FlagStatus,
    RolloutPercentage, TargetSubjects, FLAG_KEY_CONFLICT,
};

const FLAG_COLUMNS: &str = r#"
    id, flag_key, environment, name, description, enabled, rollout_percentage,
    target_subjects, status, created_by, updated_by, created_at, updated_at
"#;

#[derive(Clone)]
pub struct SqlxFeatureFlagRepository {
    pool: PgPool,
}

impl SqlxFeatureFlagRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct FeatureFlagRow {
    id: Uuid,
    flag_key: String,
    environment: String,
    name: String,
    description: Option<String>,
    enabled: bool,
    rollout_percentage: i16,
    target_subjects: Json<Vec<String>>,
    status: String,
    created_by: Uuid,
    updated_by: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl FeatureFlagRow {
    fn to_domain(&self) -> DomainResult<FeatureFlag> {
        let key = FlagKey::try_new(&self.flag_key)?;
        let environment = FlagEnvironment::parse(&self.environment)?;
        let name = FlagName::try_new(&self.name)?;
        let description = match self
            .description
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => Some(FlagDescription::try_new(raw)?),
            None => None,
        };
        let rollout_percentage = RolloutPercentage::try_new(i64::from(self.rollout_percentage))?;
        let target_subjects = TargetSubjects::try_new(&self.target_subjects.0)?;
        let status = FlagStatus::parse(&self.status)?;
        Ok(FeatureFlag::restore(
            FlagId::new(self.id),
            key,
            environment,
            name,
            description,
            self.enabled,
            rollout_percentage,
            target_subjects,
            status,
            self.created_by,
            self.updated_by,
            self.created_at,
            self.updated_at,
        ))
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "feature flag persistence error");
    DomainErrors::single("database error")
}

fn map_insert_error(error: sqlx::Error) -> DomainErrors {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.is_unique_violation() {
            return DomainErrors::single(FLAG_KEY_CONFLICT);
        }
    }
    db_error(error)
}

/// Escapa `%`, `_` e `\` para uso em `ILIKE ... ESCAPE '\'`.
fn escape_like(raw: &str) -> String {
    let mut output = String::with_capacity(raw.len());
    for character in raw.chars() {
        if matches!(character, '\\' | '%' | '_') {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

#[async_trait]
impl FeatureFlagRepository for SqlxFeatureFlagRepository {
    async fn insert(&self, flag: &FeatureFlag) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO feature_flags (
                id, flag_key, environment, name, description, enabled, rollout_percentage,
                target_subjects, status, created_by, updated_by, created_at, updated_at
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7,
                $8, $9, $10, $11, $12, $13
            )
            "#,
        )
        .bind(*flag.id().as_uuid())
        .bind(flag.key().as_str())
        .bind(flag.environment().as_str())
        .bind(flag.name().as_str())
        .bind(flag.description().map(FlagDescription::as_str))
        .bind(flag.enabled())
        .bind(i16::from(flag.rollout_percentage().as_u8()))
        .bind(Json(flag.target_subjects().to_vec()))
        .bind(flag.status().as_str())
        .bind(flag.created_by())
        .bind(flag.updated_by())
        .bind(flag.created_at())
        .bind(flag.updated_at())
        .execute(&self.pool)
        .await
        .map_err(map_insert_error)?;
        Ok(())
    }

    async fn update(&self, flag: &FeatureFlag) -> DomainResult<()> {
        sqlx::query(
            r#"
            UPDATE feature_flags
            SET name = $2,
                description = $3,
                enabled = $4,
                rollout_percentage = $5,
                target_subjects = $6,
                status = $7,
                updated_by = $8,
                updated_at = $9
            WHERE id = $1
            "#,
        )
        .bind(*flag.id().as_uuid())
        .bind(flag.name().as_str())
        .bind(flag.description().map(FlagDescription::as_str))
        .bind(flag.enabled())
        .bind(i16::from(flag.rollout_percentage().as_u8()))
        .bind(Json(flag.target_subjects().to_vec()))
        .bind(flag.status().as_str())
        .bind(flag.updated_by())
        .bind(flag.updated_at())
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(())
    }

    async fn find_by_id(&self, id: &FlagId) -> DomainResult<Option<FeatureFlag>> {
        let sql = format!("SELECT {FLAG_COLUMNS} FROM feature_flags WHERE id = $1");
        let row = sqlx::query_as::<_, FeatureFlagRow>(&sql)
            .bind(*id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn find_by_key(
        &self,
        environment: FlagEnvironment,
        key: &FlagKey,
    ) -> DomainResult<Option<FeatureFlag>> {
        let sql = format!(
            "SELECT {FLAG_COLUMNS} FROM feature_flags WHERE environment = $1 AND flag_key = $2"
        );
        let row = sqlx::query_as::<_, FeatureFlagRow>(&sql)
            .bind(environment.as_str())
            .bind(key.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn list(
        &self,
        filter: &FlagFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FeatureFlag>> {
        let environment = filter.environment.map(|value| value.as_str().to_string());
        let status = filter.status.map(|value| value.as_str().to_string());
        let search = filter
            .q
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
            .map(|raw| format!("%{}%", escape_like(raw)));

        let where_clause = r#"
            WHERE ($1::text IS NULL OR environment = $1)
              AND ($2::text IS NULL OR status = $2)
              AND (
                $3::text IS NULL
                OR flag_key ILIKE $3 ESCAPE '\'
                OR name ILIKE $3 ESCAPE '\'
              )
        "#;

        let count_sql = format!("SELECT COUNT(*) FROM feature_flags {where_clause}");
        let total: i64 = sqlx::query_scalar(&count_sql)
            .bind(&environment)
            .bind(&status)
            .bind(&search)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        let limit = i64::from(per_page);
        let offset = i64::from(page.saturating_sub(1)) * limit;
        let list_sql = format!(
            r#"
            SELECT {FLAG_COLUMNS}
            FROM feature_flags
            {where_clause}
            ORDER BY updated_at DESC, id ASC
            LIMIT $4 OFFSET $5
            "#
        );
        let rows = sqlx::query_as::<_, FeatureFlagRow>(&list_sql)
            .bind(&environment)
            .bind(&status)
            .bind(&search)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;
        let items = rows
            .iter()
            .map(FeatureFlagRow::to_domain)
            .collect::<DomainResult<Vec<_>>>()?;

        Ok(Page {
            items,
            page,
            per_page,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_row() -> FeatureFlagRow {
        let actor = Uuid::new_v4();
        let created_at = Utc::now();
        FeatureFlagRow {
            id: Uuid::new_v4(),
            flag_key: "checkout-v2".into(),
            environment: "production".into(),
            name: "Checkout V2".into(),
            description: Some("Nova experiência".into()),
            enabled: true,
            rollout_percentage: 50,
            target_subjects: Json(vec!["Alice".into(), "Bob".into()]),
            status: "active".into(),
            created_by: actor,
            updated_by: actor,
            created_at,
            updated_at: created_at,
        }
    }

    #[test]
    fn escape_like_escapes_wildcards_and_backslash() {
        assert_eq!(escape_like("checkout"), "checkout");
        assert_eq!(escape_like("100%_off\\path"), "100\\%\\_off\\\\path");
    }

    #[test]
    fn row_maps_to_domain_flag() {
        let row = sample_row();
        let flag = row.to_domain().unwrap();
        assert_eq!(*flag.id(), FlagId::new(row.id));
        assert_eq!(flag.key().as_str(), "checkout-v2");
        assert_eq!(flag.environment(), FlagEnvironment::Production);
        assert_eq!(flag.name().as_str(), "Checkout V2");
        assert_eq!(
            flag.description().map(FlagDescription::as_str),
            Some("Nova experiência")
        );
        assert!(flag.enabled());
        assert_eq!(flag.rollout_percentage().as_u8(), 50);
        assert_eq!(flag.target_subjects().to_vec(), vec!["Alice", "Bob"]);
        assert_eq!(flag.status(), FlagStatus::Active);
        assert_eq!(flag.created_by(), row.created_by);
        assert_eq!(flag.updated_at(), row.updated_at);
    }

    #[test]
    fn row_maps_archived_without_description() {
        let row = FeatureFlagRow {
            description: None,
            enabled: false,
            rollout_percentage: 0,
            target_subjects: Json(vec![]),
            status: "archived".into(),
            ..sample_row()
        };
        let flag = row.to_domain().unwrap();
        assert_eq!(flag.status(), FlagStatus::Archived);
        assert!(flag.description().is_none());
    }

    #[test]
    fn row_rejects_invalid_data() {
        let invalid_rollout = FeatureFlagRow {
            rollout_percentage: 150,
            ..sample_row()
        };
        assert!(invalid_rollout.to_domain().is_err());

        let invalid_env = FeatureFlagRow {
            environment: "qa".into(),
            ..sample_row()
        };
        assert!(invalid_env.to_domain().is_err());
    }
}
