//! Camada de apresentação do Identity (Leptos SSR).
//!
//! Contexto de sessão, guards de rota/RBAC, componentes e páginas. Nenhuma
//! regra de negócio é reimplementada aqui — as páginas apenas orquestram os
//! use cases e renderizam a lista completa de erros (RN-008).

pub mod components;
pub mod guards;
pub mod pages;
pub mod session_context;

pub use session_context::SessionContext;
