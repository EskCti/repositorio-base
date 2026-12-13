//! Camada de domínio do BC-01 Catalog (aggregates, VOs, portas e eventos).

mod events;
mod project;

pub mod ports;
pub mod value_objects;

pub use events::{ProjectArchived, ProjectStatusChanged};
pub use project::Project;
pub use value_objects::{
    MemberEmail, MemberId, MemberName, MemberRole, OwnerId, Period, ProjectDescription, ProjectId,
    ProjectName, ProjectStatus, TeamId, TeamName, TechCategory, TechId, TechTag,
};
