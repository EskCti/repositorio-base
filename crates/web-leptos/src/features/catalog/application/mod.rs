//! Camada de aplicação do Catalog no cliente (use cases puros).

pub mod ports;
pub mod use_cases;

pub use ports::ICatalogApi;
pub use use_cases::{
    ArchiveProjectUseCase, CreateProjectUseCase, CreateTeamUseCase, CreateTechnologyUseCase,
    GetHealthDashboardUseCase, GetTeamUseCase, ListProjectsUseCase, ListTeamsUseCase,
    ListTechnologiesUseCase, UpdateProjectUseCase, UpdateTeamUseCase,
};
