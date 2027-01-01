use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ProjectId;
use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    DemoLink, DemoLinkLabel, DetailedDescription, IdeaNumber, IdeaSummary, IdeaTitle, MediaAltText,
    MediaAsset, MediaCaption, MediaGallery, MediaKind, MediaThumbnailUrl, MediaUrl, ProjectRef,
    ReadmeMarkdown, ReleaseTag, RepositoryLink, ShowcaseEntry, ShowcaseEntryId, ShowcaseStatus,
    ShowcaseTrack,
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

    async fn load_media_for_idea(&self, idea_number: IdeaNumber) -> DomainResult<MediaGallery> {
        let rows = sqlx::query_as::<_, ShowcaseMediaRow>(
            r#"
            SELECT id, position, kind, url, thumbnail_url, alt_text, caption
            FROM showcase_entry_media
            WHERE idea_number = $1
            ORDER BY position
            "#,
        )
        .bind(idea_number.as_i16())
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;

        let assets = rows
            .iter()
            .map(ShowcaseMediaRow::to_domain)
            .collect::<DomainResult<Vec<_>>>()?;
        Ok(MediaGallery::restore(assets))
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
    details_md: String,
    repo_link: Option<String>,
    demo_link_label: Option<String>,
}

impl ShowcaseEntryRow {
    fn to_domain_with_media(&self, media: MediaGallery) -> DomainResult<ShowcaseEntry> {
        let demo_link = match self.demo_link.as_deref() {
            Some(raw) => Some(DemoLink::try_new(raw)?),
            None => None,
        };
        let repo_link = match self.repo_link.as_deref() {
            Some(raw) => Some(RepositoryLink::try_new(raw)?),
            None => None,
        };
        let demo_link_label = match self.demo_link_label.as_deref() {
            Some(raw) => Some(DemoLinkLabel::try_new(raw)?),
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
            DetailedDescription::try_new(&self.details_md)?,
            repo_link,
            demo_link_label,
            media,
        )
    }

    #[cfg(test)]
    fn to_domain(&self) -> DomainResult<ShowcaseEntry> {
        self.to_domain_with_media(MediaGallery::empty())
    }
}

#[derive(Debug, FromRow)]
struct ShowcaseMediaRow {
    id: Uuid,
    position: i16,
    kind: String,
    url: String,
    thumbnail_url: Option<String>,
    alt_text: String,
    caption: Option<String>,
}

impl ShowcaseMediaRow {
    fn to_domain(&self) -> DomainResult<MediaAsset> {
        let position = u16::try_from(self.position)
            .map_err(|_| DomainErrors::single("invalid media position"))?;
        MediaAsset::restore(
            self.id,
            position,
            MediaKind::parse(&self.kind)?,
            MediaUrl::try_new_with_limit(&self.url, usize::MAX)?,
            MediaThumbnailUrl::try_new_with_limit(self.thumbnail_url.as_deref(), usize::MAX)?,
            MediaAltText::try_new(&self.alt_text)?,
            MediaCaption::try_new(self.caption.as_deref())?,
        )
    }
}

fn db_error(error: sqlx::Error) -> DomainErrors {
    tracing::error!(%error, "showcase persistence error");
    DomainErrors::single("database error")
}

const SELECT_COLUMNS: &str = r#"
    id, idea_number, title, summary, status, release, track, demo_link, readme_md,
    project_ref, details_md, repo_link, demo_link_label
"#;

const INSERT_ENTRY: &str = r#"
    INSERT INTO showcase_entries
        (id, idea_number, title, summary, status, release, track, demo_link, readme_md,
         project_ref, details_md, repo_link, demo_link_label)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
"#;

async fn insert_media(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    idea_number: IdeaNumber,
    entry: &ShowcaseEntry,
) -> DomainResult<()> {
    for asset in entry.media().items() {
        sqlx::query(
            r#"
            INSERT INTO showcase_entry_media
                (id, idea_number, position, kind, url, thumbnail_url, alt_text, caption)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(asset.id())
        .bind(idea_number.as_i16())
        .bind(asset.position() as i16)
        .bind(asset.kind().as_str())
        .bind(asset.url().as_str())
        .bind(asset.thumbnail_url().as_deref())
        .bind(asset.alt_text().as_str())
        .bind(asset.caption().as_option())
        .execute(&mut **tx)
        .await
        .map_err(db_error)?;
    }
    Ok(())
}

#[async_trait]
impl ShowcaseEntryRepository for ShowcaseSqlxRepository {
    async fn save(&self, entry: &ShowcaseEntry) -> DomainResult<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let update_sql = format!(
            r#"{INSERT_ENTRY}
            ON CONFLICT (id) DO UPDATE SET
                title = EXCLUDED.title,
                summary = EXCLUDED.summary,
                status = EXCLUDED.status,
                release = EXCLUDED.release,
                demo_link = EXCLUDED.demo_link,
                readme_md = EXCLUDED.readme_md,
                project_ref = EXCLUDED.project_ref,
                details_md = EXCLUDED.details_md,
                repo_link = EXCLUDED.repo_link,
                demo_link_label = EXCLUDED.demo_link_label,
                updated_at = now()
            "#
        );
        sqlx::query(&update_sql)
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
            .bind(entry.details_md().as_str())
            .bind(entry.repo_link().map(RepositoryLink::as_str))
            .bind(entry.demo_link_label().map(DemoLinkLabel::as_str))
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;

        sqlx::query("DELETE FROM showcase_entry_media WHERE idea_number = $1")
            .bind(entry.idea_number().as_i16())
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        insert_media(&mut tx, entry.idea_number(), entry).await?;
        tx.commit().await.map_err(db_error)
    }

    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<ShowcaseEntry>> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM showcase_entries WHERE id = $1");
        let row = sqlx::query_as::<_, ShowcaseEntryRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?;
        match row {
            Some(row) => {
                let idea_number = IdeaNumber::from_i16(row.idea_number)?;
                let media = self.load_media_for_idea(idea_number).await?;
                Ok(Some(row.to_domain_with_media(media)?))
            }
            None => Ok(None),
        }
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
        match row {
            Some(row) => {
                let media = self.load_media_for_idea(idea_number).await?;
                Ok(Some(row.to_domain_with_media(media)?))
            }
            None => Ok(None),
        }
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
        let seed_sql = format!(
            r#"{INSERT_ENTRY}
            ON CONFLICT (idea_number) DO UPDATE SET
                title = EXCLUDED.title,
                summary = EXCLUDED.summary,
                release = EXCLUDED.release,
                updated_at = now()
            "#
        );
        for entry in entries {
            sqlx::query(&seed_sql)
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
                .bind(entry.details_md().as_str())
                .bind(entry.repo_link().map(RepositoryLink::as_str))
                .bind(entry.demo_link_label().map(DemoLinkLabel::as_str))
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
            details_md: String::new(),
            repo_link: None,
            demo_link_label: None,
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
        assert!(entry.details_md().is_empty());
        assert!(entry.repo_link().is_none());
        assert!(entry.demo_link_label().is_none());
    }

    #[test]
    fn row_maps_links_readme_and_rich_fields() {
        let mut row = row("Done");
        row.demo_link = Some("https://demo.example.com".into());
        row.readme_md = "# Why".into();
        row.project_ref = Some(Uuid::new_v4());
        row.details_md = "# Detalhes".into();
        row.repo_link = Some("https://github.com/acme/repo".into());
        row.demo_link_label = Some("Ver demo".into());
        let entry = row.to_domain().unwrap();
        assert_eq!(
            entry.demo_link().unwrap().as_str(),
            "https://demo.example.com"
        );
        assert_eq!(entry.readme_md().as_str(), "# Why");
        assert_eq!(entry.details_md().as_str(), "# Detalhes");
        assert_eq!(
            entry.repo_link().unwrap().as_str(),
            "https://github.com/acme/repo"
        );
        assert_eq!(entry.demo_link_label().unwrap().as_str(), "Ver demo");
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

    #[test]
    fn media_row_maps_and_rejects_invalid_position_or_url() {
        let row = ShowcaseMediaRow {
            id: Uuid::new_v4(),
            position: 0,
            kind: "Video".into(),
            url: "https://cdn.example.com/v.mp4".into(),
            thumbnail_url: Some("https://cdn.example.com/poster.webp".into()),
            alt_text: "Vídeo".into(),
            caption: None,
        };
        let asset = row.to_domain().unwrap();
        assert_eq!(asset.kind(), MediaKind::Video);
        assert_eq!(asset.position(), 0);

        let mut invalid = ShowcaseMediaRow {
            id: Uuid::new_v4(),
            position: -1,
            kind: "Photo".into(),
            url: "/a.webp".into(),
            thumbnail_url: None,
            alt_text: "Foto".into(),
            caption: None,
        };
        assert!(invalid.to_domain().is_err());
        invalid.position = 0;
        invalid.kind = "Audio".into();
        assert!(invalid.to_domain().is_err());
        invalid.kind = "Photo".into();
        invalid.url = "//evil".into();
        assert!(invalid.to_domain().is_err());
    }
}
