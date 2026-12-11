use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::identity::domain::ports::{Page, UserSummary};
use crate::modules::identity::domain::User;

/// Contrato de entrada do registro público (self-service cria sempre `Member`).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RegisterInDTO {
    pub name: String,
    pub email: String,
    pub password: String,
}

/// Contrato de entrada do login.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct LoginInDTO {
    pub email: String,
    pub password: String,
}

/// Usuário exposto pela API (nunca inclui `password_hash`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserOutDTO {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub created_at: String,
}

/// Resposta de autenticação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuthTokenOutDTO {
    pub token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserOutDTO,
}

/// Criação de usuário por admin (permite escolher o papel).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateUserInDTO {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: String,
}

/// Alteração de papel por admin.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AssignRoleInDTO {
    pub role: String,
}

/// Atualização do próprio perfil.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateProfileInDTO {
    pub name: String,
    pub email: String,
}

/// Troca da própria senha.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ChangePasswordInDTO {
    pub current_password: String,
    pub new_password: String,
}

/// Página de usuários retornada pela listagem admin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserPageOutDTO {
    pub items: Vec<UserOutDTO>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl UserOutDTO {
    pub fn from_user(user: &User) -> Self {
        Self {
            id: user.id().to_string(),
            name: user.name().as_str().to_string(),
            email: user.email().as_str().to_string(),
            role: user.role().as_str().to_string(),
            status: user.status().as_str().to_string(),
            created_at: user.created_at().to_rfc3339(),
        }
    }

    pub fn from_summary(summary: &UserSummary) -> Self {
        Self {
            id: summary.id.to_string(),
            name: summary.name.clone(),
            email: summary.email.clone(),
            role: summary.role.as_str().to_string(),
            status: summary.status.as_str().to_string(),
            created_at: String::new(),
        }
    }
}

impl UserPageOutDTO {
    pub fn from_page(page: Page<UserSummary>) -> Self {
        Self {
            items: page.items.iter().map(UserOutDTO::from_summary).collect(),
            page: page.page,
            per_page: page.per_page,
            total: page.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::domain::ports::Page;
    use crate::modules::identity::domain::{
        Email, PasswordHash, Role, UserId, UserName, UserStatus,
    };
    use chrono::Utc;

    fn sample_user() -> User {
        User::restore(
            UserId::new_v4(),
            UserName::try_new("Ana Silva").unwrap(),
            Email::try_new("ana@example.com").unwrap(),
            PasswordHash::new("hash").unwrap(),
            Role::Admin,
            UserStatus::Active,
            Utc::now(),
        )
    }

    #[test]
    fn user_out_maps_domain_user() {
        let user = sample_user();
        let out = UserOutDTO::from_user(&user);
        assert_eq!(out.id, user.id().to_string());
        assert_eq!(out.name, "Ana Silva");
        assert_eq!(out.email, "ana@example.com");
        assert_eq!(out.role, "Admin");
        assert_eq!(out.status, "Active");
        assert!(!out.created_at.is_empty());
    }

    #[test]
    fn user_out_maps_summary_and_page() {
        let summary = UserSummary {
            id: uuid::Uuid::new_v4(),
            name: "Bob".into(),
            email: "bob@example.com".into(),
            role: Role::Member,
            status: UserStatus::Inactive,
        };
        let out = UserOutDTO::from_summary(&summary);
        assert_eq!(out.name, "Bob");
        assert_eq!(out.role, "Member");
        assert_eq!(out.status, "Inactive");

        let page = UserPageOutDTO::from_page(Page::new(vec![summary], 1, 20, 1));
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 20);
        assert_eq!(page.total, 1);
    }
}
