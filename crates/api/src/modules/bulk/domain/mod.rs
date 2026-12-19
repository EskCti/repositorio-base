//! Camada de domínio do módulo Bulk Process (EP-102).
//!
//! VOs, entidades (`BulkJob`, `BulkOrder`, `BulkRowError`) e portas. Sem Axum,
//! sqlx ou reqwest: a validação acumula todos os erros (RN-008).

pub mod entities;
pub mod ports;
pub mod value_objects;

pub use entities::{BulkJob, BulkOrder, BulkOrderItem, BulkRowError};
pub use ports::{
    BulkJobRepository, BulkOrderRepository, BulkRowErrorRepository, OrderFileParser, Page,
    ParsedOrderFile,
};
pub use value_objects::{
    Branch, BulkJobStatus, CustomerCode, Description, FileFormat, FileHash, FileName, IssueDate,
    JobId, Money, OrderNumber, OrderStatus, ProductCode, Quantity, RowNumber, StoreCode,
};
