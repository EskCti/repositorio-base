//! Domínio (DTO espelho) do Showcase no cliente.

mod forms;
mod models;

pub use forms::{ShowcaseFilter, ShowcaseForm};
pub use models::{
    ReleaseTag, ShowcaseCard, ShowcaseDetail, ShowcasePage, ShowcaseStatus, ShowcaseTrack,
};
