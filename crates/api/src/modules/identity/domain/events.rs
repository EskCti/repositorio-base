use super::value_objects::{Role, UserId};

/// Evento interno (sem broker): usuário registrado — usado para auditoria/observabilidade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRegistered {
    pub user_id: UserId,
    pub role: Role,
}

impl UserRegistered {
    pub fn new(user_id: UserId, role: Role) -> Self {
        Self { user_id, role }
    }
}

/// Evento interno (sem broker): role alterada — usado para auditoria/observabilidade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleChanged {
    pub user_id: UserId,
    pub from: Role,
    pub to: Role,
}

impl RoleChanged {
    pub fn new(user_id: UserId, from: Role, to: Role) -> Self {
        Self { user_id, from, to }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_registered_event_keeps_identity_and_role() {
        let id = UserId::new_v4();
        let event = UserRegistered::new(id, Role::Member);
        assert_eq!(event.user_id, id);
        assert_eq!(event.role, Role::Member);
    }

    #[test]
    fn role_changed_event_keeps_transition() {
        let id = UserId::new_v4();
        let event = RoleChanged::new(id, Role::Member, Role::Admin);
        assert_eq!(event.user_id, id);
        assert_eq!(event.from, Role::Member);
        assert_eq!(event.to, Role::Admin);
    }
}
