use std::sync::Arc;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::domain::ports::ProjectLookupPort;
use crate::modules::catalog::domain::ProjectId;
use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    DemoLink, IdeaNumber, ProjectRef, ReadmeMarkdown, ShowcaseEntryPublished, ShowcaseStatus,
};

use super::dto::{ShowcaseEntryInDTO, ShowcaseEntryOutDTO};
use super::{accumulate, entry_not_found, project_ref_not_found};

enum DemoChange {
    Unchanged,
    Clear,
    Set(DemoLink),
}

enum ProjectChange {
    Unchanged,
    Clear,
    Set(ProjectId),
}

/// Edição de status, demo link, README e `project_ref` de uma entrada.
pub struct UpdateShowcaseEntryUseCase {
    entries: Arc<dyn ShowcaseEntryRepository>,
    projects: Arc<dyn ProjectLookupPort>,
}

impl UpdateShowcaseEntryUseCase {
    pub fn new(
        entries: Arc<dyn ShowcaseEntryRepository>,
        projects: Arc<dyn ProjectLookupPort>,
    ) -> Self {
        Self { entries, projects }
    }

    pub async fn execute(
        &self,
        idea_number: IdeaNumber,
        input: ShowcaseEntryInDTO,
    ) -> DomainResult<ShowcaseEntryOutDTO> {
        let mut entry = self
            .entries
            .find_by_idea_number(idea_number)
            .await?
            .ok_or_else(entry_not_found)?;

        let mut errors = DomainErrors::new();

        let status = match input
            .status
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            Some(raw) => accumulate(ShowcaseStatus::parse(raw), &mut errors),
            None => None,
        };

        let demo_change = match input.demo_link.as_deref() {
            None => DemoChange::Unchanged,
            Some(raw) if raw.trim().is_empty() => DemoChange::Clear,
            Some(raw) => match accumulate(DemoLink::try_new(raw), &mut errors) {
                Some(link) => DemoChange::Set(link),
                None => DemoChange::Unchanged,
            },
        };

        let readme = match input.readme_md.as_deref() {
            Some(raw) => accumulate(ReadmeMarkdown::try_new(raw), &mut errors),
            None => None,
        };

        let project_change = match input.project_ref.as_deref() {
            None => ProjectChange::Unchanged,
            Some(raw) if raw.trim().is_empty() => ProjectChange::Clear,
            Some(raw) => match accumulate(ProjectRef::parse(raw), &mut errors) {
                Some(reference) => match reference.into_option() {
                    Some(id) => ProjectChange::Set(id),
                    None => ProjectChange::Clear,
                },
                None => ProjectChange::Unchanged,
            },
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        if let ProjectChange::Set(project_id) = project_change {
            if !self.projects.project_exists(*project_id.as_uuid()).await? {
                return Err(project_ref_not_found());
            }
        }

        match demo_change {
            DemoChange::Unchanged => {}
            DemoChange::Clear => {
                if let Err(found) = entry.change_demo_link(None) {
                    errors.extend(found);
                }
            }
            DemoChange::Set(link) => {
                if let Err(found) = entry.change_demo_link(Some(link)) {
                    errors.extend(found);
                }
            }
        }

        if let Some(readme) = readme {
            if let Err(found) = entry.change_readme(readme) {
                errors.extend(found);
            }
        }

        match project_change {
            ProjectChange::Unchanged => {}
            ProjectChange::Clear => {
                if let Err(found) = entry.unlink_project() {
                    errors.extend(found);
                }
            }
            ProjectChange::Set(project_id) => {
                if let Err(found) = entry.link_project(project_id) {
                    errors.extend(found);
                }
            }
        }

        let mut published_event = None;
        if let Some(status) = status {
            let previous = entry.status();
            if let Err(found) = entry.change_status(status) {
                errors.extend(found);
            } else if entry.status() == ShowcaseStatus::Done && previous != ShowcaseStatus::Done {
                published_event = Some(ShowcaseEntryPublished::new(
                    *entry.id(),
                    entry.project_ref(),
                ));
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        self.entries.save(&entry).await?;
        if let Some(event) = published_event {
            tracing::info!(
                entry_id = %event.entry_id,
                idea = idea_number.as_u8(),
                "showcase entry published"
            );
        }
        Ok(ShowcaseEntryOutDTO::from_entry(&entry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::showcase::application::test_support::{
        entry_repository, project_lookup, sample_entry, FakeProjectLookupPort,
        FakeShowcaseEntryRepository,
    };

    fn setup() -> (Arc<FakeShowcaseEntryRepository>, Arc<FakeProjectLookupPort>) {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(1)));
        (repo, Arc::new(FakeProjectLookupPort::new()))
    }

    fn use_case(
        repo: Arc<FakeShowcaseEntryRepository>,
        projects: Arc<FakeProjectLookupPort>,
    ) -> UpdateShowcaseEntryUseCase {
        UpdateShowcaseEntryUseCase::new(entry_repository(repo), project_lookup(projects))
    }

    #[tokio::test]
    async fn updates_status_link_and_readme() {
        let (repo, projects) = setup();
        let input = ShowcaseEntryInDTO {
            status: Some("Done".into()),
            demo_link: Some("https://demo.example.com".into()),
            readme_md: Some("# Why".into()),
            project_ref: None,
        };
        let output = use_case(repo.clone(), projects)
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap();

        assert_eq!(output.status, "Done");
        assert_eq!(
            output.demo_link.as_deref(),
            Some("https://demo.example.com")
        );
        assert_eq!(output.readme_md, "# Why");

        let persisted = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(persisted.status(), ShowcaseStatus::Done);
    }

    #[tokio::test]
    async fn publishing_without_link_or_readme_returns_errors() {
        let (repo, projects) = setup();
        let input = ShowcaseEntryInDTO {
            status: Some("Done".into()),
            ..Default::default()
        };
        let errors = use_case(repo, projects)
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[tokio::test]
    async fn rejects_missing_entry() {
        let repo = Arc::new(FakeShowcaseEntryRepository::new());
        let projects = Arc::new(FakeProjectLookupPort::new());
        let errors = use_case(repo, projects)
            .execute(IdeaNumber::try_new(9).unwrap(), Default::default())
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "showcase entry not found");
    }

    #[tokio::test]
    async fn validates_project_ref_through_lookup_port() {
        let (repo, projects) = setup();
        let missing = ProjectId::new_v4();
        let input = ShowcaseEntryInDTO {
            project_ref: Some(missing.to_string()),
            ..Default::default()
        };
        let errors = use_case(repo.clone(), projects.clone())
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice()[0].message(), "project ref not found");

        projects.add(*missing.as_uuid());
        let output = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    project_ref: Some(missing.to_string()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(
            output.project_ref.as_deref(),
            Some(missing.to_string().as_str())
        );
    }

    #[tokio::test]
    async fn clears_optional_demo_link_and_project_ref() {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(1)));
        let projects = Arc::new(FakeProjectLookupPort::new());
        let project_id = ProjectId::new_v4();
        projects.add(*project_id.as_uuid());

        let updated = use_case(repo.clone(), projects.clone())
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    demo_link: Some("https://demo.example.com".into()),
                    readme_md: Some("# Why".into()),
                    project_ref: Some(project_id.to_string()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert!(updated.demo_link.is_some());
        assert!(updated.project_ref.is_some());

        let cleared = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    demo_link: Some("   ".into()),
                    project_ref: Some("".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert!(cleared.demo_link.is_none());
        assert!(cleared.project_ref.is_none());
    }

    #[tokio::test]
    async fn accumulates_invalid_fields() {
        let (repo, projects) = setup();
        let input = ShowcaseEntryInDTO {
            status: Some("invalid".into()),
            demo_link: Some("not-a-url".into()),
            readme_md: None,
            project_ref: Some("not-a-uuid".into()),
        };
        let errors = use_case(repo, projects)
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap_err();
        assert_eq!(errors.as_slice().len(), 3);
    }

    #[tokio::test]
    async fn published_entry_cannot_lose_link_or_readme() {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(1)));
        let projects = Arc::new(FakeProjectLookupPort::new());
        let published = use_case(repo.clone(), projects.clone())
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    status: Some("Done".into()),
                    demo_link: Some("https://demo.example.com".into()),
                    readme_md: Some("# Why".into()),
                    project_ref: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(published.status, "Done");

        let errors = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    demo_link: Some("".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap_err();
        assert!(errors.as_slice()[0].message().contains("demo link"));
    }

    #[tokio::test]
    async fn editing_protheus_entry_preserves_track_and_ignores_unknown_track_field() {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(21)));
        let projects = Arc::new(FakeProjectLookupPort::new());
        let input: ShowcaseEntryInDTO = serde_json::from_str(
            r##"{"status":"InProgress","track":"Portfolio","readme_md":"# Trilha"}"##,
        )
        .unwrap();
        let output = use_case(repo.clone(), projects)
            .execute(IdeaNumber::try_new(21).unwrap(), input)
            .await
            .unwrap();
        assert_eq!(output.track, "Protheus");
        assert_eq!(output.status, "InProgress");
        let persisted = repo
            .find_by_idea_number(IdeaNumber::try_new(21).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            persisted.track(),
            crate::modules::showcase::domain::ShowcaseTrack::Protheus
        );
    }

    #[tokio::test]
    async fn empty_status_and_demo_when_planned_are_noops() {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(1)));
        let projects = Arc::new(FakeProjectLookupPort::new());
        let output = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    status: Some("   ".into()),
                    demo_link: Some("   ".into()),
                    readme_md: None,
                    project_ref: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(output.status, "Planned");
        assert!(output.demo_link.is_none());
    }
}
