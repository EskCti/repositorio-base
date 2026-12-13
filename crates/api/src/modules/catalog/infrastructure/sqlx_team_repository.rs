use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::TeamRepository;
use crate::modules::catalog::domain::{
    Member, MemberEmail, MemberId, MemberName, MemberRole, Team, TeamId, TeamName,
};

/// Adapter sqlx do aggregate `Team` (com membros internos).
#[derive(Clone)]
pub struct TeamSqlxRepository {
    pool: PgPool,
}

impl TeamSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct TeamRow {
    id: Uuid,
    name: String,
}

#[derive(Debug, FromRow)]
struct MemberRow {
    id: Uuid,
    name: String,
    email: String,
    role: String,
}

impl MemberRow {
    fn to_domain(&self) -> DomainResult<Member> {
        Ok(Member::restore(
            MemberId::new(self.id),
            MemberName::try_new(&self.name)?,
            MemberEmail::try_new(&self.email)?,
            MemberRole::parse(&self.role)?,
        ))
    }
}

impl TeamRow {
    fn to_domain(&self, members: Vec<Member>) -> DomainResult<Team> {
        Team::restore(
            TeamId::new(self.id),
            TeamName::try_new(&self.name)?,
            members,
        )
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "team persistence error");
    DomainErrors::single("database error")
}

/// Mapeia violação de unicidade de e-mail de membro (RN-004/DEC-012).
fn member_db_error(error: sqlx::Error) -> DomainErrors {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return DomainErrors::single("member email already exists in team");
        }
    }
    db_error(error)
}

#[async_trait]
impl TeamRepository for TeamSqlxRepository {
    async fn save(&self, team: &Team) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let id = *team.id().as_uuid();

        sqlx::query(
            r#"
            INSERT INTO teams (id, name)
            VALUES ($1, $2)
            ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, updated_at = now()
            "#,
        )
        .bind(id)
        .bind(team.name().as_str())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;

        let member_ids: Vec<Uuid> = team
            .members()
            .iter()
            .map(|member| *member.id().as_uuid())
            .collect();

        // Upsert por id preserva `created_at` e reduz lost-update (not in → delete).
        for member in team.members() {
            sqlx::query(
                r#"
                INSERT INTO members (id, team_id, name, email, role)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (id) DO UPDATE SET
                    team_id = EXCLUDED.team_id,
                    name = EXCLUDED.name,
                    email = EXCLUDED.email,
                    role = EXCLUDED.role
                "#,
            )
            .bind(*member.id().as_uuid())
            .bind(id)
            .bind(member.name().as_str())
            .bind(member.email().as_str())
            .bind(member.role().as_str())
            .execute(&mut *tx)
            .await
            .map_err(member_db_error)?;
        }

        if member_ids.is_empty() {
            sqlx::query("DELETE FROM members WHERE team_id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        } else {
            sqlx::query("DELETE FROM members WHERE team_id = $1 AND NOT (id = ANY($2))")
                .bind(id)
                .bind(&member_ids)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }

        tx.commit().await.map_err(db_error)
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<Team>> {
        let row = sqlx::query_as::<_, TeamRow>("SELECT id, name FROM teams WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };

        let member_rows = sqlx::query_as::<_, MemberRow>(
            "SELECT id, name, email, role FROM members WHERE team_id = $1 ORDER BY created_at, id",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let mut members = Vec::with_capacity(member_rows.len());
        for member_row in &member_rows {
            members.push(member_row.to_domain()?);
        }

        row.to_domain(members).map(Some)
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM teams WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }

    async fn exists(&self, id: Uuid) -> DomainResult<bool> {
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM teams WHERE id = $1)")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_row_maps_to_domain() {
        let row = MemberRow {
            id: Uuid::new_v4(),
            name: "Ana".into(),
            email: "Ana@Example.com".into(),
            role: "Leader".into(),
        };
        let member = row.to_domain().unwrap();
        assert_eq!(member.name().as_str(), "Ana");
        assert_eq!(member.email().as_str(), "ana@example.com");
        assert_eq!(member.role(), MemberRole::Leader);
    }

    #[test]
    fn team_row_maps_members() {
        let row = TeamRow {
            id: Uuid::new_v4(),
            name: "Core".into(),
        };
        let member = Member::create(
            MemberId::new_v4(),
            MemberName::try_new("Ana").unwrap(),
            MemberEmail::try_new("ana@example.com").unwrap(),
            MemberRole::Developer,
        );
        let team = row.to_domain(vec![member]).unwrap();
        assert_eq!(team.name().as_str(), "Core");
        assert_eq!(team.members().len(), 1);
    }

    #[test]
    fn member_row_rejects_invalid_role() {
        let row = MemberRow {
            id: Uuid::new_v4(),
            name: "Ana".into(),
            email: "ana@example.com".into(),
            role: "boss".into(),
        };
        assert!(row.to_domain().is_err());
    }
}
