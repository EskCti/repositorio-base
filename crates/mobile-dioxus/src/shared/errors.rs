use shared_kernel::DomainErrors;

/// Converte a lista acumulada de erros de domínio em mensagens para a UI (RN-008).
pub fn error_messages(errors: &DomainErrors) -> Vec<String> {
    errors
        .iter()
        .map(|error| error.message().to_string())
        .collect()
}
