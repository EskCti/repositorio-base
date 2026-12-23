use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::DomainResult;
use sqlx::PgPool;

use crate::modules::catalog::domain::ports::{
    HealthReadRepository, ProjectFilter, ProjectReadRepository,
};
use crate::modules::catalog::domain::ProjectStatus;
use crate::modules::catalog::infrastructure::{HealthSqlxRepository, ProjectReadSqlxRepository};
use crate::modules::pdf::domain::ports::{
    PortfolioProject, PortfolioReportSource, PortfolioSnapshot, StatusCount,
};

/// Adapter que monta o snapshot do portfólio reutilizando as portas de leitura
/// publicadas pelo Catalog (sem acessar tabelas diretamente).
pub struct CatalogPortfolioSource {
    health: Arc<dyn HealthReadRepository>,
    projects: Arc<dyn ProjectReadRepository>,
}

impl CatalogPortfolioSource {
    pub fn new(
        health: Arc<dyn HealthReadRepository>,
        projects: Arc<dyn ProjectReadRepository>,
    ) -> Self {
        Self { health, projects }
    }

    pub fn from_pool(pool: PgPool) -> Self {
        Self::new(
            Arc::new(HealthSqlxRepository::new(pool.clone())),
            Arc::new(ProjectReadSqlxRepository::new(pool)),
        )
    }
}

const PAGE_SIZE: u32 = 100;

#[async_trait]
impl PortfolioReportSource for CatalogPortfolioSource {
    async fn fetch(&self, status: Option<&str>, limit: usize) -> DomainResult<PortfolioSnapshot> {
        let status_filter = match status {
            Some(raw) => Some(ProjectStatus::parse(raw)?),
            None => None,
        };
        let dashboard = self.health.dashboard().await?;
        let filter = ProjectFilter {
            status: status_filter,
            team_id: None,
            tech_id: None,
        };

        let mut projects = Vec::new();
        let mut filtered_total = 0i64;
        let mut page = 1u32;
        loop {
            let result = self.projects.list(&filter, page, PAGE_SIZE).await?;
            if page == 1 {
                filtered_total = result.total;
            }
            let items_empty = result.items.is_empty();
            for summary in result.items {
                if projects.len() >= limit {
                    break;
                }
                projects.push(PortfolioProject {
                    name: summary.name,
                    status: summary.status.as_str().to_string(),
                    start: summary.start,
                    end: summary.end,
                    team_count: summary.team_ids.len(),
                    tech_count: summary.tech_ids.len(),
                });
            }
            if projects.len() >= limit || items_empty {
                break;
            }
            let fetched = i64::from(page) * i64::from(PAGE_SIZE);
            if fetched >= result.total {
                break;
            }
            page += 1;
        }

        Ok(PortfolioSnapshot {
            total_projects: dashboard.total_projects,
            status_counts: dashboard
                .by_status
                .into_iter()
                .map(|entry| StatusCount {
                    status: entry.status.as_str().to_string(),
                    total: entry.total,
                })
                .collect(),
            projects,
            filtered_total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::domain::ports::{
        HealthDashboard, Page, ProjectSummary, StatusTotal,
    };
    use async_trait::async_trait;
    use chrono::NaiveDate;
    use shared_kernel::DomainErrors;
    use uuid::Uuid;

    use crate::modules::pdf::domain::ports::PortfolioReportSource;

    struct FakeHealth {
        result: Result<HealthDashboard, DomainErrors>,
    }

    #[async_trait]
    impl HealthReadRepository for FakeHealth {
        async fn dashboard(&self) -> DomainResult<HealthDashboard> {
            self.result.clone()
        }
    }

    struct FakeProjects {
        all: Vec<ProjectSummary>,
        last_filter: std::sync::Mutex<Option<ProjectFilter>>,
        last_pages: std::sync::Mutex<Vec<u32>>,
        fail: bool,
    }

    impl FakeProjects {
        fn new(count: usize) -> Self {
            let all = (0..count)
                .map(|index| ProjectSummary {
                    id: Uuid::new_v4(),
                    name: format!("Projeto {index:03}"),
                    status: ProjectStatus::Completed,
                    start: Some(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
                    end: None,
                    owner_id: Uuid::nil(),
                    team_ids: vec![Uuid::nil(), Uuid::nil()],
                    tech_ids: vec![Uuid::nil()],
                })
                .collect();
            Self {
                all,
                last_filter: std::sync::Mutex::new(None),
                last_pages: std::sync::Mutex::new(Vec::new()),
                fail: false,
            }
        }
    }

    #[async_trait]
    impl ProjectReadRepository for FakeProjects {
        async fn list(
            &self,
            filter: &ProjectFilter,
            page: u32,
            per_page: u32,
        ) -> DomainResult<Page<ProjectSummary>> {
            *self.last_filter.lock().unwrap() = Some(filter.clone());
            self.last_pages.lock().unwrap().push(page);
            if self.fail {
                return Err(DomainErrors::single("database error"));
            }
            let filtered: Vec<ProjectSummary> = self
                .all
                .iter()
                .filter(|project| {
                    filter
                        .status
                        .map(|status| project.status == status)
                        .unwrap_or(true)
                })
                .cloned()
                .collect();
            let total = filtered.len() as i64;
            let offset = ((page.saturating_sub(1)) * per_page) as usize;
            let items = filtered
                .into_iter()
                .skip(offset)
                .take(per_page as usize)
                .collect();
            Ok(Page::new(items, page, per_page, total))
        }
    }

    fn dashboard() -> HealthDashboard {
        HealthDashboard {
            total_projects: 150,
            by_status: vec![
                StatusTotal {
                    status: ProjectStatus::Completed,
                    total: 120,
                },
                StatusTotal {
                    status: ProjectStatus::InProgress,
                    total: 30,
                },
            ],
            by_team: vec![],
            by_technology: vec![],
        }
    }

    fn source(projects: Arc<FakeProjects>, fail_health: bool) -> CatalogPortfolioSource {
        let health = FakeHealth {
            result: if fail_health {
                Err(DomainErrors::single("database error"))
            } else {
                Ok(dashboard())
            },
        };
        CatalogPortfolioSource::new(Arc::new(health), projects)
    }

    #[tokio::test]
    async fn maps_dashboard_and_projects() {
        let projects = Arc::new(FakeProjects::new(2));
        let snapshot = source(projects.clone(), false)
            .fetch(None, 10)
            .await
            .unwrap();
        assert_eq!(snapshot.total_projects, 150);
        assert_eq!(
            snapshot.status_counts,
            vec![
                StatusCount {
                    status: "Completed".into(),
                    total: 120
                },
                StatusCount {
                    status: "InProgress".into(),
                    total: 30
                }
            ]
        );
        assert_eq!(snapshot.projects.len(), 2);
        assert_eq!(snapshot.projects[0].name, "Projeto 000");
        assert_eq!(snapshot.projects[0].status, "Completed");
        assert_eq!(snapshot.projects[0].team_count, 2);
        assert_eq!(snapshot.projects[0].tech_count, 1);
        assert_eq!(snapshot.filtered_total, 2);
        assert_eq!(*projects.last_pages.lock().unwrap(), vec![1]);
        assert!(projects
            .last_filter
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .status
            .is_none());
    }

    #[tokio::test]
    async fn paginates_until_limit_and_tracks_filtered_total() {
        let projects = Arc::new(FakeProjects::new(150));
        let snapshot = source(projects.clone(), false)
            .fetch(None, 120)
            .await
            .unwrap();
        assert_eq!(snapshot.projects.len(), 120);
        assert_eq!(snapshot.filtered_total, 150);
        assert_eq!(*projects.last_pages.lock().unwrap(), vec![1, 2]);
    }

    #[tokio::test]
    async fn stops_when_all_filtered_items_fit_in_first_page() {
        let projects = Arc::new(FakeProjects::new(5));
        let snapshot = source(projects.clone(), false)
            .fetch(None, 1000)
            .await
            .unwrap();
        assert_eq!(snapshot.projects.len(), 5);
        assert_eq!(*projects.last_pages.lock().unwrap(), vec![1]);
    }

    #[tokio::test]
    async fn forwards_status_filter_and_validates_status() {
        let projects = Arc::new(FakeProjects::new(3));
        let source = source(projects.clone(), false);
        source.fetch(Some("Completed"), 10).await.unwrap();
        assert_eq!(
            projects
                .last_filter
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .status,
            Some(ProjectStatus::Completed)
        );

        let errors = source.fetch(Some("Unknown"), 10).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "invalid project status");
    }

    #[tokio::test]
    async fn propagates_database_errors_from_health_and_projects() {
        let projects = Arc::new(FakeProjects::new(1));
        let health_error = source(projects.clone(), true)
            .fetch(None, 10)
            .await
            .unwrap_err();
        assert_eq!(health_error.as_slice()[0].message(), "database error");

        let failing = Arc::new(FakeProjects {
            fail: true,
            ..FakeProjects::new(1)
        });
        let project_error = source(failing, false).fetch(None, 10).await.unwrap_err();
        assert_eq!(project_error.as_slice()[0].message(), "database error");
    }

    #[tokio::test]
    async fn from_pool_builds_source_with_sqlx_adapters() {
        let pool =
            PgPool::connect_lazy("postgres://postgres:postgres@localhost:5432/portfolio_base")
                .expect("lazy pool");
        let _source = CatalogPortfolioSource::from_pool(pool);
    }
}
