use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::TechnologyRepository;
use crate::modules::catalog::domain::{TechCategory, TechId, TechTag, Technology};

use super::dto::{TechnologyInDTO, TechnologyOutDTO};
use super::{accumulate, technology_already_exists};

/// Criação de tecnologia com tag normalizada e unicidade global (DEC-016).
pub struct CreateTechnologyUseCase {
    technologies: Arc<dyn TechnologyRepository>,
}

impl CreateTechnologyUseCase {
    pub fn new(technologies: Arc<dyn TechnologyRepository>) -> Self {
        Self { technologies }
    }

    pub async fn execute(&self, input: TechnologyInDTO) -> DomainResult<TechnologyOutDTO> {
        let mut errors = DomainErrors::new();

        let tag = accumulate(TechTag::try_new(&input.tag), &mut errors);
        let category = match input.category.as_deref() {
            Some(raw) => accumulate(TechCategory::parse(raw), &mut errors),
            None => None,
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        let tag = tag.ok_or_else(|| DomainErrors::single("unexpected validation gap"))?;

        if self.technologies.find_by_tag(&tag).await?.is_some() {
            return Err(technology_already_exists());
        }

        let technology = Technology::create(TechId::new_v4(), tag, category);
        self.technologies.save(&technology).await?;
        Ok(TechnologyOutDTO::from_technology(&technology))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::application::test_support::{
        sample_technology, technology_repository, FakeTechnologyRepository,
    };

    #[tokio::test]
    async fn creates_technology_with_normalized_tag() {
        let repo = Arc::new(FakeTechnologyRepository::new());
        let use_case = CreateTechnologyUseCase::new(technology_repository(repo.clone()));

        let output = use_case
            .execute(TechnologyInDTO {
                tag: "  Rust  ".into(),
                category: Some("language".into()),
            })
            .await
            .unwrap();
        assert_eq!(output.tag, "rust");
        assert_eq!(output.category.as_deref(), Some("Language"));
        assert_eq!(repo.count(), 1);
    }

    #[tokio::test]
    async fn rejects_duplicate_by_normalized_tag() {
        let repo = Arc::new(FakeTechnologyRepository::with_technology(
            sample_technology("rust"),
        ));
        let use_case = CreateTechnologyUseCase::new(technology_repository(repo));

        let errors = use_case
            .execute(TechnologyInDTO {
                tag: "  RUST ".into(),
                category: None,
            })
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "technology already exists");
    }

    #[tokio::test]
    async fn accumulates_tag_and_category_errors() {
        let repo = Arc::new(FakeTechnologyRepository::new());
        let use_case = CreateTechnologyUseCase::new(technology_repository(repo));

        let errors = use_case
            .execute(TechnologyInDTO {
                tag: "   ".into(),
                category: Some("scripting".into()),
            })
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[tokio::test]
    async fn allows_absent_category() {
        let repo = Arc::new(FakeTechnologyRepository::new());
        let use_case = CreateTechnologyUseCase::new(technology_repository(repo));
        let output = use_case
            .execute(TechnologyInDTO {
                tag: "kafka".into(),
                category: None,
            })
            .await
            .unwrap();
        assert!(output.category.is_none());
    }
}
