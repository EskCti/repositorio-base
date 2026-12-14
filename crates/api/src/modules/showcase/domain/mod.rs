//! Camada de domínio do BC-02 Showcase (aggregate, VOs, portas e eventos).

mod events;
mod showcase_entry;

pub mod ports;
pub mod value_objects;

pub use events::ShowcaseEntryPublished;
pub use showcase_entry::ShowcaseEntry;
pub use value_objects::{
    DemoLink, IdeaNumber, IdeaSummary, IdeaTitle, ProjectRef, ReadmeMarkdown, ReleaseTag,
    ShowcaseEntryId, ShowcaseStatus,
};
