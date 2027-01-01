//! Camada de domínio do BC-02 Showcase (aggregate, VOs, portas e eventos).

mod events;
mod protheus_track;
mod showcase_entry;

pub mod ports;
pub mod value_objects;

pub use events::ShowcaseEntryPublished;
pub use protheus_track::{
    embedded_protheus_track, parse_protheus_track_dataset, ProtheusProofContract,
    ProtheusProofFiscalError, ProtheusProofIdempotency, ProtheusProofSnapshot, ProtheusProofStatus,
    ProtheusTrackCatalog, ProtheusTrackStep, TrackMethodSkill, TrackProblem, TrackProof,
    TrackTitle, DEFAULT_PROTHEUS_TRACK_JSON, PROTHEUS_TRACK_STEPS,
};
pub use showcase_entry::ShowcaseEntry;
pub use value_objects::{
    cover_url_for, DemoLink, DemoLinkLabel, DetailedDescription, IdeaNumber, IdeaSummary,
    IdeaTitle, MediaAltText, MediaAsset, MediaCaption, MediaGallery, MediaKind, MediaThumbnailUrl,
    MediaUrl, ProjectRef, ReadmeMarkdown, ReleaseTag, RepositoryLink, ShowcaseEntryId,
    ShowcaseStatus, ShowcaseTrack,
};
