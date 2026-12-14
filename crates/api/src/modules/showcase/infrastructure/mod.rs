//! Camada de infraestrutura do BC-02 Showcase (adapters sqlx).

pub mod sqlx_showcase_read_repository;
pub mod sqlx_showcase_repository;

pub use sqlx_showcase_read_repository::ShowcaseReadSqlxRepository;
pub use sqlx_showcase_repository::ShowcaseSqlxRepository;
