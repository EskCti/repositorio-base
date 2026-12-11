//! Enumerações e sumarizações de usuário espelhando o contrato da API.
//!
//! Nenhuma regra de negócio (RN-006/RBAC) é decidida aqui; `is_admin` serve
//! apenas para o guard/menu do cliente. A autorização real é do backend.

use serde::{Deserialize, Serialize};

/// Papel do usuário (RN-006). Espelha `Role` do backend (`Admin` | `Member`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Admin,
    #[default]
    Member,
}

impl Role {
    /// Interpreta o valor textual devolvido pela API (case-insensitive).
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Self::Admin,
            _ => Self::Member,
        }
    }

    /// Valor textual aceito pela API (`"Admin"` | `"Member"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Member => "Member",
        }
    }

    /// Rótulo amigável para a UI (pt-BR).
    pub fn label(&self) -> &'static str {
        match self {
            Self::Admin => "Administrador",
            Self::Member => "Membro",
        }
    }

    pub fn is_admin(&self) -> bool {
        matches!(self, Self::Admin)
    }

    /// Opções disponíveis para formulários (admin/member), na ordem de exibição.
    pub fn all() -> [Role; 2] {
        [Role::Member, Role::Admin]
    }
}

/// Status do usuário. Espelha `UserStatus` do backend (`Active` | `Inactive`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserStatus {
    #[default]
    Active,
    Inactive,
}

impl UserStatus {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "inactive" => Self::Inactive,
            _ => Self::Active,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Inactive => "Inactive",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Active => "Ativo",
            Self::Inactive => "Inativo",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }
}

/// Sumarização de usuário exposta em listagens e no perfil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub status: UserStatus,
}

/// Página de usuários retornada por `GET /api/users`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPage {
    pub items: Vec<UserSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_parsing_is_case_insensitive_and_defaults_to_member() {
        assert_eq!(Role::parse("Admin"), Role::Admin);
        assert_eq!(Role::parse("  admin "), Role::Admin);
        assert_eq!(Role::parse("member"), Role::Member);
        assert_eq!(Role::parse("unknown"), Role::Member);
        assert_eq!(Role::default(), Role::Member);
    }

    #[test]
    fn role_labels_and_flags() {
        assert_eq!(Role::Admin.as_str(), "Admin");
        assert_eq!(Role::Member.as_str(), "Member");
        assert!(Role::Admin.is_admin());
        assert!(!Role::Member.is_admin());
        assert_eq!(Role::all(), [Role::Member, Role::Admin]);
    }

    #[test]
    fn status_parsing_labels_and_flags() {
        assert_eq!(UserStatus::parse("Active"), UserStatus::Active);
        assert_eq!(UserStatus::parse("INACTIVE"), UserStatus::Inactive);
        assert_eq!(UserStatus::parse("other"), UserStatus::Active);
        assert_eq!(UserStatus::Active.as_str(), "Active");
        assert!(UserStatus::Active.is_active());
        assert!(!UserStatus::Inactive.is_active());
        assert_eq!(UserStatus::default(), UserStatus::Active);
    }
}
