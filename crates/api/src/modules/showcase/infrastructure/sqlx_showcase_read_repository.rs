use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::ports::{
    Page, ShowcaseCard, ShowcaseDetail, ShowcaseFilter, ShowcaseReadRepository,
};
use crate::modules::showcase::domain::{IdeaNumber, ReleaseTag, ShowcaseStatus, ShowcaseTrack};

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
}

impl ShowcaseDetailRow {
    fn to_detail(&self) -> DomainResult<ShowcaseDetail> {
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
        })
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
                   e.track, e.demo_link, e.project_ref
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
                   e.track, e.demo_link, e.readme_md, e.project_ref
            FROM showcase_entries e
            WHERE e.idea_number = $1
            "#,
        )
        .bind(idea_number.as_i16())
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        row.map(|row| row.to_detail()).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_row_maps_to_card() {
        let row = ShowcaseCardRow {
            id: Uuid::new_v4(),
            idea_number: 2,
            title: "BFF".into(),
            summary: "summary".into(),
            status: "Planned".into(),
            release: "R2".into(),
            track: "Portfolio".into(),
            demo_link: Some("https://demo.example.com".into()),
            project_ref: Some(Uuid::new_v4()),
        };
        let card = row.to_card().unwrap();
        assert_eq!(card.idea_number.as_u8(), 2);
        assert_eq!(card.release, ReleaseTag::R2);
        assert_eq!(card.track, ShowcaseTrack::Portfolio);
        assert!(card.demo_link.is_some());
        assert!(card.project_ref.is_some());
    }

    #[test]
    fn card_row_maps_protheus_and_rejects_invalid_values() {
        let mut row = ShowcaseCardRow {
            id: Uuid::new_v4(),
            idea_number: 21,
            title: "API REST TLPP".into(),
            summary: String::new(),
            status: "Planned".into(),
            release: "R2".into(),
            track: "Protheus".into(),
            demo_link: None,
            project_ref: None,
        };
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
    }

    #[test]
    fn detail_row_maps_to_detail() {
        let row = ShowcaseDetailRow {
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
        };
        let detail = row.to_detail().unwrap();
        assert_eq!(detail.idea_number.as_u8(), 20);
        assert_eq!(detail.readme_md, "# Why");
        assert_eq!(detail.status, ShowcaseStatus::Done);
        assert_eq!(detail.track, ShowcaseTrack::Portfolio);
    }

    #[test]
    fn detail_row_rejects_invalid_values() {
        let mut row = ShowcaseDetailRow {
            id: Uuid::new_v4(),
            idea_number: 20,
            title: "Hub".into(),
            summary: String::new(),
            status: "Done".into(),
            release: "Mvp".into(),
            track: "Portfolio".into(),
            demo_link: None,
            readme_md: "# Why".into(),
            project_ref: None,
        };
        row.status = "invalid".into();
        assert!(row.to_detail().is_err());
        row.status = "Planned".into();
        row.release = "invalid".into();
        assert!(row.to_detail().is_err());
        row.release = "Mvp".into();
        row.track = "invalid".into();
        assert!(row.to_detail().is_err());
    }
}
