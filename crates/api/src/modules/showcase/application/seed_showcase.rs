use std::sync::Arc;

use serde::Deserialize;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    IdeaNumber, IdeaSummary, IdeaTitle, ReleaseTag, ShowcaseEntry, ShowcaseEntryId,
};

use super::accumulate;

/// Dataset versionado das 20 ideias (`seed/ideas.json`).
pub const DEFAULT_SEED_JSON: &str = include_str!("../../../../../../seed/ideas.json");

#[derive(Debug, Deserialize)]
struct SeedEntryInput {
    idea_number: i64,
    title: String,
    summary: String,
    release: String,
}

/// Seed idempotente das 20 ideias (upsert por `idea_number`).
pub struct SeedShowcaseUseCase {
    entries: Arc<dyn ShowcaseEntryRepository>,
}

impl SeedShowcaseUseCase {
    pub fn new(entries: Arc<dyn ShowcaseEntryRepository>) -> Self {
        Self { entries }
    }

    /// Executa o seed embutido do repositório.
    pub async fn execute(&self) -> DomainResult<usize> {
        self.execute_dataset(DEFAULT_SEED_JSON).await
    }

    /// Valida o dataset informado e faz upsert idempotente.
    pub async fn execute_dataset(&self, raw: &str) -> DomainResult<usize> {
        let entries = parse_seed_dataset(raw)?;
        self.entries.bulk_upsert_seed(&entries).await?;
        Ok(entries.len())
    }
}

fn parse_seed_dataset(raw: &str) -> DomainResult<Vec<ShowcaseEntry>> {
    let inputs: Vec<SeedEntryInput> = serde_json::from_str(raw)
        .map_err(|error| DomainErrors::single(format!("invalid seed dataset: {error}")))?;

    let mut errors = DomainErrors::new();
    if inputs.len() != 20 {
        errors.add(shared_kernel::DomainError::validation(
            "seed dataset must contain exactly 20 ideas",
        ));
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut entries = Vec::with_capacity(inputs.len());

    for input in inputs {
        let idea_number = if (1..=20).contains(&input.idea_number) {
            let value = input.idea_number as u8;
            if !seen.insert(value) {
                errors.add(shared_kernel::DomainError::validation(format!(
                    "duplicate idea number {value}"
                )));
            }
            accumulate(IdeaNumber::try_new(value), &mut errors)
        } else {
            errors.add(shared_kernel::DomainError::validation(
                "idea number must be between 1 and 20",
            ));
            None
        };
        let title = accumulate(IdeaTitle::try_new(&input.title), &mut errors);
        let summary = accumulate(IdeaSummary::try_new(&input.summary), &mut errors);
        let release = accumulate(ReleaseTag::parse(&input.release), &mut errors);

        if let (Some(idea_number), Some(title), Some(summary), Some(release)) =
            (idea_number, title, summary, release)
        {
            entries.push(ShowcaseEntry::create(
                ShowcaseEntryId::new_v4(),
                idea_number,
                title,
                summary,
                release,
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::showcase::application::test_support::{
        entry_repository, sample_entry, FakeShowcaseEntryRepository,
    };

    #[tokio::test]
    async fn embedded_dataset_has_20_valid_ideas() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        let count = use_case.execute().await.unwrap();
        assert_eq!(count, 20);
        assert_eq!(repo.count(), 20);
        assert!(repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .is_some());
        assert!(repo
            .find_by_idea_number(IdeaNumber::try_new(20).unwrap())
            .await
            .unwrap()
            .is_some());
    }

    #[tokio::test]
    async fn seed_is_idempotent() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        use_case.execute().await.unwrap();
        let first_id = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap()
            .id()
            .to_string();
        use_case.execute().await.unwrap();

        assert_eq!(repo.count(), 20);
        assert_eq!(
            repo.find_by_idea_number(IdeaNumber::try_new(1).unwrap())
                .await
                .unwrap()
                .unwrap()
                .id()
                .to_string(),
            first_id
        );
    }

    #[tokio::test]
    async fn rejects_duplicate_and_out_of_range_numbers() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        let dataset = r#"[
            {"idea_number":1,"title":"One","summary":"","release":"Mvp"},
            {"idea_number":1,"title":"One again","summary":"","release":"Mvp"},
            {"idea_number":21,"title":"Out","summary":"","release":"R1"}
        ]"#;
        let errors = use_case.execute_dataset(dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("duplicate")));
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("between 1 and 20")));
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn rejects_invalid_release_and_wrong_count() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo));

        let dataset = r#"[{"idea_number":1,"title":"One","summary":"","release":"R9"}]"#;
        let errors = use_case.execute_dataset(dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("invalid release")));
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("20 ideas")));
    }

    #[tokio::test]
    async fn rejects_blank_title_and_long_summary() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo));

        let long_summary = "a".repeat(501);
        let dataset = format!(
            r#"[{{"idea_number":1,"title":" ","summary":"{long_summary}","release":"Mvp"}}]"#
        );
        let errors = use_case.execute_dataset(&dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("idea title")));
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("idea summary")));
    }

    #[tokio::test]
    async fn rejects_invalid_json() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo));
        let errors = use_case.execute_dataset("not-json").await.unwrap_err();
        assert!(errors.as_slice()[0]
            .message()
            .contains("invalid seed dataset"));
    }

    #[tokio::test]
    async fn seed_preserves_existing_state_on_conflict() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let existing = sample_entry(1);
        repo.insert(existing.clone());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        use_case.execute().await.unwrap();
        let after = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(after.id(), existing.id());
        assert_eq!(after.status(), existing.status());
    }
}
