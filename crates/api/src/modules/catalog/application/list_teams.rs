use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TeamReadRepository;

use super::dto::TeamSummaryOutDTO;

/// Listagem de equipes (nome + quantidade de membros).
pub struct ListTeamsQuery {
    read: Arc<dyn TeamReadRepository>,
}

impl ListTeamsQuery {
    pub fn new(read: Arc<dyn TeamReadRepository>) -> Self {
        Self { read }
    }

    pub async fn execute(&self) -> DomainResult<Vec<TeamSummaryOutDTO>> {
        let teams = self.read.list().await?;
        Ok(teams.iter().map(TeamSummaryOutDTO::from_summary).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        sample_team_summary, team_read_repository, FakeTeamReadRepository,
    };

    #[tokio::test]
    async fn lists_teams() {
        let read = Arc::new(FakeTeamReadRepository::with_summaries(vec![
            sample_team_summary("Core", 2),
            sample_team_summary("Platform", 0),
        ]));
        let query = ListTeamsQuery::new(team_read_repository(read));

        let teams = query.execute().await.unwrap();
        assert_eq!(teams.len(), 2);
        assert_eq!(teams[0].member_count, 2);
    }

    #[tokio::test]
    async fn lists_empty() {
        let read = Arc::new(FakeTeamReadRepository::new());
        let query = ListTeamsQuery::new(team_read_repository(read));
        assert!(query.execute().await.unwrap().is_empty());
    }
}
