//! Eventos internos do BC-04 `ml-pricing` (structs, sem bus — DEC-028).

use super::value_objects::{DivergenceKind, DivergenceSeverity, OfferId};

/// Oferta criada/atualizada/excluída (auditoria/observabilidade; sem consumidor no MVP).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferUpdated {
    pub offer_id: OfferId,
}

/// Divergência detectada no cálculo/importação (observabilidade; sem broker).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferDivergenceDetected {
    pub offer_id: OfferId,
    pub kind: DivergenceKind,
    pub severity: DivergenceSeverity,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_pure_structs() {
        let id = OfferId::new_v4();
        let updated = OfferUpdated { offer_id: id };
        let detected = OfferDivergenceDetected {
            offer_id: id,
            kind: DivergenceKind::Loss,
            severity: DivergenceSeverity::Critical,
        };
        assert_eq!(updated.offer_id, id);
        assert_eq!(detected.kind, DivergenceKind::Loss);
    }
}
