//! Camada de aplicação do painel de observabilidade.

pub mod ports;
pub mod use_cases;

pub use ports::IObservabilityApi;
pub use use_cases::GetObservabilityOverviewUseCase;
