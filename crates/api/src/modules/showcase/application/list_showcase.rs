use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::ports::{ShowcaseFilter, ShowcaseReadRepository};
use crate::modules::showcase::domain::{IdeaNumber, ReleaseTag, ShowcaseStatus, ShowcaseTrack};

use super::accumulate;
use super::dto::{ListShowcaseParams, ShowcaseEntryOutDTO, ShowcasePageOutDTO};
use super::entry_not_found;

/// Listagem pública paginada/filtrada da vitrine.
pub struct ListShowcaseQuery {
    read: Arc<dyn ShowcaseReadRepository>,
}

impl ListShowcaseQuery {
    pub fn new(read: Arc<dyn ShowcaseReadRepository>) -> Self {
        Self { read }
    }

    pub async fn execute(&self, params: ListShowcaseParams) -> DomainResult<ShowcasePageOutDTO> {
        let mut errors = DomainErrors::new();

        let release = match params
            .release
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(ReleaseTag::parse(raw), &mut errors),
            None => None,
        };
        let status = match params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(ShowcaseStatus::parse(raw), &mut errors),
            None => None,
        };
        let track = match params
            .track
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(ShowcaseTrack::parse(raw), &mut errors),
            None => None,
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let filter = ShowcaseFilter {
            release,
            status,
            track,
        };

        let result = self.read.list(&filter, page, per_page).await?;
        Ok(ShowcasePageOutDTO::from_page(result))
    }
}

/// Detalhe público de uma entrada por `idea_number`.
pub struct GetShowcaseEntryQuery {
    read: Arc<dyn ShowcaseReadRepository>,
}

impl GetShowcaseEntryQuery {
    pub fn new(read: Arc<dyn ShowcaseReadRepository>) -> Self {
        Self { read }
    }

    pub async fn execute(&self, idea_number: IdeaNumber) -> DomainResult<ShowcaseEntryOutDTO> {
        let detail = self
            .read
            .find_by_idea_number(idea_number)
            .await?
            .ok_or_else(entry_not_found)?;
        Ok(ShowcaseEntryOutDTO::from_detail(&detail))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::showcase::application::test_support::{
        read_repository, sample_card, sample_detail, FakeShowcaseReadRepository,
    };

    fn params() -> ListShowcaseParams {
        ListShowcaseParams::default()
    }

    #[tokio::test]
    async fn lists_with_default_pagination() {
        let read = FakeShowcaseReadRepository::with_cards(vec![sample_card(1), sample_card(2)]);
        let query = ListShowcaseQuery::new(read_repository(Arc::new(read)));

        let page = query.execute(params()).await.unwrap();
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert_eq!(page.total, 2);
    }

    #[tokio::test]
    async fn clamps_pagination_bounds() {
        let read = FakeShowcaseReadRepository::with_cards(vec![sample_card(1)]);
        let query = ListShowcaseQuery::new(read_repository(Arc::new(read)));

        let page = query
            .execute(ListShowcaseParams {
                page: Some(0),
                per_page: Some(1000),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 100);
    }

    #[tokio::test]
    async fn forwards_valid_filters() {
        let read = Arc::new(FakeShowcaseReadRepository::new());
        let query = ListShowcaseQuery::new(read_repository(read.clone()));

        query
            .execute(ListShowcaseParams {
                release: Some("MVP".into()),
                status: Some("done".into()),
                track: Some("Protheus".into()),
                ..Default::default()
            })
            .await
            .unwrap();

        let filter = read.last_filter().expect("filter forwarded");
        assert_eq!(filter.release, Some(ReleaseTag::Mvp));
        assert_eq!(filter.status, Some(ShowcaseStatus::Done));
        assert_eq!(filter.track, Some(ShowcaseTrack::Protheus));
    }

    #[tokio::test]
    async fn filters_protheus_and_portfolio_tracks() {
        let read = Arc::new(FakeShowcaseReadRepository::with_cards(vec![
            sample_card(1),
            sample_card(21),
            sample_card(24),
        ]));
        let query = ListShowcaseQuery::new(read_repository(read));

        let protheus = query
            .execute(ListShowcaseParams {
                track: Some("protheus".into()),
                per_page: Some(50),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(protheus.total, 2);
        assert!(protheus.items.iter().all(|card| card.track == "Protheus"));

        let portfolio = query
            .execute(ListShowcaseParams {
                track: Some("PORTFOLIO".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(portfolio.total, 1);
        assert_eq!(portfolio.items[0].track, "Portfolio");
    }

    #[tokio::test]
    async fn accumulates_invalid_filters() {
        let read = FakeShowcaseReadRepository::new();
        let query = ListShowcaseQuery::new(read_repository(Arc::new(read)));

        let errors = query
            .execute(ListShowcaseParams {
                release: Some("R9".into()),
                status: Some("unknown".into()),
                track: Some("unknown".into()),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 3);
    }

    #[tokio::test]
    async fn ignores_blank_filters() {
        let read = FakeShowcaseReadRepository::new();
        let query = ListShowcaseQuery::new(read_repository(Arc::new(read)));

        assert!(query
            .execute(ListShowcaseParams {
                release: Some("  ".into()),
                status: Some("".into()),
                track: Some("   ".into()),
                ..Default::default()
            })
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn gets_detail_by_idea_number_and_rejects_missing() {
        let read = Arc::new(FakeShowcaseReadRepository::new());
        read.insert_detail(sample_detail(4));
        let query = GetShowcaseEntryQuery::new(read_repository(read.clone()));

        let detail = query
            .execute(IdeaNumber::try_new(4).unwrap())
            .await
            .unwrap();
        assert_eq!(detail.idea_number, 4);
        assert_eq!(detail.track, "Portfolio");
        assert!(!detail.readme_md.is_empty());

        read.insert_detail(sample_detail(21));
        let track_detail = query
            .execute(IdeaNumber::try_new(21).unwrap())
            .await
            .unwrap();
        assert_eq!(track_detail.track, "Protheus");

        let errors = query
            .execute(IdeaNumber::try_new(5).unwrap())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "showcase entry not found");
    }
}
