//! Infraestrutura HTTP do Identity no cliente.
//!
//! A integração é feita via `#[server]` (DEC-015): o browser chama a server fn
//! do próprio web (`:3000`), que por sua vez faz `reqwest` contra a API Axum
//! (`:4000`). Assim evitamos CORS e mantemos o token fora do alcance de
//! chamadas cross-origin do browser.

pub mod http_api;

pub use http_api::{HttpAuthApi, HttpProfileApi, HttpUserApi};
