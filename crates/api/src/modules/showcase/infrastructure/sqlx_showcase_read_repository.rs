use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::ports::{
    Page, ShowcaseCard, ShowcaseDetail, ShowcaseFilter, ShowcaseReadRepository,
};
use crate::modules::showcase::domain::{
    IdeaNumber, MediaAltText, MediaAsset, MediaCaption, MediaKind, MediaThumbnailUrl, MediaUrl,
    ReleaseTag, ShowcaseStatus, ShowcaseTrack,
};

/// Predicado único de filtro compartilhado por COUNT e SELECT (evita drift).
const SHOWCASE_FILTER_WHERE: &str = r#"
    ($1::text IS NULL OR e.release = $1)
    AND ($2::text IS NULL OR e.status = $2)
    AND ($3::text IS NULL OR e.track = $3)
"#;

/// Adapter sqlx de leitura pública do Showcase (galeria + detalhe).
#[derive(Clone)]
pub struct ShowcaseReadSqlxRepository {
    pool: PgPool,
}

impl ShowcaseReadSqlxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct ShowcaseCardRow {
    id: Uuid,
    idea_number: i16,
    title: String,
    summary: String,
    status: String,
    release: String,
    track: String,
    demo_link: Option<String>,
    project_ref: Option<Uuid>,
    details_md: String,
    repo_link: Option<String>,
    demo_link_label: Option<String>,
    cover_media_url: Option<String>,
    media_count: i64,
}

impl ShowcaseCardRow {
    fn to_card(&self) -> DomainResult<ShowcaseCard> {
        Ok(ShowcaseCard {
            id: self.id,
            idea_number: IdeaNumber::from_i16(self.idea_number)?,
            title: self.title.clone(),
            summary: self.summary.clone(),
            status: ShowcaseStatus::parse(&self.status)?,
            release: ReleaseTag::parse(&self.release)?,
            track: ShowcaseTrack::parse(&self.track)?,
            demo_link: self.demo_link.clone(),
            project_ref: self.project_ref,
            details_md: self.details_md.clone(),
            repo_link: self.repo_link.clone(),
            demo_link_label: self.demo_link_label.clone(),
            cover_media_url: self.cover_media_url.clone(),
            media_count: u32::try_from(self.media_count)
                .map_err(|_| DomainErrors::single("invalid media count"))?,
        })
    }
}

#[derive(Debug, FromRow)]
struct ShowcaseDetailRow {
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

impl ShowcaseDetailRow {
    fn to_detail(&self, media: Vec<MediaAsset>) -> DomainResult<ShowcaseDetail> {
        Ok(ShowcaseDetail {
            id: self.id,
            idea_number: IdeaNumber::from_i16(self.idea_number)?,
            title: self.title.clone(),
            summary: self.summary.clone(),
            status: ShowcaseStatus::parse(&self.status)?,
            release: ReleaseTag::parse(&self.release)?,
            track: ShowcaseTrack::parse(&self.track)?,
            demo_link: self.demo_link.clone(),
            readme_md: self.readme_md.clone(),
            project_ref: self.project_ref,
            details_md: self.details_md.clone(),
            repo_link: self.repo_link.clone(),
            demo_link_label: self.demo_link_label.clone(),
            media,
        })
    }

    #[cfg(test)]
    fn to_detail_empty(&self) -> DomainResult<ShowcaseDetail> {
        self.to_detail(Vec::new())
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
    tracing::error!(%error, "showcase read error");
    DomainErrors::single("database error")
}

#[async_trait]
impl ShowcaseReadRepository for ShowcaseReadSqlxRepository {
    async fn list(
        &self,
        filter: &ShowcaseFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ShowcaseCard>> {
        let release = filter.release.map(|release| release.as_str().to_string());
        let status = filter.status.map(|status| status.as_str().to_string());
        let track = filter.track.map(|track| track.as_str().to_string());

        let count_sql =
            format!("SELECT COUNT(*) FROM showcase_entries e WHERE {SHOWCASE_FILTER_WHERE}");
        let total: i64 = sqlx::query_scalar(&count_sql)
            .bind(&release)
            .bind(&status)
            .bind(&track)
            .fetch_one(&self.pool)
            .await
            .map_err(db_error)?;

        let limit = per_page as i64;
        let offset = (page.saturating_sub(1) as i64) * limit;

        let list_sql = format!(
            r#"
            SELECT e.id, e.idea_number, e.title, e.summary, e.status, e.release,
                   e.track, e.demo_link, e.project_ref, e.details_md, e.repo_link,
                   e.demo_link_label,
                   (
                       SELECT CASE
                           WHEN photo.url IS NOT NULL THEN photo.url
                           ELSE video.thumbnail_url
                       END
                       FROM (
                           SELECT url
                           FROM showcase_entry_media
                           WHERE idea_number = e.idea_number AND kind = 'Photo'
                           ORDER BY position
                           LIMIT 1
                       ) photo
                       FULL OUTER JOIN (
                           SELECT thumbnail_url
                           FROM showcase_entry_media
                           WHERE idea_number = e.idea_number AND kind = 'Video'
                           ORDER BY position
                           LIMIT 1
                       ) video ON TRUE
                       LIMIT 1
                   ) AS cover_media_url,
                   (
                       SELECT COUNT(*)::bigint
                       FROM showcase_entry_media
                       WHERE idea_number = e.idea_number
                   ) AS media_count
            FROM showcase_entries e
            WHERE {SHOWCASE_FILTER_WHERE}
            ORDER BY e.idea_number
            LIMIT $4 OFFSET $5
            "#
        );
        let rows = sqlx::query_as::<_, ShowcaseCardRow>(&list_sql)
            .bind(&release)
            .bind(&status)
            .bind(&track)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?;

        let items = rows
            .iter()
            .map(ShowcaseCardRow::to_card)
            .collect::<DomainResult<Vec<_>>>()?;

        Ok(Page::new(items, page, per_page, total))
    }

    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseDetail>> {
        let row = sqlx::query_as::<_, ShowcaseDetailRow>(
            r#"
            SELECT e.id, e.idea_number, e.title, e.summary, e.status, e.release,
                   e.track, e.demo_link, e.readme_md, e.project_ref, e.details_md,
                   e.repo_link, e.demo_link_label
            FROM showcase_entries e
            WHERE e.idea_number = $1
            "#,
        )
        .bind(idea_number.as_i16())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };

        let media_rows = sqlx::query_as::<_, ShowcaseMediaRow>(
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

        let media = media_rows
            .iter()
            .map(ShowcaseMediaRow::to_domain)
            .collect::<DomainResult<Vec<_>>>()?;
        row.to_detail(media).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card_row() -> ShowcaseCardRow {
        ShowcaseCardRow {
            id: Uuid::new_v4(),
            idea_number: 2,
            title: "BFF".into(),
            summary: "summary".into(),
            status: "Planned".into(),
            release: "R2".into(),
            track: "Portfolio".into(),
            demo_link: Some("https://demo.example.com".into()),
            project_ref: Some(Uuid::new_v4()),
            details_md: "detalhes".into(),
            repo_link: Some("https://github.com/acme/repo".into()),
            demo_link_label: Some("Ver demo".into()),
            cover_media_url: Some("/media/cover.webp".into()),
            media_count: 2,
        }
    }

    fn detail_row() -> ShowcaseDetailRow {
        ShowcaseDetailRow {
            id: Uuid::new_v4(),
            idea_number: 20,
            title: "Hub".into(),
            summary: "summary".into(),
            status: "Done".into(),
            release: "Mvp".into(),
            track: "Portfolio".into(),
            demo_link: Some("https://demo.example.com".into()),
            readme_md: "# Why".into(),
            project_ref: None,
            details_md: "# Detalhes".into(),
            repo_link: Some("https://github.com/acme/repo".into()),
            demo_link_label: Some("Ver demo".into()),
        }
    }

    #[test]
    fn card_row_maps_to_card() {
        let card = card_row().to_card().unwrap();
        assert_eq!(card.idea_number.as_u8(), 2);
        assert_eq!(card.release, ReleaseTag::R2);
        assert_eq!(card.track, ShowcaseTrack::Portfolio);
        assert!(card.demo_link.is_some());
        assert!(card.project_ref.is_some());
        assert_eq!(card.details_md, "detalhes");
        assert_eq!(
            card.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(card.demo_link_label.as_deref(), Some("Ver demo"));
        assert_eq!(card.cover_media_url.as_deref(), Some("/media/cover.webp"));
        assert_eq!(card.media_count, 2);
    }

    #[test]
    fn card_row_maps_protheus_and_rejects_invalid_values() {
        let mut row = card_row();
        row.idea_number = 21;
        row.track = "Protheus".into();
        row.demo_link = None;
        row.project_ref = None;
        row.cover_media_url = None;
        row.media_count = 0;
        let card = row.to_card().unwrap();
        assert_eq!(card.idea_number.as_u8(), 21);
        assert_eq!(card.track, ShowcaseTrack::Protheus);

        row.status = "Unknown".into();
        assert!(row.to_card().is_err());

        row.status = "Planned".into();
        row.release = "R9".into();
        assert!(row.to_card().is_err());

        row.release = "R2".into();
        row.track = "Unknown".into();
        assert!(row.to_card().is_err());

        row.track = "Portfolio".into();
        row.idea_number = 99;
        assert!(row.to_card().is_err());

        let mut negative_count = card_row();
        negative_count.media_count = -1;
        assert!(negative_count.to_card().is_err());
    }

    #[test]
    fn detail_row_maps_to_detail_with_media() {
        let media = media_row().to_domain().unwrap();
        let detail = detail_row().to_detail(vec![media]).unwrap();
        assert_eq!(detail.idea_number.as_u8(), 20);
        assert_eq!(detail.readme_md, "# Why");
        assert_eq!(detail.details_md, "# Detalhes");
        assert_eq!(
            detail.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(detail.demo_link_label.as_deref(), Some("Ver demo"));
        assert_eq!(detail.status, ShowcaseStatus::Done);
        assert_eq!(detail.track, ShowcaseTrack::Portfolio);
        assert_eq!(detail.media_count(), 1);
        assert_eq!(detail.cover_media_url(), Some("/media/cover.webp"));
    }

    #[test]
    fn detail_row_rejects_invalid_values() {
        let mut row = detail_row();
        row.status = "invalid".into();
        assert!(row.to_detail_empty().is_err());
        row.status = "Planned".into();
        row.release = "invalid".into();
        assert!(row.to_detail_empty().is_err());
        row.release = "Mvp".into();
        row.track = "invalid".into();
        assert!(row.to_detail_empty().is_err());
    }

    fn media_row() -> ShowcaseMediaRow {
        ShowcaseMediaRow {
            id: Uuid::new_v4(),
            position: 0,
            kind: "Photo".into(),
            url: "/media/cover.webp".into(),
            thumbnail_url: None,
            alt_text: "Capa".into(),
            caption: Some("Legenda".into()),
        }
    }

    #[test]
    fn media_row_maps_and_rejects_invalid_data() {
        let asset = media_row().to_domain().unwrap();
        assert_eq!(asset.url().as_str(), "/media/cover.webp");
        assert_eq!(asset.caption().as_str(), "Legenda");

        let mut invalid = media_row();
        invalid.position = -1;
        assert!(invalid.to_domain().is_err());
        invalid.position = 0;
        invalid.kind = "Audio".into();
        assert!(invalid.to_domain().is_err());
        invalid.kind = "Photo".into();
        invalid.url = "http://insecure.example.com/a.webp".into();
        assert!(invalid.to_domain().is_err());
    }
}
