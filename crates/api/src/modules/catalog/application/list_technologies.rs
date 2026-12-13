use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::modules::catalog::domain::ports::TechnologyRepository;

use super::dto::TechnologyOutDTO;

/// Lista o catálogo global de tecnologias.
pub struct ListTechnologiesUseCase {
    technologies: Arc<dyn TechnologyRepository>,
}

impl ListTechnologiesUseCase {
    pub fn new(technologies: Arc<dyn TechnologyRepository>) -> Self {
        Self { technologies }
    }

    pub async fn execute(&self) -> DomainResult<Vec<TechnologyOutDTO>> {
        let technologies = self.technologies.list().await?;
        Ok(technologies
            .iter()
            .map(TechnologyOutDTO::from_technology)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        sample_technology, technology_repository, FakeTechnologyRepository,
    };

    #[tokio::test]
    async fn lists_technologies() {
        let repo = FakeTechnologyRepository::new();
        repo.insert(sample_technology("rust"));
        repo.insert(sample_technology("go"));
        let use_case = ListTechnologiesUseCase::new(technology_repository(Arc::new(repo)));

        let items = use_case.execute().await.unwrap();
        assert_eq!(items.len(), 2);
    }

    #[tokio::test]
    async fn returns_empty_when_catalog_is_empty() {
        let repo = Arc::new(FakeTechnologyRepository::new());
        let use_case = ListTechnologiesUseCase::new(technology_repository(repo));
        assert!(use_case.execute().await.unwrap().is_empty());
    }
}
