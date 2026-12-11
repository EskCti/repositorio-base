//! Camada de aplicação do BC-03 Identity (use cases, queries e DTOs).

pub mod assign_role;
pub mod change_password;
pub mod create_user;
pub mod dto;
pub mod login;
pub mod queries;
pub mod register_user;
pub mod update_profile;

#[cfg(test)]
pub mod test_support;

use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::{Email, RawPassword, UserName};

/// Constrói os VOs de nome/e-mail/senha acumulando **todos** os erros (RN-008/RN-009).
pub(crate) fn parse_name_email_password(
    name: &str,
    email: &str,
    password: &str,
) -> DomainResult<(UserName, Email, RawPassword)> {
    let mut errors = DomainErrors::new();

    let name_vo = match UserName::try_new(name) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    };
    let email_vo = match Email::try_new(email) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    };
    let password_vo = match RawPassword::try_new(password) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    };

    match (name_vo, email_vo, password_vo) {
        (Some(name), Some(email), Some(password)) => Ok((name, email, password)),
        _ => Err(errors),
    }
}

/// Constrói duas senhas (atual/nova) acumulando os erros de ambas.
pub(crate) fn parse_passwords(
    current: &str,
    new_password: &str,
) -> DomainResult<(RawPassword, RawPassword)> {
    let mut errors = DomainErrors::new();

    let current_vo = match RawPassword::try_new(current) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    };
    let new_vo = match RawPassword::try_new(new_password) {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    };

    match (current_vo, new_vo) {
        (Some(current), Some(new_password)) => Ok((current, new_password)),
        _ => Err(errors),
    }
}

pub(crate) fn email_already_exists() -> DomainErrors {
    DomainErrors::single("email already exists")
}

pub(crate) fn forbidden() -> DomainErrors {
    DomainErrors::single("forbidden")
}

pub(crate) fn user_not_found() -> DomainErrors {
    DomainErrors::single("user not found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_name_email_password_returns_all_valid_values() {
        let (name, email, password) =
            parse_name_email_password("Ana", "Ana@Example.com", "password123").unwrap();
        assert_eq!(name.as_str(), "Ana");
        assert_eq!(email.as_str(), "ana@example.com");
        assert_eq!(password.expose_secret(), "password123");
    }

    #[test]
    fn parse_name_email_password_accumulates_every_error() {
        let errors = parse_name_email_password("", "invalid", "short").unwrap_err();
        // name: blank + min length (2) · email: invalid format (1) · password: too short (1)
        assert_eq!(errors.as_slice().len(), 4);
    }

    #[test]
    fn parse_passwords_accumulates_errors() {
        assert!(parse_passwords("okpassword", "okpassword").is_ok());
        assert_eq!(
            parse_passwords("short", "short")
                .unwrap_err()
                .as_slice()
                .len(),
            2
        );
    }

    #[test]
    fn error_helpers_build_expected_messages() {
        assert_eq!(
            email_already_exists().as_slice()[0].message(),
            "email already exists"
        );
        assert_eq!(forbidden().as_slice()[0].message(), "forbidden");
        assert_eq!(user_not_found().as_slice()[0].message(), "user not found");
    }
}
