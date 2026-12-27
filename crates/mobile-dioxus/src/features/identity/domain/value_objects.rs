use shared_kernel::{DomainError, DomainErrors, DomainResult, ValueObject};

/// Nome de usuário com validação mínima de apresentação (2..=100 caracteres).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserName(String);

impl UserName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        if value.is_empty() {
            return Err(DomainErrors::single("Informe o nome."));
        }
        let length = value.chars().count();
        if !(2..=100).contains(&length) {
            return Err(DomainErrors::single(
                "O nome deve ter entre 2 e 100 caracteres.",
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for UserName {}

/// E-mail normalizado (trim + minúsculas) com validação básica de formato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress(String);

impl EmailAddress {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim().to_lowercase();
        if value.is_empty() {
            return Err(DomainErrors::single("Informe o e-mail."));
        }
        let has_whitespace = value.chars().any(char::is_whitespace);
        let mut parts = value.split('@');
        let local = parts.next().unwrap_or_default();
        let domain = parts.next().unwrap_or_default();
        let valid = value.len() <= 254
            && !has_whitespace
            && !local.is_empty()
            && !domain.is_empty()
            && domain.contains('.')
            && parts.next().is_none();
        if !valid {
            return Err(DomainErrors::single("Informe um e-mail válido."));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for EmailAddress {}

/// Credenciais de login validadas localmente (campos obrigatórios).
#[derive(Clone, PartialEq, Eq)]
pub struct LoginCredentials {
    email: String,
    password: String,
}

impl LoginCredentials {
    pub fn try_new(email: &str, password: &str) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();
        let email = email.trim();
        if email.is_empty() {
            errors.add(DomainError::validation("Informe o e-mail."));
        }
        if password.trim().is_empty() {
            errors.add(DomainError::validation("Informe a senha."));
        }
        if errors.is_empty() {
            Ok(Self {
                email: email.to_string(),
                password: password.to_string(),
            })
        } else {
            Err(errors)
        }
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

impl std::fmt::Debug for LoginCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginCredentials")
            .field("email", &self.email)
            .field("password", &"***")
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_name_trims_and_validates_range() {
        let name = UserName::try_new("  Ana Silva  ").unwrap();
        assert_eq!(name.as_str(), "Ana Silva");
        assert_eq!(
            UserName::try_new("   ").unwrap_err().as_slice()[0].message(),
            "Informe o nome."
        );
        assert_eq!(
            UserName::try_new("A").unwrap_err().as_slice()[0].message(),
            "O nome deve ter entre 2 e 100 caracteres."
        );
        let long = "a".repeat(101);
        assert!(UserName::try_new(&long).is_err());
        assert!(UserName::try_new(&"a".repeat(100)).is_ok());
    }

    #[test]
    fn email_normalizes_and_rejects_invalid() {
        let email = EmailAddress::try_new("  ANA@Example.COM ").unwrap();
        assert_eq!(email.as_str(), "ana@example.com");

        for raw in [
            "",
            "ana",
            "ana@",
            "@example.com",
            "ana@example",
            "a b@example.com",
            "a@b@c.com",
        ] {
            assert!(
                EmailAddress::try_new(raw).is_err(),
                "expected invalid: {raw}"
            );
        }
        assert_eq!(
            EmailAddress::try_new("").unwrap_err().as_slice()[0].message(),
            "Informe o e-mail."
        );
        assert_eq!(
            EmailAddress::try_new("bad").unwrap_err().as_slice()[0].message(),
            "Informe um e-mail válido."
        );
        let too_long = format!("{}@example.com", "a".repeat(250));
        assert!(EmailAddress::try_new(&too_long).is_err());
    }

    #[test]
    fn login_credentials_accumulate_blank_fields() {
        let credentials = LoginCredentials::try_new("  ana@example.com ", "secret").unwrap();
        assert_eq!(credentials.email(), "ana@example.com");
        assert_eq!(credentials.password(), "secret");
        assert!(!format!("{credentials:?}").contains("secret"));

        let errors = LoginCredentials::try_new(" ", " ").unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);
        assert_eq!(
            LoginCredentials::try_new("", "x").unwrap_err().as_slice()[0].message(),
            "Informe o e-mail."
        );
        assert_eq!(
            LoginCredentials::try_new("a@b.com", "")
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "Informe a senha."
        );
    }
}
