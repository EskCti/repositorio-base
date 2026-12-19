//! Adapters de infraestrutura do Bulk Process (parsers e repositórios sqlx).

pub mod parsers;
pub mod runner;
pub mod sqlx_bulk_job_repository;
pub mod sqlx_bulk_order_repository;
pub mod sqlx_bulk_row_error_repository;

pub use runner::TokioBulkJobRunner;
pub use sqlx_bulk_job_repository::SqlxBulkJobRepository;
pub use sqlx_bulk_order_repository::SqlxBulkOrderRepository;
pub use sqlx_bulk_row_error_repository::SqlxBulkRowErrorRepository;
