use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::flags::domain::ports::FeatureFlagRepository;
use crate::modules::flags::domain::FlagId;

use super::dto::FeatureFlagOutDTO;
use super::flag_not_found;

/// Consulta o detalhe de uma feature flag.
pub struct GetFlagUseCase {
    flags: Arc<dyn FeatureFlagRepository>,
}

impl GetFlagUseCase {
    pub fn new(flags: Arc<dyn FeatureFlagRepository>) -> Self {
        Self { flags }
    }

    pub async fn execute(&self, flag_id: FlagId) -> DomainResult<FeatureFlagOutDTO> {
        let flag = self
            .flags
            .find_by_id(&flag_id)
            .await?
            .ok_or_else(flag_not_found)?;
        Ok(FeatureFlagOutDTO::from_flag(&flag))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::modules::flags::application::test_support::{
        flags_repository, sample_flag, FakeFeatureFlagRepository,
    };

    #[tokio::test]
    async fn returns_flag_or_not_found() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        let flag = sample_flag("production", "checkout-v2");
        let id = *flag.id();
        repo.insert(flag);
        let use_case = GetFlagUseCase::new(flags_repository(repo.clone()));

        let output = use_case.execute(id).await.unwrap();
        assert_eq!(output.id, id.to_string());
        assert_eq!(output.key, "checkout-v2");
        assert_eq!(output.status, "active");

        let errors = use_case.execute(FlagId::new_v4()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "flag not found");
    }

    #[tokio::test]
    async fn propagates_database_errors() {
        let repo = Arc::new(FakeFeatureFlagRepository::new());
        repo.fail_find();
        let use_case = GetFlagUseCase::new(flags_repository(repo));
        let errors = use_case.execute(FlagId::new_v4()).await.unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "database error");
    }
}
