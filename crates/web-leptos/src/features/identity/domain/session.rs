//! Sessão autenticada mantida no cliente (token + identidade mínima).

use serde::{Deserialize, Serialize};

use super::user::Role;

/// Sessão de autenticação do operador.
///
/// O `token` é o JWT emitido por `POST /api/auth/login`. Ele é guardado apenas
/// em memória (`SessionContext`) e no `localStorage` (para reidratar recargas);
/// a senha nunca é armazenada (RN-007).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub token: String,
    pub user_id: String,
    pub name: String,
    pub role: Role,
}

impl AuthSession {
    pub fn new(
        token: impl Into<String>,
        user_id: impl Into<String>,
        name: impl Into<String>,
        role: Role,
    ) -> Self {
        Self {
            token: token.into(),
            user_id: user_id.into(),
            name: name.into(),
            role,
        }
    }

    /// Guard de menu/rota `/users*`: apenas `Admin` (RN-006).
    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_exposes_role_guard() {
        let admin = AuthSession::new("t", "1", "Ana", Role::Admin);
        let member = AuthSession::new("t", "2", "Bob", Role::Member);
        assert!(admin.is_admin());
        assert!(!member.is_admin());
        assert_eq!(admin.name, "Ana");
        assert_eq!(member.user_id, "2");
    }
}
