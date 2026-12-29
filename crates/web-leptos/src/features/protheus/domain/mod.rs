//! Domínio da trilha Modernização Protheus (DTOs espelho do contrato HTTP).

mod models;

pub use models::{
    ProtheusProof, ProtheusProofContract, ProtheusProofFiscalError, ProtheusProofIdempotency,
    ProtheusTrack, ProtheusTrackStep,
};
