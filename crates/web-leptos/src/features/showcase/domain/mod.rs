//! Domínio (DTO espelho) do Showcase no cliente.

mod forms;
mod models;
mod state;

pub use forms::{ShowcaseFilter, ShowcaseForm};
pub use models::{
    MediaAsset, MediaKind, ReleaseTag, ShowcaseCard, ShowcaseDetail, ShowcasePage, ShowcaseStatus,
    ShowcaseTrack,
};
pub use state::{
    CarouselState, HoverEvent, HoverPreviewPhase, HoverPreviewState, HoverTransition,
    MediaEditorState, DRAG_THRESHOLD_PX, HOVER_CLOSE_DELAY_MS, HOVER_OPEN_DELAY_MS,
    MEDIA_MAX_ITEMS,
};
