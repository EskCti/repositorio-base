//! Contexto W3C Trace Context (`traceparent`) e propagação task-local (EP-105).

use rand::RngCore;

const TRACEPARENT_VERSION: &str = "00";
const ZERO_PARENT_ID: &str = "0000000000000000";

/// Contexto de trace ativo de uma requisição/operação.
///
/// `trace_id` e `span_id` identificam o trace e o span corrente; `parent_id`
/// é o `parent-id` recebido no `traceparent` de entrada (zeros quando o
/// contexto foi gerado localmente); `flags` é o byte de flags em hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceContext {
    pub trace_id: String,
    pub span_id: String,
    pub parent_id: String,
    pub flags: String,
}

impl TraceContext {
    /// Gera um contexto W3C novo (trace-id/span-id aleatórios não nulos).
    pub fn generate() -> Self {
        let trace_id = generate_trace_id();
        let span_id = generate_span_id_excluding(None);
        Self {
            trace_id,
            span_id,
            parent_id: ZERO_PARENT_ID.to_string(),
            flags: "01".to_string(),
        }
    }

    /// Formata o `traceparent` de saída usando o span corrente como parent.
    pub fn traceparent(&self) -> String {
        format_traceparent(self)
    }
}

/// Faz o parse e validação estrita do header `traceparent`.
///
/// Aceita apenas versão `00`, 4 segmentos, IDs hexadecimais de 32/16
/// caracteres não nulos e flags de 2 hex. IDs em maiúsculas são
/// normalizados para minúsculas. Quando válido, gera um novo `span_id`
/// filho (diferente do `parent_id` recebido).
pub fn parse_traceparent(raw: &str) -> Option<TraceContext> {
    let trimmed = raw.trim();
    if trimmed.len() != 55 {
        return None;
    }
    let mut parts = trimmed.split('-');
    let version = parts.next()?;
    let trace_id = parts.next()?;
    let parent_id = parts.next()?;
    let flags = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    if !version.eq_ignore_ascii_case(TRACEPARENT_VERSION) {
        return None;
    }
    if trace_id.len() != 32 || !is_hex_non_zero(trace_id) {
        return None;
    }
    if parent_id.len() != 16 || !is_hex_non_zero(parent_id) {
        return None;
    }
    if flags.len() != 2 || !is_hex(flags) {
        return None;
    }
    let trace_id = trace_id.to_ascii_lowercase();
    let parent_id = parent_id.to_ascii_lowercase();
    let flags = flags.to_ascii_lowercase();
    let span_id = generate_span_id_excluding(Some(&parent_id));
    Some(TraceContext {
        trace_id,
        span_id,
        parent_id,
        flags,
    })
}

/// Formata o contexto no padrão W3C (`00-trace_id-span_id-flags`).
pub fn format_traceparent(context: &TraceContext) -> String {
    format!(
        "{}-{}-{}-{}",
        TRACEPARENT_VERSION, context.trace_id, context.span_id, context.flags
    )
}

fn is_hex(value: &str) -> bool {
    value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_hex_non_zero(value: &str) -> bool {
    is_hex(value) && value.bytes().any(|byte| byte != b'0')
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn random_hex_non_zero(bytes: usize) -> String {
    let mut rng = rand::thread_rng();
    loop {
        let mut buffer = vec![0u8; bytes];
        rng.fill_bytes(&mut buffer);
        let encoded = encode_hex(&buffer);
        if encoded.bytes().any(|byte| byte != b'0') {
            return encoded;
        }
    }
}

fn generate_trace_id() -> String {
    random_hex_non_zero(16)
}

fn generate_span_id_excluding(excluded: Option<&str>) -> String {
    loop {
        let candidate = random_hex_non_zero(8);
        if excluded != Some(candidate.as_str()) {
            return candidate;
        }
    }
}

tokio::task_local! {
    static CURRENT_TRACE_CONTEXT: TraceContext;
}

/// Executa um future associado ao contexto de trace informado.
pub async fn with_trace_context<F: std::future::Future>(
    context: TraceContext,
    future: F,
) -> F::Output {
    CURRENT_TRACE_CONTEXT.scope(context, future).await
}

/// Retorna o contexto de trace da tarefa corrente, se houver.
pub fn current_trace_context() -> Option<TraceContext> {
    CURRENT_TRACE_CONTEXT.try_with(Clone::clone).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";

    #[test]
    fn parses_valid_traceparent_and_creates_child_span() {
        let context = parse_traceparent(VALID).expect("valid");
        assert_eq!(context.trace_id, "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_eq!(context.parent_id, "00f067aa0ba902b7");
        assert_eq!(context.flags, "01");
        assert_eq!(context.span_id.len(), 16);
        assert!(is_hex_non_zero(&context.span_id));
        assert_ne!(context.span_id, context.parent_id);
    }

    #[test]
    fn normalizes_uppercase_values_to_lowercase() {
        let uppercase = "00-4BF92F3577B34DA6A3CE929D0E0E4736-00F067AA0BA902B7-0A";
        let context = parse_traceparent(uppercase).expect("uppercase valid");
        assert_eq!(context.trace_id, "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_eq!(context.parent_id, "00f067aa0ba902b7");
        assert_eq!(context.flags, "0a");
    }

    #[test]
    fn rejects_invalid_traceparents() {
        let cases = [
            "",
            "   ",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01-extra",
            "01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
            "ff-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
            "00-00000000000000000000000000000000-00f067aa0ba902b7-01",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-0000000000000000-01",
            "00-4bf92f3577b34da6a3ce929d0e0e473g-00f067aa0ba902b7-01",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-0z",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-0",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-001",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-",
            "00--00f067aa0ba902b7-01",
        ];
        for case in cases {
            assert!(
                parse_traceparent(case).is_none(),
                "case should be invalid: {case:?}"
            );
        }
    }

    #[test]
    fn generate_produces_valid_non_zero_contexts() {
        let first = TraceContext::generate();
        let second = TraceContext::generate();
        assert_eq!(first.trace_id.len(), 32);
        assert!(is_hex_non_zero(&first.trace_id));
        assert_eq!(first.span_id.len(), 16);
        assert!(is_hex_non_zero(&first.span_id));
        assert_eq!(first.flags, "01");
        assert_eq!(first.parent_id, ZERO_PARENT_ID);
        assert_ne!(first, second);
        let reparsed = parse_traceparent(&first.traceparent()).expect("round trip valid");
        assert_eq!(reparsed.trace_id, first.trace_id);
        assert_eq!(reparsed.parent_id, first.span_id);
        assert_ne!(reparsed.span_id, first.span_id);
    }

    #[test]
    fn format_round_trips_trace_id_and_flags() {
        let context = parse_traceparent(VALID).expect("valid");
        let outgoing = format_traceparent(&context);
        assert_eq!(
            outgoing,
            format!("00-4bf92f3577b34da6a3ce929d0e0e4736-{}-01", context.span_id)
        );
        let next = parse_traceparent(&outgoing).expect("outgoing valid");
        assert_eq!(next.trace_id, context.trace_id);
        assert_eq!(next.parent_id, context.span_id);
        assert_eq!(next.flags, "01");
    }

    #[test]
    fn task_local_scope_isolates_context() {
        assert!(current_trace_context().is_none());
        let context = parse_traceparent(VALID).expect("valid");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let observed = runtime.block_on(with_trace_context(context.clone(), async {
            current_trace_context()
        }));
        assert_eq!(observed, Some(context));
        assert!(current_trace_context().is_none());
    }
}
