//! Camada de infraestrutura do BC-01 Catalog (adapters sqlx).

pub mod sqlx_health_repository;
pub mod sqlx_project_lookup;
pub mod sqlx_project_read_repository;
pub mod sqlx_project_repository;
pub mod sqlx_team_read_repository;
pub mod sqlx_team_repository;
pub mod sqlx_technology_repository;

pub use sqlx_health_repository::HealthSqlxRepository;
pub use sqlx_project_lookup::SqlxProjectLookupAdapter;
pub use sqlx_project_read_repository::ProjectReadSqlxRepository;
pub use sqlx_project_repository::ProjectSqlxRepository;
pub use sqlx_team_read_repository::TeamReadSqlxRepository;
pub use sqlx_team_repository::TeamSqlxRepository;
pub use sqlx_technology_repository::TechnologySqlxRepository;
