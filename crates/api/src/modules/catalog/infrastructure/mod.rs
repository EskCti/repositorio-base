//! Camada de infraestrutura do BC-01 Catalog (adapters sqlx).

pub mod sqlx_project_repository;

pub use sqlx_project_repository::ProjectSqlxRepository;
