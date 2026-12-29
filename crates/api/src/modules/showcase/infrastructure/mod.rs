//! Camada de infraestrutura do BC-02 Showcase (adapters sqlx).

pub mod http_protheus_track_proof_adapter;
pub mod sqlx_showcase_read_repository;
pub mod sqlx_showcase_repository;

pub use http_protheus_track_proof_adapter::HttpProtheusTrackProofAdapter;
pub use sqlx_showcase_read_repository::ShowcaseReadSqlxRepository;
pub use sqlx_showcase_repository::ShowcaseSqlxRepository;
