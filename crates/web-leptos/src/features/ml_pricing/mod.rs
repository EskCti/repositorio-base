//! Feature `ml-pricing` no web admin (EP-107, BC-04).
//!
//! Estrutura Clean Architecture no cliente: `domain -> application ->
//! infrastructure -> presentation`, consumindo a API via HTTP (DEC-015).

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
