use super::value_objects::Role;

/// Ações sensíveis controladas por RBAC (RN-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ListUsers,
    CreateUser,
    AssignRole,
    ManageOwnProfile,
    ChangeOwnPassword,
}

/// Política de autorização pura (sem I/O) — RN-006 / DEC-008.
///
/// Somente `admin` gerencia usuários/roles; qualquer usuário autenticado pode
/// gerenciar o próprio perfil e trocar a própria senha.
pub struct RbacPolicy;

impl RbacPolicy {
    pub fn can(role: Role, action: Action) -> bool {
        match action {
            Action::ListUsers | Action::CreateUser | Action::AssignRole => role == Role::Admin,
            Action::ManageOwnProfile | Action::ChangeOwnPassword => {
                matches!(role, Role::Admin | Role::Member)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_is_allowed_everywhere() {
        for action in [
            Action::ListUsers,
            Action::CreateUser,
            Action::AssignRole,
            Action::ManageOwnProfile,
            Action::ChangeOwnPassword,
        ] {
            assert!(RbacPolicy::can(Role::Admin, action), "{action:?}");
        }
    }

    #[test]
    fn member_is_denied_privileged_actions() {
        assert!(!RbacPolicy::can(Role::Member, Action::ListUsers));
        assert!(!RbacPolicy::can(Role::Member, Action::CreateUser));
        assert!(!RbacPolicy::can(Role::Member, Action::AssignRole));
    }

    #[test]
    fn member_can_manage_own_profile_and_password() {
        assert!(RbacPolicy::can(Role::Member, Action::ManageOwnProfile));
        assert!(RbacPolicy::can(Role::Member, Action::ChangeOwnPassword));
    }
}
