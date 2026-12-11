pub trait Entity {
    fn id(&self) -> &EntityId;
}

pub type EntityId = uuid::Uuid;

#[cfg(test)]
mod tests {
    use super::*;

    struct Sample {
        id: EntityId,
    }

    impl Entity for Sample {
        fn id(&self) -> &EntityId {
            &self.id
        }
    }

    #[test]
    fn entity_exposes_stable_identity() {
        let id = EntityId::new_v4();
        let sample = Sample { id };
        assert_eq!(sample.id(), &id);
    }
}
