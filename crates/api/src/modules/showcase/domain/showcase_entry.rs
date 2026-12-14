use shared_kernel::{DomainError, DomainErrors, DomainResult, Entity, EntityId};

use crate::modules::catalog::domain::ProjectId;

use super::value_objects::{
    DemoLink, IdeaNumber, IdeaSummary, IdeaTitle, ProjectRef, ReadmeMarkdown, ReleaseTag,
    ShowcaseEntryId, ShowcaseStatus,
};

/// Aggregate root do BC-02 Showcase.
///
/// Invariantes:
/// - **DEC-014** — `status == Done` exige README não vazio e demo link válido.
/// - `project_ref`, quando presente, é validado via `ProjectLookupPort` no use case.
#[derive(Debug, Clone)]
pub struct ShowcaseEntry {
    id: ShowcaseEntryId,
    idea_number: IdeaNumber,
    title: IdeaTitle,
    summary: IdeaSummary,
    status: ShowcaseStatus,
    release: ReleaseTag,
    demo_link: Option<DemoLink>,
    readme_md: ReadmeMarkdown,
    project_ref: ProjectRef,
}

impl ShowcaseEntry {
    /// Cria uma entrada nova no estado `Planned` (sem link/README/projeto).
    pub fn create(
        id: ShowcaseEntryId,
        idea_number: IdeaNumber,
        title: IdeaTitle,
        summary: IdeaSummary,
        release: ReleaseTag,
    ) -> Self {
        Self {
            id,
            idea_number,
            title,
            summary,
            status: ShowcaseStatus::Planned,
            release,
            demo_link: None,
            readme_md: ReadmeMarkdown::default(),
            project_ref: ProjectRef::none(),
        }
    }

    /// Reconstitui o aggregate garantindo a invariante de publicação (DEC-014).
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: ShowcaseEntryId,
        idea_number: IdeaNumber,
        title: IdeaTitle,
        summary: IdeaSummary,
        status: ShowcaseStatus,
        release: ReleaseTag,
        demo_link: Option<DemoLink>,
        readme_md: ReadmeMarkdown,
        project_ref: ProjectRef,
    ) -> DomainResult<Self> {
        let entry = Self {
            id,
            idea_number,
            title,
            summary,
            status,
            release,
            demo_link,
            readme_md,
            project_ref,
        };
        if entry.status == ShowcaseStatus::Done {
            entry.ensure_publish_ready()?;
        }
        Ok(entry)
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

    pub fn demo_link(&self) -> Option<&DemoLink> {
        self.demo_link.as_ref()
    }

    pub fn readme_md(&self) -> &ReadmeMarkdown {
        &self.readme_md
    }

    pub fn project_ref(&self) -> ProjectRef {
        self.project_ref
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
        )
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
            Some(demo()),
            readme.clone(),
            ProjectRef::none(),
        )
        .unwrap();
        assert_eq!(restored.status(), ShowcaseStatus::Done);
        assert_eq!(restored.idea_number(), idea);

        let invalid = ShowcaseEntry::restore(
            id,
            idea,
            title,
            summary,
            ShowcaseStatus::Done,
            ReleaseTag::R2,
            None,
            readme,
            ProjectRef::none(),
        );
        assert!(invalid.is_err());
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let entry = make_entry();
        assert_eq!(entry.id().as_uuid(), Entity::id(&entry));
    }
}
