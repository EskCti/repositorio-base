use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};
use uuid::Uuid;

/// Identidade de `User` — wrapper tipado sobre `Uuid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(Uuid);

impl UserId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        Uuid::parse_str(raw)
            .map(Self)
            .map_err(|_| DomainErrors::single("invalid user id"))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for UserId {
    fn from(value: Uuid) -> Self {
        Self(value)
    }
}

impl ValueObject for UserId {}

/// Nome de exibição do usuário: `trim` + 2..=100 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserName(String);

impl UserName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        let length = value.chars().count();
        let mut errors = DomainErrors::new();

        if value.is_empty() {
            errors.add(DomainError::validation("name must not be blank"));
        }
        if length < 2 {
            errors.add(DomainError::validation(
                "name must have at least 2 characters",
            ));
        }
        if length > 100 {
            errors.add(DomainError::validation(
                "name must have at most 100 characters",
            ));
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for UserName {}

/// E-mail normalizado (`trim` + lowercase) com validação básica de formato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let normalized = raw.trim().to_lowercase();
        let mut errors = DomainErrors::new();

        if normalized.is_empty() {
            errors.add(DomainError::validation("email must not be blank"));
        } else if !is_valid_email(&normalized) {
            errors.add(DomainError::validation("invalid email format"));
        }

        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self(normalized))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for Email {}

fn is_valid_email(value: &str) -> bool {
    let mut parts = value.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();
    if parts.next().is_some() {
        return false;
    }
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !value.chars().any(char::is_whitespace)
}

/// Senha em texto puro — **nunca** persistida (RN-007).
///
/// Exige mínimo de 8 caracteres. O `Debug` é redigido para não vazar o valor em logs.
#[derive(Clone, PartialEq, Eq)]
pub struct RawPassword(String);

impl RawPassword {
    pub fn try_new(raw: impl Into<String>) -> DomainResult<Self> {
        let value = raw.into();
        if value.chars().count() < 8 {
            return Err(DomainErrors::single(
                "password must have at least 8 characters",
            ));
        }
        Ok(Self(value))
    }

    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for RawPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RawPassword(***)")
    }
}

impl ValueObject for RawPassword {}

/// Hash opaco de senha produzido pela porta `PasswordHasher` (RN-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn new(raw: impl Into<String>) -> DomainResult<Self> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(DomainErrors::single("password hash must not be empty"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for PasswordHash {}

/// Papel do usuário (RN-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Role {
    Admin,
    #[default]
    Member,
}

impl Role {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Ok(Self::Admin),
            "member" => Ok(Self::Member),
            _ => Err(DomainErrors::single("invalid role")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Member => "Member",
        }
    }
}

impl ValueObject for Role {}

/// Estado do usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserStatus {
    Active,
    Inactive,
}

impl UserStatus {
    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            _ => Err(DomainErrors::single("invalid user status")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Inactive => "Inactive",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }
}

impl ValueObject for UserStatus {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_id_supports_creation_parsing_and_display() {
        let id = UserId::new_v4();
        assert_eq!(id, UserId::from(*id.as_uuid()));
        assert_eq!(id.into_inner(), *id.as_uuid());
        assert_eq!(UserId::parse(&id.to_string()).unwrap(), id);
        assert!(UserId::parse("not-a-uuid").is_err());
    }

    #[test]
    fn user_name_trims_and_accepts_valid_range() {
        let name = UserName::try_new("  Ana  ").unwrap();
        assert_eq!(name.as_str(), "Ana");
    }

    #[test]
    fn user_name_accumulates_blank_and_short_errors() {
        let errors = UserName::try_new("   ").unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
    }

    #[test]
    fn user_name_rejects_too_long() {
        let too_long = "a".repeat(101);
        let errors = UserName::try_new(&too_long).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
        assert!(errors.as_slice()[0].message().contains("at most 100"));
    }

    #[test]
    fn email_normalizes_trim_and_case() {
        let email = Email::try_new("  Ana.Silva@Example.COM ").unwrap();
        assert_eq!(email.as_str(), "ana.silva@example.com");
    }

    #[test]
    fn email_rejects_blank_and_invalid_format() {
        assert!(Email::try_new("   ").unwrap_err().as_slice().len() == 1);
        assert!(Email::try_new("no-at-sign").is_err());
        assert!(Email::try_new("a@b").is_err());
        assert!(Email::try_new("a@@b.com").is_err());
        assert!(Email::try_new("a@.com").is_err());
        assert!(Email::try_new("a@b.").is_err());
        assert!(Email::try_new("a b@c.com").is_err());
        assert!(Email::try_new("a@b.com").is_ok());
    }

    #[test]
    fn raw_password_enforces_minimum_length_and_redacts_debug() {
        assert!(RawPassword::try_new("short").is_err());
        let password = RawPassword::try_new("longenough").unwrap();
        assert_eq!(password.expose_secret(), "longenough");
        assert_eq!(format!("{password:?}"), "RawPassword(***)");
    }

    #[test]
    fn password_hash_rejects_empty() {
        assert!(PasswordHash::new("   ").is_err());
        assert_eq!(PasswordHash::new("hash").unwrap().as_str(), "hash");
    }

    #[test]
    fn role_parsing_and_serialization() {
        assert_eq!(Role::parse(" Admin ").unwrap(), Role::Admin);
        assert_eq!(Role::parse("member").unwrap(), Role::Member);
        assert!(Role::parse("owner").is_err());
        assert_eq!(Role::Admin.as_str(), "Admin");
        assert_eq!(Role::Member.as_str(), "Member");
        assert_eq!(Role::default(), Role::Member);
        assert_eq!(serde_json::to_string(&Role::Admin).unwrap(), "\"Admin\"");
    }

    #[test]
    fn user_status_parsing_and_helpers() {
        assert_eq!(UserStatus::parse("ACTIVE").unwrap(), UserStatus::Active);
        assert_eq!(UserStatus::parse("inactive").unwrap(), UserStatus::Inactive);
        assert!(UserStatus::parse("disabled").is_err());
        assert_eq!(UserStatus::Active.as_str(), "Active");
        assert_eq!(UserStatus::Inactive.as_str(), "Inactive");
        assert!(UserStatus::Active.is_active());
        assert!(!UserStatus::Inactive.is_active());
    }
}
