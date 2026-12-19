//! Módulo Bulk Process (EP-102): upload e processamento assíncrono de pedidos.
//!
//! Camadas: `domain` (VOs, aggregate, portas), `application` (use cases/DTOs),
//! `infrastructure` (parsers, repositórios sqlx, runner) e `interfaces::http`.

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::BulkSettings;
use crate::modules::bulk::application::process_bulk_job::BulkJobProcessor;
use crate::modules::bulk::application::ProcessBulkJobUseCase;
use crate::modules::bulk::domain::ports::{
    BulkJobRepository, BulkOrderRepository, BulkRowErrorRepository, OrderFileParser,
};
use crate::modules::bulk::infrastructure::parsers::{CsvOrderParser, XmlOrderParser};
use crate::modules::bulk::infrastructure::{
    SqlxBulkJobRepository, SqlxBulkOrderRepository, SqlxBulkRowErrorRepository, TokioBulkJobRunner,
};

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

/// Constrói o processador de jobs a partir do pool (repositórios + parsers).
pub fn processor_from_pool(pool: PgPool, max_rows: usize) -> Arc<dyn BulkJobProcessor> {
    let jobs: Arc<dyn BulkJobRepository> = Arc::new(SqlxBulkJobRepository::new(pool.clone()));
    let orders: Arc<dyn BulkOrderRepository> = Arc::new(SqlxBulkOrderRepository::new(pool.clone()));
    let row_errors: Arc<dyn BulkRowErrorRepository> =
        Arc::new(SqlxBulkRowErrorRepository::new(pool));
    let parsers: Vec<Arc<dyn OrderFileParser>> =
        vec![Arc::new(CsvOrderParser), Arc::new(XmlOrderParser)];
    Arc::new(ProcessBulkJobUseCase::from_parsers(
        jobs, orders, row_errors, parsers, max_rows,
    ))
}

/// Dependências compartilhadas do módulo Bulk mantidas no `AppState`.
#[derive(Clone)]
pub struct BulkRuntime {
    pub settings: BulkSettings,
    pub runner: Option<Arc<TokioBulkJobRunner>>,
}

impl std::fmt::Debug for BulkRuntime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BulkRuntime")
            .field("settings", &self.settings)
            .field("runner", &self.runner.is_some())
            .finish()
    }
}

impl BulkRuntime {
    /// Cria o runtime apenas com configurações (sem worker; útil para testes
    /// que não processam jobs, como `/health`).
    pub fn new(settings: BulkSettings) -> Self {
        Self {
            settings,
            runner: None,
        }
    }

    pub fn with_runner(settings: BulkSettings, runner: Arc<TokioBulkJobRunner>) -> Self {
        Self {
            settings,
            runner: Some(runner),
        }
    }

    /// Cria o runtime completo com repositórios sqlx, parsers e worker in-process.
    pub fn from_pool(settings: BulkSettings, pool: PgPool) -> Self {
        let jobs: Arc<dyn BulkJobRepository> = Arc::new(SqlxBulkJobRepository::new(pool.clone()));
        let processor = processor_from_pool(pool, settings.max_rows);
        let runner = Arc::new(TokioBulkJobRunner::new(processor, jobs, settings.clone()));
        Self::with_runner(settings, runner)
    }
}

impl Default for BulkRuntime {
    fn default() -> Self {
        Self::new(BulkSettings::default())
    }
}
