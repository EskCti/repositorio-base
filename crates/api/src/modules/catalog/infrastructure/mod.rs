//! Camada de infraestrutura do BC-01 Catalog (adapters sqlx).

pub mod sqlx_project_repository;
pub mod sqlx_team_repository;

pub use sqlx_project_repository::ProjectSqlxRepository;
pub use sqlx_team_repository::TeamSqlxRepository;
