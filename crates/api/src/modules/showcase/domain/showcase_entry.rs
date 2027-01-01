use shared_kernel::{DomainError, DomainErrors, DomainResult, Entity, EntityId};

use crate::modules::catalog::domain::ProjectId;

use super::value_objects::{
    DemoLink, DemoLinkLabel, DetailedDescription, IdeaNumber, IdeaSummary, IdeaTitle, MediaGallery,
    ProjectRef, ReadmeMarkdown, ReleaseTag, RepositoryLink, ShowcaseEntryId, ShowcaseStatus,
    ShowcaseTrack,
};

/// Aggregate root do BC-02 Showcase.
///
/// Invariantes:
/// - **DEC-014** — `status == Done` exige README não vazio e demo link válido.
/// - `track` MUST ser coerente com `idea_number` (`Portfolio` ⇔ `1..=20`,
///   `Protheus` ⇔ `21..=24`) e é imutável após a criação/seed.
/// - `project_ref`, quando presente, é validado via `ProjectLookupPort` no use case.
#[derive(Debug, Clone)]
pub struct ShowcaseEntry {
    id: ShowcaseEntryId,
    idea_number: IdeaNumber,
    title: IdeaTitle,
    summary: IdeaSummary,
    status: ShowcaseStatus,
    release: ReleaseTag,
    track: ShowcaseTrack,
    demo_link: Option<DemoLink>,
    readme_md: ReadmeMarkdown,
    project_ref: ProjectRef,
    details_md: DetailedDescription,
    repo_link: Option<RepositoryLink>,
    demo_link_label: Option<DemoLinkLabel>,
    media: MediaGallery,
}

impl ShowcaseEntry {
    /// Cria uma entrada nova no estado `Planned` (sem link/README/projeto).
    pub fn create(
        id: ShowcaseEntryId,
        idea_number: IdeaNumber,
        title: IdeaTitle,
        summary: IdeaSummary,
        release: ReleaseTag,
        track: ShowcaseTrack,
    ) -> DomainResult<Self> {
        let entry = Self {
            id,
            idea_number,
            title,
            summary,
            status: ShowcaseStatus::Planned,
            release,
            track,
            demo_link: None,
            readme_md: ReadmeMarkdown::default(),
            project_ref: ProjectRef::none(),
            details_md: DetailedDescription::default(),
            repo_link: None,
            demo_link_label: None,
            media: MediaGallery::empty(),
        };
        entry.ensure_track_matches_idea()?;
        Ok(entry)
    }

    /// Reconstitui o aggregate garantindo a coerência da trilha e a invariante de
    /// publicação (DEC-014).
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: ShowcaseEntryId,
        idea_number: IdeaNumber,
        title: IdeaTitle,
        summary: IdeaSummary,
        status: ShowcaseStatus,
        release: ReleaseTag,
        track: ShowcaseTrack,
        demo_link: Option<DemoLink>,
        readme_md: ReadmeMarkdown,
        project_ref: ProjectRef,
        details_md: DetailedDescription,
        repo_link: Option<RepositoryLink>,
        demo_link_label: Option<DemoLinkLabel>,
        media: MediaGallery,
    ) -> DomainResult<Self> {
        let entry = Self {
            id,
            idea_number,
            title,
            summary,
            status,
            release,
            track,
            demo_link,
            readme_md,
            project_ref,
            details_md,
            repo_link,
            demo_link_label,
            media,
        };
        let mut errors = DomainErrors::new();
        if !entry.track.matches_idea_number(entry.idea_number) {
            errors.add(DomainError::validation(format!(
                "showcase track {} does not match idea number {}",
                entry.track.as_str(),
                entry.idea_number.as_u8()
            )));
        }
        if entry.status == ShowcaseStatus::Done {
            if let Err(found) = entry.ensure_publish_ready() {
                errors.extend(found);
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(entry)
    }

    fn ensure_track_matches_idea(&self) -> DomainResult<()> {
        if self.track.matches_idea_number(self.idea_number) {
            Ok(())
        } else {
            Err(DomainErrors::single(format!(
                "showcase track {} does not match idea number {}",
                self.track.as_str(),
                self.idea_number.as_u8()
            )))
        }
    }

    pub fn update_content(
        &mut self,
        title: IdeaTitle,
        summary: IdeaSummary,
        release: ReleaseTag,
    ) -> DomainResult<()> {
        self.title = title;
        self.summary = summary;
        self.release = release;
        Ok(())
    }

    pub fn change_status(&mut self, next: ShowcaseStatus) -> DomainResult<()> {
        if next == ShowcaseStatus::Done {
            self.ensure_publish_ready()?;
        }
        self.status = next;
        Ok(())
    }

    /// Publica a entrada (`→ Done`) exigindo README + demo link (DEC-014).
    pub fn publish(&mut self) -> DomainResult<()> {
        self.ensure_publish_ready()?;
        self.status = ShowcaseStatus::Done;
        Ok(())
    }

    pub fn change_demo_link(&mut self, link: Option<DemoLink>) -> DomainResult<()> {
        if self.status == ShowcaseStatus::Done && link.is_none() {
            return Err(DomainErrors::single(
                "published showcase entry requires a demo link",
            ));
        }
        self.demo_link = link;
        Ok(())
    }

    pub fn change_readme(&mut self, readme: ReadmeMarkdown) -> DomainResult<()> {
        if self.status == ShowcaseStatus::Done && readme.is_empty() {
            return Err(DomainErrors::single(
                "published showcase entry requires a README",
            ));
        }
        self.readme_md = readme;
        Ok(())
    }

    pub fn change_details(&mut self, details: DetailedDescription) -> DomainResult<()> {
        self.details_md = details;
        Ok(())
    }

    pub fn change_repo_link(&mut self, link: Option<RepositoryLink>) -> DomainResult<()> {
        self.repo_link = link;
        Ok(())
    }

    pub fn change_demo_link_label(&mut self, label: Option<DemoLinkLabel>) -> DomainResult<()> {
        self.demo_link_label = label;
        Ok(())
    }

    pub fn replace_media(&mut self, media: MediaGallery) -> DomainResult<()> {
        self.media = media;
        Ok(())
    }

    pub fn link_project(&mut self, project_id: ProjectId) -> DomainResult<()> {
        self.project_ref = ProjectRef::new(project_id);
        Ok(())
    }

    pub fn unlink_project(&mut self) -> DomainResult<()> {
        self.project_ref = ProjectRef::none();
        Ok(())
    }

    fn ensure_publish_ready(&self) -> DomainResult<()> {
        let mut errors = DomainErrors::new();
        if self.readme_md.is_empty() {
            errors.add(DomainError::validation(
                "published showcase entry requires a README",
            ));
        }
        if self.demo_link.is_none() {
            errors.add(DomainError::validation(
                "published showcase entry requires a demo link",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(())
    }

    pub fn id(&self) -> &ShowcaseEntryId {
        &self.id
    }

    pub fn idea_number(&self) -> IdeaNumber {
        self.idea_number
    }

    pub fn title(&self) -> &IdeaTitle {
        &self.title
    }

    pub fn summary(&self) -> &IdeaSummary {
        &self.summary
    }

    pub fn status(&self) -> ShowcaseStatus {
        self.status
    }

    pub fn release(&self) -> ReleaseTag {
        self.release
    }

    pub fn track(&self) -> ShowcaseTrack {
        self.track
    }

    pub fn demo_link(&self) -> Option<&DemoLink> {
        self.demo_link.as_ref()
    }

    pub fn readme_md(&self) -> &ReadmeMarkdown {
        &self.readme_md
    }

    pub fn project_ref(&self) -> ProjectRef {
        self.project_ref
    }

    pub fn details_md(&self) -> &DetailedDescription {
        &self.details_md
    }

    pub fn repo_link(&self) -> Option<&RepositoryLink> {
        self.repo_link.as_ref()
    }

    pub fn demo_link_label(&self) -> Option<&DemoLinkLabel> {
        self.demo_link_label.as_ref()
    }

    pub fn media(&self) -> &MediaGallery {
        &self.media
    }

    pub fn cover_media_url(&self) -> Option<&str> {
        self.media.cover_url()
    }

    pub fn media_count(&self) -> u32 {
        self.media.len() as u32
    }
}

impl Entity for ShowcaseEntry {
    fn id(&self) -> &EntityId {
        self.id.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry() -> ShowcaseEntry {
        ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(1).unwrap(),
            IdeaTitle::try_new("API Gateway").unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R1,
            ShowcaseTrack::Portfolio,
        )
        .unwrap()
    }

    fn make_track_entry(idea: u8, track: ShowcaseTrack) -> ShowcaseEntry {
        ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(idea).unwrap(),
            IdeaTitle::try_new(&format!("Idea {idea}")).unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R2,
            track,
        )
        .unwrap()
    }

    fn demo() -> DemoLink {
        DemoLink::try_new("https://demo.example.com").unwrap()
    }

    #[test]
    fn create_starts_planned_without_links() {
        let entry = make_entry();
        assert_eq!(entry.status(), ShowcaseStatus::Planned);
        assert!(entry.demo_link().is_none());
        assert!(entry.readme_md().is_empty());
        assert!(entry.project_ref().is_none());
        assert_eq!(entry.idea_number().as_u8(), 1);
        assert_eq!(entry.release(), ReleaseTag::R1);
    }

    #[test]
    fn update_content_replaces_fields() {
        let mut entry = make_entry();
        entry
            .update_content(
                IdeaTitle::try_new("New Title").unwrap(),
                IdeaSummary::try_new("new summary").unwrap(),
                ReleaseTag::R2,
            )
            .unwrap();
        assert_eq!(entry.title().as_str(), "New Title");
        assert_eq!(entry.summary().as_str(), "new summary");
        assert_eq!(entry.release(), ReleaseTag::R2);
    }

    #[test]
    fn publish_requires_readme_and_demo_link() {
        let mut entry = make_entry();
        let errors = entry.publish().unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);

        entry.change_demo_link(Some(demo())).unwrap();
        let errors = entry.publish().unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
        assert!(errors.as_slice()[0].message().contains("README"));

        entry
            .change_readme(ReadmeMarkdown::try_new("# Why").unwrap())
            .unwrap();
        entry.publish().unwrap();
        assert_eq!(entry.status(), ShowcaseStatus::Done);
    }

    #[test]
    fn change_status_done_delegates_to_publish_invariant() {
        let mut entry = make_entry();
        let errors = entry.change_status(ShowcaseStatus::Done).unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);

        entry.change_demo_link(Some(demo())).unwrap();
        entry
            .change_readme(ReadmeMarkdown::try_new("# Why").unwrap())
            .unwrap();
        entry.change_status(ShowcaseStatus::Done).unwrap();
        assert_eq!(entry.status(), ShowcaseStatus::Done);

        entry.change_status(ShowcaseStatus::InProgress).unwrap();
        assert_eq!(entry.status(), ShowcaseStatus::InProgress);
    }

    #[test]
    fn published_entry_rejects_removing_invariant_fields() {
        let mut entry = make_entry();
        entry.change_demo_link(Some(demo())).unwrap();
        entry
            .change_readme(ReadmeMarkdown::try_new("# Why").unwrap())
            .unwrap();
        entry.publish().unwrap();

        assert!(entry.change_demo_link(None).is_err());
        assert!(entry
            .change_readme(ReadmeMarkdown::try_new("   ").unwrap())
            .is_err());
        assert_eq!(entry.status(), ShowcaseStatus::Done);
    }

    #[test]
    fn project_ref_can_be_linked_and_unlinked() {
        let mut entry = make_entry();
        let project_id = ProjectId::new_v4();
        entry.link_project(project_id).unwrap();
        assert_eq!(entry.project_ref().project_id(), Some(&project_id));

        entry.unlink_project().unwrap();
        assert!(entry.project_ref().is_none());
    }

    #[test]
    fn restore_keeps_valid_published_state_and_rejects_inconsistent() {
        let id = ShowcaseEntryId::new_v4();
        let idea = IdeaNumber::try_new(5).unwrap();
        let title = IdeaTitle::try_new("EDA").unwrap();
        let summary = IdeaSummary::try_new("events").unwrap();
        let readme = ReadmeMarkdown::try_new("# Why").unwrap();

        let restored = ShowcaseEntry::restore(
            id,
            idea,
            title.clone(),
            summary.clone(),
            ShowcaseStatus::Done,
            ReleaseTag::R2,
            ShowcaseTrack::Portfolio,
            Some(demo()),
            readme.clone(),
            ProjectRef::none(),
            DetailedDescription::default(),
            None,
            None,
            MediaGallery::empty(),
        )
        .unwrap();
        assert_eq!(restored.status(), ShowcaseStatus::Done);
        assert_eq!(restored.idea_number(), idea);
        assert_eq!(restored.track(), ShowcaseTrack::Portfolio);

        let invalid = ShowcaseEntry::restore(
            id,
            idea,
            title.clone(),
            summary.clone(),
            ShowcaseStatus::Done,
            ReleaseTag::R2,
            ShowcaseTrack::Portfolio,
            None,
            readme.clone(),
            ProjectRef::none(),
            DetailedDescription::default(),
            None,
            None,
            MediaGallery::empty(),
        );
        assert!(invalid.is_err());

        let inconsistent = ShowcaseEntry::restore(
            id,
            idea,
            title,
            summary,
            ShowcaseStatus::Done,
            ReleaseTag::R2,
            ShowcaseTrack::Protheus,
            None,
            readme,
            ProjectRef::none(),
            DetailedDescription::default(),
            None,
            None,
            MediaGallery::empty(),
        )
        .unwrap_err();
        assert_eq!(inconsistent.as_slice().len(), 2);
    }

    #[test]
    fn create_validates_track_idea_coherence() {
        assert_eq!(make_entry().track(), ShowcaseTrack::Portfolio);
        assert!(ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(21).unwrap(),
            IdeaTitle::try_new("API REST TLPP").unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R2,
            ShowcaseTrack::Protheus,
        )
        .is_ok());
        assert!(ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(24).unwrap(),
            IdeaTitle::try_new("Marketplaces").unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R2,
            ShowcaseTrack::Protheus,
        )
        .is_ok());

        let portfolio_with_protheus = ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(1).unwrap(),
            IdeaTitle::try_new("API Gateway").unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R1,
            ShowcaseTrack::Protheus,
        )
        .unwrap_err();
        assert!(portfolio_with_protheus.as_slice()[0]
            .message()
            .contains("does not match idea number"));

        assert!(ShowcaseEntry::create(
            ShowcaseEntryId::new_v4(),
            IdeaNumber::try_new(21).unwrap(),
            IdeaTitle::try_new("API REST TLPP").unwrap(),
            IdeaSummary::try_new("summary").unwrap(),
            ReleaseTag::R2,
            ShowcaseTrack::Portfolio,
        )
        .is_err());
    }

    #[test]
    fn track_is_immutable_after_content_and_status_updates() {
        let mut entry = make_track_entry(21, ShowcaseTrack::Protheus);
        entry
            .update_content(
                IdeaTitle::try_new("Updated").unwrap(),
                IdeaSummary::try_new("updated").unwrap(),
                ReleaseTag::R1,
            )
            .unwrap();
        entry.change_status(ShowcaseStatus::InProgress).unwrap();
        entry.change_demo_link(Some(demo())).unwrap();
        entry
            .change_readme(ReadmeMarkdown::try_new("# Why").unwrap())
            .unwrap();
        entry.publish().unwrap();
        entry.link_project(ProjectId::new_v4()).unwrap();
        entry.unlink_project().unwrap();
        assert_eq!(entry.track(), ShowcaseTrack::Protheus);
        assert_eq!(entry.idea_number().as_u8(), 21);
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let entry = make_entry();
        assert_eq!(entry.id().as_uuid(), Entity::id(&entry));
    }
    #[test]
    fn new_rich_fields_default_and_can_be_changed() {
        let mut entry = make_entry();
        assert!(entry.details_md().is_empty());
        assert!(entry.repo_link().is_none());
        assert!(entry.demo_link_label().is_none());
        assert!(entry.media().is_empty());
        assert_eq!(entry.media_count(), 0);
        assert!(entry.cover_media_url().is_none());

        let details = DetailedDescription::try_new("  # Detalhes  ").unwrap();
        let repo = RepositoryLink::try_new("https://github.com/acme/repo").unwrap();
        let label = DemoLinkLabel::try_new("Abrir demonstração").unwrap();
        entry.change_details(details).unwrap();
        entry.change_repo_link(Some(repo)).unwrap();
        entry.change_demo_link_label(Some(label)).unwrap();
        assert_eq!(entry.details_md().as_str(), "# Detalhes");
        assert_eq!(
            entry.repo_link().map(RepositoryLink::as_str),
            Some("https://github.com/acme/repo")
        );
        assert_eq!(
            entry.demo_link_label().map(DemoLinkLabel::as_str),
            Some("Abrir demonstração")
        );

        entry.change_repo_link(None).unwrap();
        entry.change_demo_link_label(None).unwrap();
        assert!(entry.repo_link().is_none());
        assert!(entry.demo_link_label().is_none());
    }

    #[test]
    fn replace_media_normalizes_positions_and_computes_cover() {
        use super::super::value_objects::{
            MediaAltText, MediaAsset, MediaCaption, MediaKind, MediaThumbnailUrl, MediaUrl,
        };

        let mut entry = make_entry();
        let photo = MediaAsset::try_new(
            5,
            MediaKind::Photo,
            MediaUrl::try_new("/media/photo.webp").unwrap(),
            MediaThumbnailUrl::none(),
            MediaAltText::try_new("Foto").unwrap(),
            MediaCaption::try_new(None).unwrap(),
        )
        .unwrap();
        let video = MediaAsset::try_new(
            9,
            MediaKind::Video,
            MediaUrl::try_new("https://cdn.example.com/video.mp4").unwrap(),
            MediaThumbnailUrl::try_new(Some("https://cdn.example.com/poster.webp")).unwrap(),
            MediaAltText::try_new("Vídeo").unwrap(),
            MediaCaption::try_new(Some("  demo  ")).unwrap(),
        )
        .unwrap();
        let gallery = MediaGallery::try_new(vec![video, photo], 8).unwrap();
        entry.replace_media(gallery).unwrap();

        assert_eq!(entry.media_count(), 2);
        assert_eq!(entry.media().items()[0].position(), 0);
        assert_eq!(entry.media().items()[1].position(), 1);
        assert_eq!(entry.cover_media_url(), Some("/media/photo.webp"));
    }

    #[test]
    fn cover_falls_back_to_first_video_poster() {
        use super::super::value_objects::{
            MediaAltText, MediaAsset, MediaCaption, MediaKind, MediaThumbnailUrl, MediaUrl,
        };

        let video = MediaAsset::try_new(
            0,
            MediaKind::Video,
            MediaUrl::try_new("https://cdn.example.com/video.mp4").unwrap(),
            MediaThumbnailUrl::try_new(Some("https://cdn.example.com/poster.webp")).unwrap(),
            MediaAltText::try_new("Vídeo").unwrap(),
            MediaCaption::try_new(None).unwrap(),
        )
        .unwrap();
        let gallery = MediaGallery::restore(vec![video]);
        assert_eq!(
            gallery.cover_url(),
            Some("https://cdn.example.com/poster.webp")
        );
    }
}
