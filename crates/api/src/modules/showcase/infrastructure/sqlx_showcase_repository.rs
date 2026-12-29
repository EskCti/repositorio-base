use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ProjectId;
use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    DemoLink, IdeaNumber, IdeaSummary, IdeaTitle, ProjectRef, ReadmeMarkdown, ReleaseTag,
    ShowcaseEntry, ShowcaseEntryId, ShowcaseStatus, ShowcaseTrack,
};

/// Adapter sqlx do aggregate `ShowcaseEntry`.
#[derive(Clone)]
pub struct ShowcaseSqlxRepository {
    pool: PgPool,
}

impl ShowcaseSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct ShowcaseEntryRow {
    id: Uuid,
    idea_number: i16,
    title: String,
    summary: String,
    status: String,
    release: String,
    track: String,
    demo_link: Option<String>,
    readme_md: String,
    project_ref: Option<Uuid>,
}

impl ShowcaseEntryRow {
    fn to_domain(&self) -> DomainResult<ShowcaseEntry> {
        let demo_link = match self.demo_link.as_deref() {
            Some(raw) => Some(DemoLink::try_new(raw)?),
            None => None,
        };
        let project_ref = match self.project_ref {
            Some(id) => ProjectRef::new(ProjectId::new(id)),
            None => ProjectRef::none(),
        };
        ShowcaseEntry::restore(
            ShowcaseEntryId::new(self.id),
            IdeaNumber::from_i16(self.idea_number)?,
            IdeaTitle::try_new(&self.title)?,
            IdeaSummary::try_new(&self.summary)?,
            ShowcaseStatus::parse(&self.status)?,
            ReleaseTag::parse(&self.release)?,
            ShowcaseTrack::parse(&self.track)?,
            demo_link,
            ReadmeMarkdown::try_new(&self.readme_md)?,
            project_ref,
        )
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "showcase persistence error");
    DomainErrors::single("database error")
}

const SELECT_COLUMNS: &str = r#"
    id, idea_number, title, summary, status, release, track, demo_link, readme_md, project_ref
"#;

#[async_trait]
impl ShowcaseEntryRepository for ShowcaseSqlxRepository {
    async fn save(&self, entry: &ShowcaseEntry) -> DomainResult<()> {
        sqlx::query(
            r#"
            INSERT INTO showcase_entries
                (id, idea_number, title, summary, status, release, track, demo_link, readme_md, project_ref)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (id) DO UPDATE SET
                title = EXCLUDED.title,
                summary = EXCLUDED.summary,
                status = EXCLUDED.status,
                release = EXCLUDED.release,
                demo_link = EXCLUDED.demo_link,
                readme_md = EXCLUDED.readme_md,
                project_ref = EXCLUDED.project_ref,
                updated_at = now()
            "#,
        )
        .bind(*entry.id().as_uuid())
        .bind(entry.idea_number().as_i16())
        .bind(entry.title().as_str())
        .bind(entry.summary().as_str())
        .bind(entry.status().as_str())
        .bind(entry.release().as_str())
        .bind(entry.track().as_str())
        .bind(entry.demo_link().map(|link| link.as_str()))
        .bind(entry.readme_md().as_str())
        .bind(entry.project_ref().project_id().map(|id| *id.as_uuid()))
        .execute(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<ShowcaseEntry>> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM showcase_entries WHERE id = $1");
        let row = sqlx::query_as::<_, ShowcaseEntryRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseEntry>> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM showcase_entries WHERE idea_number = $1");
        let row = sqlx::query_as::<_, ShowcaseEntryRow>(&sql)
            .bind(idea_number.as_i16())
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        row.map(|row| row.to_domain()).transpose()
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM showcase_entries WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }

    async fn bulk_upsert_seed(&self, entries: &[ShowcaseEntry]) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        for entry in entries {
            sqlx::query(
                r#"
                INSERT INTO showcase_entries
                    (id, idea_number, title, summary, status, release, track, demo_link, readme_md, project_ref)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                ON CONFLICT (idea_number) DO UPDATE SET
                    title = EXCLUDED.title,
                    summary = EXCLUDED.summary,
                    release = EXCLUDED.release,
                    updated_at = now()
                "#,
            )
            .bind(*entry.id().as_uuid())
            .bind(entry.idea_number().as_i16())
            .bind(entry.title().as_str())
            .bind(entry.summary().as_str())
            .bind(entry.status().as_str())
            .bind(entry.release().as_str())
            .bind(entry.track().as_str())
            .bind(entry.demo_link().map(|link| link.as_str()))
            .bind(entry.readme_md().as_str())
            .bind(entry.project_ref().project_id().map(|id| *id.as_uuid()))
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(status: &str) -> ShowcaseEntryRow {
        ShowcaseEntryRow {
            id: Uuid::new_v4(),
            idea_number: 1,
            title: "API Gateway".into(),
            summary: "summary".into(),
            status: status.into(),
            release: "R1".into(),
            track: "Portfolio".into(),
            demo_link: None,
            readme_md: String::new(),
            project_ref: None,
        }
    }

    #[test]
    fn row_maps_to_domain() {
        let entry = row("InProgress").to_domain().unwrap();
        assert_eq!(entry.idea_number().as_u8(), 1);
        assert_eq!(entry.title().as_str(), "API Gateway");
        assert_eq!(entry.status(), ShowcaseStatus::InProgress);
        assert_eq!(entry.release(), ReleaseTag::R1);
        assert_eq!(entry.track(), ShowcaseTrack::Portfolio);
        assert!(entry.project_ref().is_none());
    }

    #[test]
    fn row_maps_links_and_readme() {
        let mut row = row("Done");
        row.demo_link = Some("https://demo.example.com".into());
        row.readme_md = "# Why".into();
        row.project_ref = Some(Uuid::new_v4());
        let entry = row.to_domain().unwrap();
        assert_eq!(
            entry.demo_link().unwrap().as_str(),
            "https://demo.example.com"
        );
        assert_eq!(entry.readme_md().as_str(), "# Why");
        assert!(entry.project_ref().is_some());
    }

    #[test]
    fn row_rejects_invalid_values_and_done_without_requirements() {
        assert!(row("Unknown").to_domain().is_err());

        let mut invalid_release = row("Planned");
        invalid_release.release = "R9".into();
        assert!(invalid_release.to_domain().is_err());

        assert!(row("Done").to_domain().is_err());

        let mut invalid_track = row("Planned");
        invalid_track.track = "Unknown".into();
        assert!(invalid_track.to_domain().is_err());

        let mut mismatched_track = row("Planned");
        mismatched_track.idea_number = 21;
        assert!(mismatched_track.to_domain().is_err());

        let mut out_of_range = row("Planned");
        out_of_range.idea_number = 25;
        assert!(out_of_range.to_domain().is_err());

        let mut protheus = row("Planned");
        protheus.idea_number = 21;
        protheus.track = "Protheus".into();
        protheus.release = "R2".into();
        assert_eq!(
            protheus.to_domain().unwrap().track(),
            ShowcaseTrack::Protheus
        );
    }
}
