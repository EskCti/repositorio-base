use serde::{Deserialize, Serialize};

use super::super::domain::{AuthSession, CurrentUser, UserProfile, UserProfileDraft};

/// Contrato de entrada do login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginInDTO {
    pub email: String,
    pub password: String,
}

/// Usuário exposto pela API.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UserOutDTO {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: String,
}

/// Resposta de autenticação.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AuthTokenOutDTO {
    pub token: String,
    #[serde(default)]
    pub token_type: String,
    #[serde(default)]
    pub expires_in: i64,
    pub user: UserOutDTO,
}

/// Contrato de entrada da atualização de perfil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateProfileInDTO {
    pub name: String,
    pub email: String,
}

impl From<&UserOutDTO> for CurrentUser {
    fn from(dto: &UserOutDTO) -> Self {
        Self::new(
            dto.id.clone(),
            dto.name.clone(),
            dto.email.clone(),
            dto.role.clone(),
        )
    }
}

impl From<&UserOutDTO> for UserProfile {
    fn from(dto: &UserOutDTO) -> Self {
        Self::new(
            dto.id.clone(),
            dto.name.clone(),
            dto.email.clone(),
            dto.role.clone(),
            dto.status.clone(),
            dto.created_at.clone(),
        )
    }
}

impl From<&AuthTokenOutDTO> for AuthSession {
    fn from(dto: &AuthTokenOutDTO) -> Self {
        Self::new(
            dto.token.clone(),
            dto.token_type.clone(),
            dto.expires_in,
            CurrentUser::from(&dto.user),
        )
    }
}

impl From<&UserProfileDraft> for UpdateProfileInDTO {
    fn from(draft: &UserProfileDraft) -> Self {
        Self {
            name: draft.name().as_str().to_string(),
            email: draft.email().as_str().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_token_dto_deserializes_real_payload_and_maps_to_domain() {
        let raw = r#"{
            "token": "jwt-token",
            "token_type": "Bearer",
            "expires_in": 3600,
            "user": {
                "id": "u1",
                "name": "Ana",
                "email": "ana@example.com",
                "role": "Member",
                "status": "Active",
                "created_at": "2026-01-01T00:00:00Z"
            }
        }"#;
        let dto: AuthTokenOutDTO = serde_json::from_str(raw).unwrap();
        let session = AuthSession::from(&dto);
        assert_eq!(session.token(), "jwt-token");
        assert_eq!(session.token_type(), "Bearer");
        assert_eq!(session.expires_in(), 3600);
        assert_eq!(session.user().id(), "u1");
        assert_eq!(session.user().name(), "Ana");
        assert_eq!(session.user().email(), "ana@example.com");
        assert_eq!(session.user().role(), "Member");

        let profile = UserProfile::from(&dto.user);
        assert_eq!(profile.status(), "Active");
        assert_eq!(profile.created_at(), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn dtos_support_defaults_and_serialize_requests() {
        let token: AuthTokenOutDTO = serde_json::from_str(
            r#"{"token":"t","user":{"id":"1","name":"N","email":"e","role":"Admin"}}"#,
        )
        .unwrap();
        assert_eq!(token.token_type, "");
        assert_eq!(token.expires_in, 0);
        assert_eq!(token.user.status, "");
        assert_eq!(token.user.created_at, "");

        let login = LoginInDTO {
            email: "ana@example.com".into(),
            password: "secret".into(),
        };
        let json = serde_json::to_value(&login).unwrap();
        assert_eq!(json["email"], "ana@example.com");
        assert_eq!(json["password"], "secret");

        let draft = UserProfileDraft::try_new("Ana", "ANA@example.com").unwrap();
        let update = UpdateProfileInDTO::from(&draft);
        assert_eq!(update.name, "Ana");
        assert_eq!(update.email, "ana@example.com");
    }
}
