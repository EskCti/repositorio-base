//! Erro de API normalizado para o cliente.
//!
//! Preserva o contrato `{ "errors": ["...", "..."] }` (RN-008): a lista
//! completa de mensagens nunca é colapsada em `errors[0]`.

use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, DomainErrors};

/// Erro devolvido pelo backend, com status HTTP e lista completa de mensagens.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub errors: Vec<String>,
    pub status: u16,
}

impl ApiError {
    pub fn new(status: u16, errors: Vec<String>) -> Self {
        Self { errors, status }
    }

    pub fn single(status: u16, message: impl Into<String>) -> Self {
        Self {
            errors: vec![message.into()],
            status,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn is_forbidden(&self) -> bool {
        self.status == 403
    }

    /// Converte a lista completa para `DomainErrors`, preservando cada mensagem.
    ///
    /// Sem mensagens, gera um erro genérico com o status para não esconder a
    /// falha. Nunca retorna apenas o primeiro item.
    pub fn into_domain_errors(self) -> DomainErrors {
        if self.errors.is_empty() {
            DomainErrors::from(vec![DomainError::external(format!("HTTP {}", self.status))])
        } else {
            self.errors
                .into_iter()
                .map(DomainError::external)
                .collect::<Vec<_>>()
                .into()
        }
    }
}

impl From<ApiError> for DomainErrors {
    fn from(error: ApiError) -> Self {
        error.into_domain_errors()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_full_error_list() {
        let api = ApiError::new(400, vec!["a".into(), "b".into(), "c".into()]);
        let messages: Vec<String> = api
            .clone()
            .into_domain_errors()
            .into_iter()
            .map(|e| e.message().to_string())
            .collect();
        assert_eq!(messages, vec!["a", "b", "c"]);
        assert!(!api.is_empty());
        assert!(!api.is_forbidden());
    }

    #[test]
    fn empty_list_falls_back_to_status_message() {
        let api = ApiError::new(500, Vec::new());
        assert!(api.is_empty());
        let messages: Vec<String> = api
            .into_domain_errors()
            .into_iter()
            .map(|e| e.message().to_string())
            .collect();
        assert_eq!(messages, vec!["HTTP 500"]);
    }

    #[test]
    fn forbidden_and_from_impl() {
        let api = ApiError::single(403, "forbidden");
        assert!(api.is_forbidden());
        let errors: DomainErrors = api.into();
        assert_eq!(errors.as_slice().len(), 1);
    }
}
