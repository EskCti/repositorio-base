use shared_kernel::{DomainResult, Entity, EntityId};

use super::value_objects::{TechCategory, TechId, TechTag};

/// Aggregate root do catálogo global de tecnologias (RN-005/DEC-016).
///
/// A `TechTag` é sempre normalizada pelo VO; a unicidade global é garantida
/// pelo repositório/constraint no banco.
#[derive(Debug, Clone)]
pub struct Technology {
    id: TechId,
    tag: TechTag,
    category: Option<TechCategory>,
}

impl Technology {
    pub fn create(id: TechId, tag: TechTag, category: Option<TechCategory>) -> Self {
        Self { id, tag, category }
    }

    pub fn restore(id: TechId, tag: TechTag, category: Option<TechCategory>) -> Self {
        Self::create(id, tag, category)
    }

    pub fn rename(&mut self, tag: TechTag) -> DomainResult<()> {
        self.tag = tag;
        Ok(())
    }

    pub fn change_category(&mut self, category: Option<TechCategory>) -> DomainResult<()> {
        self.category = category;
        Ok(())
    }

    pub fn id(&self) -> &TechId {
        &self.id
    }

    pub fn tag(&self) -> &TechTag {
        &self.tag
    }

    pub fn category(&self) -> Option<TechCategory> {
        self.category
    }
}

impl Entity for Technology {
    fn id(&self) -> &EntityId {
        self.id.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> Technology {
        Technology::create(
            TechId::new_v4(),
            TechTag::try_new("Rust").unwrap(),
            Some(TechCategory::Language),
        )
    }

    #[test]
    fn create_keeps_normalized_tag_and_category() {
        let technology = build();
        assert_eq!(technology.tag().as_str(), "rust");
        assert_eq!(technology.category(), Some(TechCategory::Language));
    }

    #[test]
    fn rename_updates_tag() {
        let mut technology = build();
        technology
            .rename(TechTag::try_new("  Go  ").unwrap())
            .unwrap();
        assert_eq!(technology.tag().as_str(), "go");
    }

    #[test]
    fn change_category_replaces_and_clears() {
        let mut technology = build();
        technology
            .change_category(Some(TechCategory::Tool))
            .unwrap();
        assert_eq!(technology.category(), Some(TechCategory::Tool));

        technology.change_category(None).unwrap();
        assert_eq!(technology.category(), None);
    }

    #[test]
    fn restore_keeps_state() {
        let id = TechId::new_v4();
        let technology = Technology::restore(
            id,
            TechTag::try_new("Postgres").unwrap(),
            Some(TechCategory::Database),
        );
        assert_eq!(technology.id(), &id);
        assert_eq!(technology.tag().as_str(), "postgres");
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let technology = build();
        assert_eq!(technology.id(), &technology.id);
        assert_eq!(technology.id().as_uuid(), Entity::id(&technology));
    }
}
