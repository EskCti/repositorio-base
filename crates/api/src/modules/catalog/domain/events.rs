use chrono::{DateTime, Utc};

use super::value_objects::{ProjectId, ProjectStatus};

/// Evento de domínio: projeto arquivado.
///
/// No MVP é apenas uma struct (sem bus/publicação) — a publicação fica para o
/// R2, quando houver consumidor cross-context (DEC-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectArchived {
    pub project_id: ProjectId,
    pub archived_at: DateTime<Utc>,
}

impl ProjectArchived {
    pub fn new(project_id: ProjectId, archived_at: DateTime<Utc>) -> Self {
        Self {
            project_id,
            archived_at,
        }
    }
}

/// Evento de domínio: status do projeto alterado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatusChanged {
    pub project_id: ProjectId,
    pub from: ProjectStatus,
    pub to: ProjectStatus,
}

impl ProjectStatusChanged {
    pub fn new(project_id: ProjectId, from: ProjectStatus, to: ProjectStatus) -> Self {
        Self {
            project_id,
            from,
            to,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_archived_keeps_identity_and_timestamp() {
        let id = ProjectId::new_v4();
        let now = Utc::now();
        let event = ProjectArchived::new(id, now);
        assert_eq!(event.project_id, id);
        assert_eq!(event.archived_at, now);
    }

    #[test]
    fn project_status_changed_keeps_transition() {
        let event = ProjectStatusChanged::new(
            ProjectId::new_v4(),
            ProjectStatus::Planned,
            ProjectStatus::InProgress,
        );
        assert_eq!(event.from, ProjectStatus::Planned);
        assert_eq!(event.to, ProjectStatus::InProgress);
    }
}
