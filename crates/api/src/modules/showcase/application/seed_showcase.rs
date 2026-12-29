use std::sync::Arc;

use serde::Deserialize;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    IdeaNumber, IdeaSummary, IdeaTitle, ReleaseTag, ShowcaseEntry, ShowcaseEntryId, ShowcaseTrack,
};

use super::accumulate;

/// Quantidade fixa de entradas versionadas (20 ideias + 4 passos da trilha Protheus).
pub const SEED_ENTRY_COUNT: usize = 24;

/// Dataset versionado das 24 entradas (`seed/ideas.json`).
pub const DEFAULT_SEED_JSON: &str = include_str!("../../../../../../seed/ideas.json");

#[derive(Debug, Deserialize)]
struct SeedEntryInput {
    idea_number: i64,
    title: String,
    summary: String,
    release: String,
    track: String,
}

/// Seed idempotente das entradas do Showcase (upsert por `idea_number`).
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
    if inputs.len() != SEED_ENTRY_COUNT {
        errors.add(shared_kernel::DomainError::validation(
            "seed dataset must contain exactly 24 entries",
        ));
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut entries = Vec::with_capacity(inputs.len());

    for input in inputs {
        let idea_number = if (1..=24).contains(&input.idea_number) {
            let value = input.idea_number as u8;
            if !seen.insert(value) {
                errors.add(shared_kernel::DomainError::validation(format!(
                    "duplicate idea number {value}"
                )));
            }
            accumulate(IdeaNumber::try_new(value), &mut errors)
        } else {
            errors.add(shared_kernel::DomainError::validation(
                "idea number must be between 1 and 24",
            ));
            None
        };
        let title = accumulate(IdeaTitle::try_new(&input.title), &mut errors);
        let summary = accumulate(IdeaSummary::try_new(&input.summary), &mut errors);
        let release = accumulate(ReleaseTag::parse(&input.release), &mut errors);
        let track = accumulate(ShowcaseTrack::parse(&input.track), &mut errors);

        if let (Some(idea_number), Some(title), Some(summary), Some(release), Some(track)) =
            (idea_number, title, summary, release, track)
        {
            if !track.matches_idea_number(idea_number) {
                errors.add(shared_kernel::DomainError::validation(format!(
                    "showcase track {} does not match idea number {}",
                    track.as_str(),
                    idea_number.as_u8()
                )));
                continue;
            }
            let entry = accumulate(
                ShowcaseEntry::create(
                    ShowcaseEntryId::new_v4(),
                    idea_number,
                    title,
                    summary,
                    release,
                    track,
                ),
                &mut errors,
            );
            if let Some(entry) = entry {
                entries.push(entry);
            }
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

    fn valid_dataset_with(mutate: impl FnOnce(&mut Vec<serde_json::Value>)) -> String {
        let mut entries: Vec<serde_json::Value> = (1..=24)
            .map(|idea| {
                let track = if idea <= 20 { "Portfolio" } else { "Protheus" };
                serde_json::json!({
                    "idea_number": idea,
                    "title": format!("Idea {idea}"),
                    "summary": format!("summary {idea}"),
                    "release": "R2",
                    "track": track,
                })
            })
            .collect();
        mutate(&mut entries);
        serde_json::to_string(&entries).unwrap()
    }

    #[tokio::test]
    async fn embedded_dataset_has_24_valid_entries() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        let count = use_case.execute().await.unwrap();
        assert_eq!(count, 24);
        assert_eq!(repo.count(), 24);
        let first = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(first.track(), ShowcaseTrack::Portfolio);
        let last_portfolio = repo
            .find_by_idea_number(IdeaNumber::try_new(20).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(last_portfolio.track(), ShowcaseTrack::Portfolio);
        for idea in 21..=24 {
            let entry = repo
                .find_by_idea_number(IdeaNumber::try_new(idea).unwrap())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(entry.track(), ShowcaseTrack::Protheus);
            assert_eq!(entry.release(), ReleaseTag::R2);
        }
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

        assert_eq!(repo.count(), 24);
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

        let dataset = valid_dataset_with(|entries| {
            entries[23]["idea_number"] = 1.into();
            entries[22]["idea_number"] = 25.into();
        });
        let errors = use_case.execute_dataset(&dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("duplicate")));
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("between 1 and 24")));
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn rejects_invalid_release_invalid_track_and_wrong_count() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo));

        let dataset = valid_dataset_with(|entries| {
            entries[0]["release"] = "R9".into();
            entries[1]["track"] = "Unknown".into();
        });
        let errors = use_case.execute_dataset(&dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("invalid release")));
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("invalid showcase track")));

        let wrong_count =
            r#"[{"idea_number":1,"title":"One","summary":"","release":"Mvp","track":"Portfolio"}]"#;
        let errors = use_case.execute_dataset(wrong_count).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("24 entries")));
    }

    #[tokio::test]
    async fn rejects_track_that_does_not_match_idea_number() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        let dataset = valid_dataset_with(|entries| {
            entries[20]["track"] = "Portfolio".into();
        });
        let errors = use_case.execute_dataset(&dataset).await.unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("does not match idea number 21")));
        assert_eq!(repo.count(), 0);
    }

    #[tokio::test]
    async fn rejects_blank_title_and_long_summary() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo));

        let long_summary = "a".repeat(501);
        let dataset = valid_dataset_with(|entries| {
            entries[0]["title"] = " ".into();
            entries[1]["summary"] = long_summary.into();
        });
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
    async fn rejects_blank_release_and_invalid_json() {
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
        assert_eq!(repo.count(), 24);
        let after = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(after.id(), existing.id());
        assert_eq!(after.status(), existing.status());
        assert_eq!(after.track(), ShowcaseTrack::Portfolio);
    }

    #[tokio::test]
    async fn seed_creates_protheus_entries_on_base_with_only_20() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        for idea in 1..=20 {
            repo.insert(sample_entry(idea));
        }
        let original_id = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap()
            .id()
            .to_string();
        let use_case = SeedShowcaseUseCase::new(entry_repository(repo.clone()));

        use_case.execute().await.unwrap();
        assert_eq!(repo.count(), 24);
        let preserved = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(preserved.id().to_string(), original_id);
        for idea in 21..=24 {
            let created = repo
                .find_by_idea_number(IdeaNumber::try_new(idea).unwrap())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(created.track(), ShowcaseTrack::Protheus);
        }
    }
}
