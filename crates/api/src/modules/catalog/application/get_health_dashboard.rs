use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::HealthReadRepository;

use super::dto::HealthDashboardOutDTO;

/// Consulta das agregações do dashboard de saúde (RF-008).
pub struct GetHealthDashboardQuery {
    read: Arc<dyn HealthReadRepository>,
}

impl GetHealthDashboardQuery {
    pub fn new(read: Arc<dyn HealthReadRepository>) -> Self {
        Self { read }
    }

    pub async fn execute(&self) -> DomainResult<HealthDashboardOutDTO> {
        let dashboard = self.read.dashboard().await?;
        Ok(HealthDashboardOutDTO::from_dashboard(&dashboard))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        health_read_repository, FakeHealthReadRepository,
    };
    use crate::modules::catalog::domain::ports::{
        HealthDashboard, StatusTotal, TeamTotal, TechnologyTotal,
    };
    use crate::modules::catalog::domain::ProjectStatus;
    use uuid::Uuid;

    #[tokio::test]
    async fn returns_zeroed_dashboard() {
        let read = Arc::new(FakeHealthReadRepository::new());
        let query = GetHealthDashboardQuery::new(health_read_repository(read));

        let dashboard = query.execute().await.unwrap();
        assert_eq!(dashboard.total_projects, 0);
        assert!(dashboard.by_status.is_empty());
        assert!(dashboard.by_team.is_empty());
        assert!(dashboard.by_technology.is_empty());
    }

    #[tokio::test]
    async fn maps_dashboard_totals() {
        let team = Uuid::new_v4();
        let tech = Uuid::new_v4();
        let dashboard = HealthDashboard {
            total_projects: 4,
            by_status: vec![StatusTotal {
                status: ProjectStatus::InProgress,
                total: 3,
            }],
            by_team: vec![TeamTotal {
                team_id: team,
                total: 2,
            }],
            by_technology: vec![TechnologyTotal {
                tech_id: tech,
                total: 1,
            }],
        };
        let read = Arc::new(FakeHealthReadRepository::with_dashboard(dashboard));
        let query = GetHealthDashboardQuery::new(health_read_repository(read));

        let output = query.execute().await.unwrap();
        assert_eq!(output.total_projects, 4);
        assert_eq!(output.by_status[0].status, "InProgress");
        assert_eq!(output.by_status[0].total, 3);
        assert_eq!(output.by_team[0].team_id, team.to_string());
        assert_eq!(output.by_technology[0].tech_id, tech.to_string());
    }
}
