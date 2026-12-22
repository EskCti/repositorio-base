use crate::modules::identity::domain::Role;

/// Política local de autorização do módulo Feature Flags.
///
/// Somente `admin` pode criar, atualizar e arquivar flags; leitura, histórico e
/// avaliação ficam disponíveis a qualquer usuário autenticado.
pub struct FlagsPolicy;

impl FlagsPolicy {
    pub fn can_manage(role: Role) -> bool {
        role == Role::Admin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_admin_can_manage_flags() {
        assert!(FlagsPolicy::can_manage(Role::Admin));
        assert!(!FlagsPolicy::can_manage(Role::Member));
    }
}
