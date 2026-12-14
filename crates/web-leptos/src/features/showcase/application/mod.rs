//! Camada de aplicação do Showcase no cliente (use cases puros).

pub mod ports;
pub mod use_cases;

pub use ports::IShowcaseApi;
pub use use_cases::{GetShowcaseEntryUseCase, ListShowcaseUseCase, UpdateShowcaseEntryUseCase};
