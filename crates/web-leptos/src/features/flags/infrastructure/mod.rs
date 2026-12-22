//! Infraestrutura HTTP de Feature Flags no cliente (server fns + reqwest — DEC-015).

pub mod http_api;

pub use http_api::HttpFlagsApi;
