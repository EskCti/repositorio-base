//! Domínio (DTO espelho + filtros) do Bulk Process no cliente.

mod forms;
mod models;

pub use forms::{BulkJobFilter, BulkJobForm};
pub use models::{
    BulkJob, BulkJobCreated, BulkJobPage, BulkJobStatus, BulkRowError, BulkRowErrorPage,
};
