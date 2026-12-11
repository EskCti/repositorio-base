use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct DomainError(pub String);

impl DomainError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    pub fn message(&self) -> &str {
        &self.0
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(message)
    }

    pub fn external(message: impl Into<String>) -> Self {
        Self::new(message)
    }
}

/// Coleção de erros de domínio acumulados (RN-008).
///
/// O domínio nunca descarta o primeiro erro: `DomainErrors` mantém a
/// **lista completa** para que controllers/devem expor `{ "errors": [...] }`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DomainErrors(pub Vec<DomainError>);

impl DomainErrors {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn single(message: impl Into<String>) -> Self {
        Self(vec![DomainError::new(message)])
    }

    pub fn add(&mut self, error: DomainError) {
        self.0.push(error);
    }

    pub fn extend(&mut self, other: DomainErrors) {
        self.0.extend(other.0);
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_slice(&self) -> &[DomainError] {
        self.0.as_slice()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, DomainError> {
        self.0.iter()
    }

    pub fn into_inner(self) -> Vec<DomainError> {
        self.0
    }
}

impl From<DomainError> for DomainErrors {
    fn from(error: DomainError) -> Self {
        Self(vec![error])
    }
}

impl From<Vec<DomainError>> for DomainErrors {
    fn from(errors: Vec<DomainError>) -> Self {
        Self(errors)
    }
}

impl IntoIterator for DomainErrors {
    type Item = DomainError;
    type IntoIter = std::vec::IntoIter<DomainError>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("domain: {0}")]
    Domain(#[from] DomainError),
    #[error("not found")]
    NotFound,
    #[error("internal: {0}")]
    Internal(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_error_constructors_and_message() {
        let a = DomainError::new("boom");
        let b = DomainError::validation("invalid");
        let c = DomainError::external("upstream");
        assert_eq!(a.message(), "boom");
        assert_eq!(b.message(), "invalid");
        assert_eq!(c.message(), "upstream");
        assert_eq!(a.to_string(), "boom");
    }

    #[test]
    fn domain_errors_accumulate_instead_of_short_circuit() {
        let mut errors = DomainErrors::new();
        assert!(errors.is_empty());
        errors.add(DomainError::validation("e1"));
        errors.add(DomainError::validation("e2"));
        assert!(!errors.is_empty());
        assert_eq!(errors.as_slice().len(), 2);
        assert_eq!(errors.iter().count(), 2);
        assert_eq!(
            errors.iter().map(DomainError::message).collect::<Vec<_>>(),
            vec!["e1", "e2"]
        );
    }

    #[test]
    fn domain_errors_extend_merges_lists() {
        let mut errors = DomainErrors::single("e1");
        errors.extend(DomainErrors::single("e2"));
        assert_eq!(
            errors.into_inner(),
            vec![DomainError::new("e1"), DomainError::new("e2")]
        );
    }

    #[test]
    fn domain_errors_from_impls() {
        let from_error: DomainErrors = DomainError::new("x").into();
        assert_eq!(from_error.as_slice(), &[DomainError::new("x")]);

        let from_vec: DomainErrors = vec![DomainError::new("a"), DomainError::new("b")].into();
        assert_eq!(from_vec.as_slice().len(), 2);
    }

    #[test]
    fn domain_errors_into_iterator_moves_all_errors() {
        let errors = DomainErrors::from(vec![
            DomainError::new("a"),
            DomainError::new("b"),
            DomainError::new("c"),
        ]);
        let collected: Vec<DomainError> = errors.into_iter().collect();
        assert_eq!(collected.len(), 3);
    }

    #[test]
    fn app_error_variants_display() {
        assert_eq!(AppError::NotFound.to_string(), "not found");
        assert_eq!(
            AppError::Internal("db down".into()).to_string(),
            "internal: db down"
        );
        let from_domain: AppError = DomainError::new("bad").into();
        assert_eq!(from_domain.to_string(), "domain: bad");
    }
}
