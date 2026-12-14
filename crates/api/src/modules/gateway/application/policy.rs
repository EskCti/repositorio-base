//! Políticas de chaves, janela de rate limit e query canônica do Gateway.

use uuid::Uuid;

/// Segundos Unix atuais (UTC).
pub fn current_unix_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Início da janela fixa que contém `now`.
pub fn window_start(now: u64, window_seconds: u64) -> u64 {
    let window = window_seconds.max(1);
    now / window * window
}

/// Segundos até a próxima janela (valor do header `Retry-After`).
pub fn retry_after_seconds(window_seconds: u64, now: u64) -> u64 {
    let window = window_seconds.max(1);
    window - (now % window)
}

/// Chave de contagem de rate limit por usuário e janela.
pub fn rate_limit_key(sub: Uuid, window_start: u64) -> String {
    format!("gateway:rl:{sub}:{window_start}")
}

/// Normaliza a query string ordenando pares `chave=valor` (baixa cardinalidade).
pub fn canonical_query(raw: &str) -> String {
    let mut pairs: Vec<(&str, &str)> = raw
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| match part.split_once('=') {
            Some((key, value)) => (key, value),
            None => (part, ""),
        })
        .collect();
    pairs.sort_unstable();
    pairs
        .into_iter()
        .map(|(key, value)| {
            if value.is_empty() {
                key.to_string()
            } else {
                format!("{key}={value}")
            }
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// Chave de cache por rota lógica + query canônica.
pub fn cache_key(route: &str, query: &str) -> String {
    let canonical = canonical_query(query);
    if canonical.is_empty() {
        format!("gateway:cache:{route}")
    } else {
        format!("gateway:cache:{route}:{canonical}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_and_retry_helpers() {
        assert_eq!(window_start(125, 60), 120);
        assert_eq!(window_start(125, 0), 125);
        assert_eq!(retry_after_seconds(60, 125), 55);
        assert_eq!(retry_after_seconds(60, 120), 60);
        assert_eq!(retry_after_seconds(0, 120), 1);
        assert!(current_unix_seconds() > 0);
    }

    #[test]
    fn rate_limit_key_contains_user_and_window() {
        let sub = Uuid::nil();
        assert_eq!(
            rate_limit_key(sub, 120),
            "gateway:rl:00000000-0000-0000-0000-000000000000:120"
        );
    }

    #[test]
    fn canonical_query_sorts_and_normalizes_pairs() {
        assert_eq!(canonical_query(""), "");
        assert_eq!(canonical_query("b=2&a=1&flag"), "a=1&b=2&flag");
        assert_eq!(canonical_query("x=1&&x=1"), "x=1&x=1");
    }

    #[test]
    fn cache_key_changes_with_route_and_query() {
        assert_eq!(cache_key("orders", ""), "gateway:cache:orders");
        assert_eq!(
            cache_key("orders", "b=2&a=1"),
            "gateway:cache:orders:a=1&b=2"
        );
        assert_ne!(cache_key("orders", "a=1"), cache_key("customers", "a=1"));
    }
}
