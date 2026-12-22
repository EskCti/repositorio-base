use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::flags::domain::ports::{FlagAuditRepository, Page};
use crate::modules::flags::domain::{FlagAction, FlagAuditEntry, FlagId};

#[derive(Clone)]
pub struct SqlxFlagAuditRepository {
    pool: PgPool,
}

impl SqlxFlagAuditRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct FlagAuditRow {
    id: i64,
    flag_id: Uuid,
    action: String,
    actor_id: Uuid,
    changed_at: DateTime<Utc>,
    snapshot: Json<serde_json::Value>,
}

impl FlagAuditRow {
    fn to_domain(&self) -> DomainResult<FlagAuditEntry> {
        let action = FlagAction::parse(&self.action)?;
        Ok(FlagAuditEntry::restore(
            self.id,
            FlagId::new(self.flag_id),
            action,
            self.actor_id,
            self.changed_at,
            self.snapshot.0.clone(),
        ))
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "feature flag audit persistence error");
    DomainErrors::single("database error")
}

#[async_trait]
impl FlagAuditRepository for SqlxFlagAuditRepository {
    async fn append(&self, entry: &FlagAuditEntry) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO feature_flag_audit (flag_id, action, actor_id, changed_at, snapshot)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(*entry.flag_id().as_uuid())
        .bind(entry.action().as_str())
        .bind(entry.actor_id())
        .bind(entry.changed_at())
        .bind(Json(entry.snapshot().clone()))
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(())
    }

    async fn list_by_flag(
        &self,
        flag_id: &FlagId,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<FlagAuditEntry>> {
        let flag_uuid = *flag_id.as_uuid();
        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM feature_flag_audit WHERE flag_id = $1")
                .bind(flag_uuid)
                .fetch_one(&self.pool)
                .await
                .map_err(db_error)?;

        let limit = i64::from(per_page);
        let offset = i64::from(page.saturating_sub(1)) * limit;
        let rows = sqlx::query_as::<_, FlagAuditRow>(
            r#"
            SELECT id, flag_id, action, actor_id, changed_at, snapshot
            FROM feature_flag_audit
            WHERE flag_id = $1
            ORDER BY changed_at DESC, id DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(flag_uuid)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let items = rows
            .iter()
            .map(FlagAuditRow::to_domain)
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

    #[test]
    fn row_maps_to_domain_entry() {
        let flag_id = FlagId::new_v4();
        let actor = Uuid::new_v4();
        let changed_at = Utc::now();
        let row = FlagAuditRow {
            id: 10,
            flag_id: *flag_id.as_uuid(),
            action: "updated".into(),
            actor_id: actor,
            changed_at,
            snapshot: Json(serde_json::json!({"key": "checkout-v2"})),
        };
        let entry = row.to_domain().unwrap();
        assert_eq!(entry.id(), 10);
        assert_eq!(*entry.flag_id(), flag_id);
        assert_eq!(entry.action(), FlagAction::Updated);
        assert_eq!(entry.actor_id(), actor);
        assert_eq!(entry.changed_at(), changed_at);
        assert_eq!(entry.snapshot()["key"], "checkout-v2");
    }

    #[test]
    fn row_rejects_invalid_action() {
        let row = FlagAuditRow {
            id: 1,
            flag_id: Uuid::new_v4(),
            action: "deleted".into(),
            actor_id: Uuid::new_v4(),
            changed_at: Utc::now(),
            snapshot: Json(serde_json::json!({})),
        };
        assert_eq!(
            row.to_domain().unwrap_err().as_slice()[0].message(),
            "invalid flag audit action"
        );
    }
}
