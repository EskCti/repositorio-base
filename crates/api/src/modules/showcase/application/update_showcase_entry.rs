use std::sync::Arc;

use shared_kernel::{DomainError, DomainErrors, DomainResult};

use crate::config::ShowcaseSettings;
use crate::modules::catalog::domain::ports::ProjectLookupPort;
use crate::modules::catalog::domain::ProjectId;
use crate::modules::showcase::domain::ports::ShowcaseEntryRepository;
use crate::modules::showcase::domain::{
    DemoLink, DemoLinkLabel, DetailedDescription, IdeaNumber, MediaAltText, MediaAsset,
    MediaCaption, MediaGallery, MediaKind, MediaThumbnailUrl, MediaUrl, ProjectRef, ReadmeMarkdown,
    RepositoryLink, ShowcaseEntryPublished, ShowcaseStatus,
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

enum OptionalChange<T> {
    Unchanged,
    Clear,
    Set(T),
}

enum MediaChange {
    Unchanged,
    Clear,
    Set(MediaGallery),
}

/// Edição de status, links, descrição, README, `project_ref` e galeria de mídias.
pub struct UpdateShowcaseEntryUseCase {
    entries: Arc<dyn ShowcaseEntryRepository>,
    projects: Arc<dyn ProjectLookupPort>,
    settings: ShowcaseSettings,
}

impl UpdateShowcaseEntryUseCase {
    pub fn new(
        entries: Arc<dyn ShowcaseEntryRepository>,
        projects: Arc<dyn ProjectLookupPort>,
    ) -> Self {
        Self::with_settings(entries, projects, ShowcaseSettings::default())
    }

    pub fn with_settings(
        entries: Arc<dyn ShowcaseEntryRepository>,
        projects: Arc<dyn ProjectLookupPort>,
        settings: ShowcaseSettings,
    ) -> Self {
        Self {
            entries,
            projects,
            settings,
        }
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

        let details = match input.details_md.as_deref() {
            Some(raw) => accumulate(DetailedDescription::try_new(raw), &mut errors),
            None => None,
        };

        let repo_change = match input.repo_link.as_deref() {
            None => OptionalChange::Unchanged,
            Some(raw) if raw.trim().is_empty() => OptionalChange::Clear,
            Some(raw) => match accumulate(RepositoryLink::try_new(raw), &mut errors) {
                Some(link) => OptionalChange::Set(link),
                None => OptionalChange::Unchanged,
            },
        };

        let label_change = match input.demo_link_label.as_deref() {
            None => OptionalChange::Unchanged,
            Some(raw) if raw.trim().is_empty() => OptionalChange::Clear,
            Some(raw) => match accumulate(DemoLinkLabel::try_new(raw), &mut errors) {
                Some(label) => OptionalChange::Set(label),
                None => OptionalChange::Unchanged,
            },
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

        let media_change = match input.media {
            None => MediaChange::Unchanged,
            Some(items) if items.is_empty() => MediaChange::Clear,
            Some(items) => {
                let total = items.len();
                if total > self.settings.media_max_items {
                    errors.add(DomainError::validation(format!(
                        "media gallery supports at most {} items",
                        self.settings.media_max_items
                    )));
                }
                let mut assets = Vec::with_capacity(total);
                for (index, item) in items.into_iter().enumerate() {
                    let kind = accumulate(MediaKind::parse(&item.kind), &mut errors);
                    let url = accumulate(
                        MediaUrl::try_new_with_limit(&item.url, self.settings.media_max_url_len),
                        &mut errors,
                    );
                    let thumbnail = accumulate(
                        MediaThumbnailUrl::try_new_with_limit(
                            item.thumbnail_url.as_deref(),
                            self.settings.media_max_url_len,
                        ),
                        &mut errors,
                    );
                    let alt = accumulate(MediaAltText::try_new(&item.alt_text), &mut errors);
                    let caption =
                        accumulate(MediaCaption::try_new(item.caption.as_deref()), &mut errors);
                    let position = u16::try_from(index).unwrap_or(u16::MAX);
                    match (kind, url, thumbnail, alt, caption) {
                        (Some(kind), Some(url), Some(thumbnail), Some(alt), Some(caption)) => {
                            if let Some(asset) = accumulate(
                                MediaAsset::try_new(position, kind, url, thumbnail, alt, caption),
                                &mut errors,
                            ) {
                                assets.push(asset);
                            }
                        }
                        (Some(kind), _, Some(thumbnail), _, _)
                            if kind.is_video() && thumbnail.is_none() =>
                        {
                            errors.add(DomainError::validation(
                                "video media requires a thumbnail/poster URL",
                            ));
                        }
                        _ => {}
                    }
                }
                if !errors.is_empty() {
                    MediaChange::Unchanged
                } else {
                    match MediaGallery::try_new(assets, self.settings.media_max_items) {
                        Ok(gallery) => MediaChange::Set(gallery),
                        Err(found) => {
                            errors.extend(found);
                            MediaChange::Unchanged
                        }
                    }
                }
            }
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        if let ProjectChange::Set(project_id) = project_change {
            if !self.projects.project_exists(*project_id.as_uuid()).await? {
                return Err(project_ref_not_found());
            }
        }

        if let Some(details) = details {
            if let Err(found) = entry.change_details(details) {
                errors.extend(found);
            }
        }

        match repo_change {
            OptionalChange::Unchanged => {}
            OptionalChange::Clear => {
                if let Err(found) = entry.change_repo_link(None) {
                    errors.extend(found);
                }
            }
            OptionalChange::Set(link) => {
                if let Err(found) = entry.change_repo_link(Some(link)) {
                    errors.extend(found);
                }
            }
        }

        match label_change {
            OptionalChange::Unchanged => {}
            OptionalChange::Clear => {
                if let Err(found) = entry.change_demo_link_label(None) {
                    errors.extend(found);
                }
            }
            OptionalChange::Set(label) => {
                if let Err(found) = entry.change_demo_link_label(Some(label)) {
                    errors.extend(found);
                }
            }
        }

        match media_change {
            MediaChange::Unchanged => {}
            MediaChange::Clear => {
                if let Err(found) = entry.replace_media(MediaGallery::empty()) {
                    errors.extend(found);
                }
            }
            MediaChange::Set(media) => {
                if let Err(found) = entry.replace_media(media) {
                    errors.extend(found);
                }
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
            ..Default::default()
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
            ..Default::default()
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
                    ..Default::default()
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
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(output.status, "Planned");
        assert!(output.demo_link.is_none());
    }
    fn photo_in(
        kind: &str,
        url: &str,
        alt: &str,
    ) -> crate::modules::showcase::application::dto::MediaAssetInDTO {
        crate::modules::showcase::application::dto::MediaAssetInDTO {
            kind: kind.into(),
            url: url.into(),
            thumbnail_url: None,
            alt_text: alt.into(),
            caption: None,
        }
    }

    #[tokio::test]
    async fn updates_rich_fields_and_media_additively() {
        let (repo, projects) = setup();
        let input = ShowcaseEntryInDTO {
            details_md: Some("  # Detalhes  ".into()),
            repo_link: Some("https://github.com/acme/repo".into()),
            demo_link_label: Some("Ver demo".into()),
            media: Some(vec![
                crate::modules::showcase::application::dto::MediaAssetInDTO {
                    kind: "Photo".into(),
                    url: "/media/cover.webp".into(),
                    thumbnail_url: None,
                    alt_text: "Capa".into(),
                    caption: Some("Legenda".into()),
                },
            ]),
            ..Default::default()
        };
        let output = use_case(repo.clone(), projects)
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap();
        assert_eq!(output.details_md, "# Detalhes");
        assert_eq!(
            output.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(output.demo_link_label.as_deref(), Some("Ver demo"));
        assert_eq!(output.media.len(), 1);
        assert_eq!(output.cover_media_url.as_deref(), Some("/media/cover.webp"));
        assert_eq!(output.media_count, 1);

        let persisted = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(persisted.media_count(), 1);
    }

    #[tokio::test]
    async fn omitted_rich_fields_preserve_current_values() {
        let (repo, projects) = setup();
        let input = ShowcaseEntryInDTO {
            details_md: Some("Detalhes".into()),
            repo_link: Some("https://github.com/acme/repo".into()),
            demo_link_label: Some("Demo".into()),
            media: Some(vec![photo_in("Photo", "/media/a.webp", "A")]),
            ..Default::default()
        };
        use_case(repo.clone(), projects.clone())
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap();

        let output = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(output.details_md, "Detalhes");
        assert_eq!(
            output.repo_link.as_deref(),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(output.demo_link_label.as_deref(), Some("Demo"));
        assert_eq!(output.media.len(), 1);
    }

    #[tokio::test]
    async fn empty_rich_fields_and_media_clear_values() {
        let (repo, projects) = setup();
        let initial = ShowcaseEntryInDTO {
            details_md: Some("Detalhes".into()),
            repo_link: Some("https://github.com/acme/repo".into()),
            demo_link_label: Some("Demo".into()),
            media: Some(vec![photo_in("Photo", "/media/a.webp", "A")]),
            ..Default::default()
        };
        use_case(repo.clone(), projects.clone())
            .execute(IdeaNumber::try_new(1).unwrap(), initial)
            .await
            .unwrap();

        let cleared = use_case(repo, projects)
            .execute(
                IdeaNumber::try_new(1).unwrap(),
                ShowcaseEntryInDTO {
                    details_md: Some("   ".into()),
                    repo_link: Some("".into()),
                    demo_link_label: Some("   ".into()),
                    media: Some(Vec::new()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(cleared.details_md, "");
        assert!(cleared.repo_link.is_none());
        assert!(cleared.demo_link_label.is_none());
        assert!(cleared.media.is_empty());
        assert_eq!(cleared.media_count, 0);
    }

    #[tokio::test]
    async fn accumulates_media_errors_and_does_not_persist_partial_changes() {
        let (repo, projects) = setup();
        let before = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        let input = ShowcaseEntryInDTO {
            media: Some(vec![
                photo_in("Audio", "/ok.webp", "ok"),
                photo_in("Video", "http://insecure", ""),
            ]),
            ..Default::default()
        };
        let errors = use_case(repo.clone(), projects)
            .execute(IdeaNumber::try_new(1).unwrap(), input)
            .await
            .unwrap_err();
        let messages = errors
            .as_slice()
            .iter()
            .map(|error| error.message())
            .collect::<Vec<_>>();
        assert!(messages
            .iter()
            .any(|message| message.contains("media kind")));
        assert!(messages.iter().any(|message| message.contains("media URL")));
        assert!(messages.iter().any(|message| message.contains("alt text")));
        assert!(messages.iter().any(|message| message.contains("poster")));
        assert!(errors.as_slice().len() >= 4);

        let after = repo
            .find_by_idea_number(IdeaNumber::try_new(1).unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(before.media(), after.media());
    }

    #[tokio::test]
    async fn applies_configured_media_limits_and_url_length() {
        let repo = Arc::new(FakeShowcaseEntryRepository::with_entry(sample_entry(1)));
        let projects = Arc::new(FakeProjectLookupPort::new());
        let use_case = UpdateShowcaseEntryUseCase::with_settings(
            entry_repository(repo),
            project_lookup(projects),
            crate::config::ShowcaseSettings {
                media_max_items: 1,
                media_max_url_len: 12,
            },
        );
        let too_many = ShowcaseEntryInDTO {
            media: Some(vec![
                photo_in("Photo", "/a.webp", "A"),
                photo_in("Photo", "/b.webp", "B"),
            ]),
            ..Default::default()
        };
        let errors = use_case
            .execute(IdeaNumber::try_new(1).unwrap(), too_many)
            .await
            .unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("at most 1 items")));

        let too_long = ShowcaseEntryInDTO {
            media: Some(vec![photo_in("Photo", "/123456789012.webp", "A")]),
            ..Default::default()
        };
        let errors = use_case
            .execute(IdeaNumber::try_new(1).unwrap(), too_long)
            .await
            .unwrap_err();
        assert!(errors
            .as_slice()
            .iter()
            .any(|error| error.message().contains("at most 12 characters")));

        let video_ok = ShowcaseEntryInDTO {
            media: Some(vec![
                crate::modules::showcase::application::dto::MediaAssetInDTO {
                    kind: "Video".into(),
                    url: "/v.mp4".into(),
                    thumbnail_url: Some("/p.webp".into()),
                    alt_text: "Vídeo".into(),
                    caption: Some("cap".into()),
                },
            ]),
            ..Default::default()
        };
        let output = use_case
            .execute(IdeaNumber::try_new(1).unwrap(), video_ok)
            .await
            .unwrap();
        assert_eq!(output.media.len(), 1);
        assert_eq!(output.media[0].kind, "Video");
        assert_eq!(output.cover_media_url.as_deref(), Some("/p.webp"));
    }
}
