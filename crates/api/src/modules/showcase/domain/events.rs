use super::value_objects::{ProjectRef, ShowcaseEntryId};

/// Evento de domínio interno: entrada da vitrine publicada (`Done`).
///
/// No MVP é apenas uma struct (sem bus/publicação), espelhando DEC-017.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseEntryPublished {
    pub entry_id: ShowcaseEntryId,
    pub project_ref: ProjectRef,
}

impl ShowcaseEntryPublished {
    pub fn new(entry_id: ShowcaseEntryId, project_ref: ProjectRef) -> Self {
        Self {
            entry_id,
            project_ref,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::catalog::domain::ProjectId;

    #[test]
    fn event_keeps_identity_and_project_ref() {
        let id = ShowcaseEntryId::new_v4();
        let project_id = ProjectId::new_v4();
        let event = ShowcaseEntryPublished::new(id, ProjectRef::new(project_id));
        assert_eq!(event.entry_id, id);
        assert_eq!(event.project_ref.project_id(), Some(&project_id));
    }
}
