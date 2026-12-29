//! Camada de aplicação da trilha Modernização Protheus.

pub mod ports;
pub mod use_cases;

pub use ports::IProtheusTrackApi;
pub use use_cases::GetProtheusTrackUseCase;
