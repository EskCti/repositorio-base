//! BC-03 Identity — apresentação web (Leptos SSR).
//!
//! Camadas: `domain` (espelho do contrato) → `application` (use cases + portas)
//! → `infrastructure` (HTTP via `#[server]`) → `presentation` (sessão/guards/
//! páginas). A regra de negócio permanece no backend (RN-001..RN-009).

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
