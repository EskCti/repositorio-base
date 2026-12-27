use shared_kernel::{combine2, DomainResult};

use super::value_objects::{EmailAddress, UserName};

/// Usuário autenticado na sessão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentUser {
    id: String,
    name: String,
    email: String,
    role: String,
}

impl CurrentUser {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        email: impl Into<String>,
        role: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            email: email.into(),
            role: role.into(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn role(&self) -> &str {
        &self.role
    }
}

/// Sessão autenticada (token + usuário).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    token: String,
    token_type: String,
    expires_in: i64,
    user: CurrentUser,
}

impl AuthSession {
    pub fn new(
        token: impl Into<String>,
        token_type: impl Into<String>,
        expires_in: i64,
        user: CurrentUser,
    ) -> Self {
        Self {
            token: token.into(),
            token_type: token_type.into(),
            expires_in,
            user,
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn token_type(&self) -> &str {
        &self.token_type
    }

    pub fn expires_in(&self) -> i64 {
        self.expires_in
    }

    pub fn user(&self) -> &CurrentUser {
        &self.user
    }

    pub fn with_user(mut self, user: CurrentUser) -> Self {
        self.user = user;
        self
    }
}

/// Perfil detalhado do usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    id: String,
    name: String,
    email: String,
    role: String,
    status: String,
    created_at: String,
}

impl UserProfile {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        email: impl Into<String>,
        role: impl Into<String>,
        status: impl Into<String>,
        created_at: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            email: email.into(),
            role: role.into(),
            status: status.into(),
            created_at: created_at.into(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn role(&self) -> &str {
        &self.role
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    pub fn to_current_user(&self) -> CurrentUser {
        CurrentUser::new(
            self.id.clone(),
            self.name.clone(),
            self.email.clone(),
            self.role.clone(),
        )
    }
}

/// Dados validados de atualização de perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfileDraft {
    name: UserName,
    email: EmailAddress,
}

impl UserProfileDraft {
    pub fn try_new(name: &str, email: &str) -> DomainResult<Self> {
        let (name, email) = combine2(UserName::try_new(name), EmailAddress::try_new(email))?;
        Ok(Self { name, email })
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_draft_accumulates_field_errors() {
        let draft = UserProfileDraft::try_new("Ana", "ANA@example.com").unwrap();
        assert_eq!(draft.name().as_str(), "Ana");
        assert_eq!(draft.email().as_str(), "ana@example.com");

        let errors = UserProfileDraft::try_new("", "bad").unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[test]
    fn session_and_profile_accessors() {
        let user = CurrentUser::new("u1", "Ana", "ana@example.com", "Member");
        assert_eq!(user.id(), "u1");
        assert_eq!(user.name(), "Ana");
        assert_eq!(user.email(), "ana@example.com");
        assert_eq!(user.role(), "Member");

        let session = AuthSession::new("tok", "Bearer", 3600, user.clone());
        assert_eq!(session.token(), "tok");
        assert_eq!(session.token_type(), "Bearer");
        assert_eq!(session.expires_in(), 3600);
        assert_eq!(session.user(), &user);

        let updated_user = CurrentUser::new("u1", "Ana Maria", "ana@example.com", "Admin");
        let updated = session.with_user(updated_user.clone());
        assert_eq!(updated.user(), &updated_user);

        let profile = UserProfile::new(
            "u1",
            "Ana Maria",
            "ana@example.com",
            "Admin",
            "Active",
            "2026-01-01T00:00:00Z",
        );
        assert_eq!(profile.id(), "u1");
        assert_eq!(profile.name(), "Ana Maria");
        assert_eq!(profile.email(), "ana@example.com");
        assert_eq!(profile.role(), "Admin");
        assert_eq!(profile.status(), "Active");
        assert_eq!(profile.created_at(), "2026-01-01T00:00:00Z");
        assert_eq!(profile.to_current_user(), updated_user);
    }
}
