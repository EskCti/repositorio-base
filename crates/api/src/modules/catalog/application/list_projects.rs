use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::{ProjectFilter, ProjectReadRepository};
use crate::modules::catalog::domain::{ProjectStatus, TeamId, TechId};

use super::accumulate;
use super::dto::{ListProjectsParams, ProjectPageOutDTO};

/// Listagem paginada/filtrada de projetos (RF-007).
pub struct ListProjectsQuery {
    read: Arc<dyn ProjectReadRepository>,
}

impl ListProjectsQuery {
    pub fn new(read: Arc<dyn ProjectReadRepository>) -> Self {
        Self { read }
    }

    pub async fn execute(&self, params: ListProjectsParams) -> DomainResult<ProjectPageOutDTO> {
        let mut errors = DomainErrors::new();

        let status = match params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(ProjectStatus::parse(raw), &mut errors),
            None => None,
        };
        let team_id = match params
            .team
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(TeamId::parse(raw), &mut errors),
            None => None,
        };
        let tech_id = match params
            .tech
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(TechId::parse(raw), &mut errors),
            None => None,
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
        let filter = ProjectFilter {
            status,
            team_id,
            tech_id,
        };

        let result = self.read.list(&filter, page, per_page).await?;
        Ok(ProjectPageOutDTO::from_page(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        project_read_repository, sample_project_summary, FakeProjectReadRepository,
    };

    fn params() -> ListProjectsParams {
        ListProjectsParams {
            status: None,
            team: None,
            tech: None,
            page: None,
            per_page: None,
        }
    }

    #[tokio::test]
    async fn lists_with_default_pagination() {
        let read = FakeProjectReadRepository::with_summaries(vec![
            sample_project_summary("Alpha"),
            sample_project_summary("Beta"),
        ]);
        let query = ListProjectsQuery::new(project_read_repository(Arc::new(read)));

        let page = query.execute(params()).await.unwrap();
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert_eq!(page.total, 2);
    }

    #[tokio::test]
    async fn clamps_pagination_bounds() {
        let read = FakeProjectReadRepository::with_summaries(vec![sample_project_summary("Alpha")]);
        let query = ListProjectsQuery::new(project_read_repository(Arc::new(read)));

        let mut input = params();
        input.page = Some(0);
        input.per_page = Some(1000);
        let page = query.execute(input).await.unwrap();
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 100);
    }

    #[tokio::test]
    async fn accepts_valid_filters_and_forwards_them() {
        let read = Arc::new(FakeProjectReadRepository::new());
        let query = ListProjectsQuery::new(project_read_repository(read.clone()));

        let mut input = params();
        input.status = Some("in_progress".into());
        input.team = Some(uuid::Uuid::new_v4().to_string());
        input.tech = Some(uuid::Uuid::new_v4().to_string());
        query.execute(input).await.unwrap();

        let filter = read.last_filter().expect("filter forwarded");
        assert_eq!(
            filter.status,
            Some(crate::modules::catalog::domain::ProjectStatus::InProgress)
        );
        assert!(filter.team_id.is_some());
        assert!(filter.tech_id.is_some());
    }

    #[tokio::test]
    async fn accumulates_invalid_filters() {
        let read = FakeProjectReadRepository::new();
        let query = ListProjectsQuery::new(project_read_repository(Arc::new(read)));

        let mut input = params();
        input.status = Some("unknown".into());
        input.team = Some("bad".into());
        input.tech = Some("bad".into());
        let errors = query.execute(input).await.unwrap_err();
        assert_eq!(errors.as_slice().len(), 3);
    }

    #[tokio::test]
    async fn empty_filters_are_ignored() {
        let read = FakeProjectReadRepository::new();
        let query = ListProjectsQuery::new(project_read_repository(Arc::new(read)));

        let mut input = params();
        input.status = Some("  ".into());
        input.team = Some("".into());
        assert!(query.execute(input).await.is_ok());
    }
}
