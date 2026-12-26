//! Parser puro da exposição de texto Prometheus (EP-105).

use std::collections::BTreeMap;

/// Amostra individual da exposição Prometheus.
#[derive(Clone, Debug, PartialEq)]
pub struct MetricSample {
    pub name: String,
    pub labels: BTreeMap<String, String>,
    pub value: f64,
}

/// Faz o parse tolerante do texto Prometheus.
///
/// Ignora comentários, linhas vazias e linhas malformadas/desconhecidas;
/// decodifica escapes básicos de labels (`\\`, `\"`, `\n`).
pub fn parse_prometheus(input: &str) -> Vec<MetricSample> {
    input.lines().filter_map(parse_line).collect()
}

fn parse_line(raw: &str) -> Option<MetricSample> {
    let line = raw.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    if let Some(open) = line.find('{') {
        let name = line[..open].trim();
        if name.is_empty() {
            return None;
        }
        let after_open = &line[open + 1..];
        let close = find_label_end(after_open)?;
        let labels = parse_labels(&after_open[..close])?;
        let rest = after_open[close + 1..].trim();
        let value = parse_value(rest.split_whitespace().next()?)?;
        Some(MetricSample {
            name: name.to_string(),
            labels,
            value,
        })
    } else {
        let mut parts = line.split_whitespace();
        let name = parts.next()?;
        let value = parse_value(parts.next()?)?;
        Some(MetricSample {
            name: name.to_string(),
            labels: BTreeMap::new(),
            value,
        })
    }
}

fn parse_value(raw: &str) -> Option<f64> {
    raw.parse::<f64>().ok().filter(|value| value.is_finite())
}

fn find_label_end(input: &str) -> Option<usize> {
    let mut in_quotes = false;
    let mut escaped = false;
    for (index, character) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '}' if !in_quotes => return Some(index),
            _ => {}
        }
    }
    None
}

fn parse_labels(input: &str) -> Option<BTreeMap<String, String>> {
    let mut labels = BTreeMap::new();
    let mut chars = input.chars().peekable();
    loop {
        while matches!(chars.peek(), Some(character) if character.is_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            return Some(labels);
        }
        let mut key = String::new();
        while let Some(&character) = chars.peek() {
            if character == '=' || character == ',' {
                break;
            }
            key.push(character);
            chars.next();
        }
        let key = key.trim().to_string();
        if key.is_empty() {
            return None;
        }
        while matches!(chars.peek(), Some(character) if character.is_whitespace()) {
            chars.next();
        }
        if chars.next() != Some('=') {
            return None;
        }
        while matches!(chars.peek(), Some(character) if character.is_whitespace()) {
            chars.next();
        }
        if chars.next() != Some('"') {
            return None;
        }
        let mut value = String::new();
        let mut closed = false;
        while let Some(character) = chars.next() {
            match character {
                '\\' => match chars.next()? {
                    'n' => value.push('\n'),
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    other => {
                        value.push('\\');
                        value.push(other);
                    }
                },
                '"' => {
                    closed = true;
                    break;
                }
                other => value.push(other),
            }
        }
        if !closed {
            return None;
        }
        labels.insert(key, value);
        while matches!(chars.peek(), Some(character) if character.is_whitespace()) {
            chars.next();
        }
        match chars.next() {
            None => return Some(labels),
            Some(',') => continue,
            Some(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comments_labels_escapes_and_timestamps() {
        let text = r#"
# HELP http_requests_total total
# TYPE http_requests_total counter
http_requests_total{method="GET",route="/health",status="200"} 4
metric_without_labels 2.5 1700000000000
escaped{message="a\"b\\c\nd",empty=""} 1
"#;
        let samples = parse_prometheus(text);
        assert_eq!(samples.len(), 3);
        let first = &samples[0];
        assert_eq!(first.name, "http_requests_total");
        assert_eq!(first.labels.get("method").map(String::as_str), Some("GET"));
        assert_eq!(
            first.labels.get("route").map(String::as_str),
            Some("/health")
        );
        assert_eq!(first.labels.get("status").map(String::as_str), Some("200"));
        assert_eq!(first.value, 4.0);

        assert_eq!(samples[1].name, "metric_without_labels");
        assert!(samples[1].labels.is_empty());
        assert_eq!(samples[1].value, 2.5);

        let escaped = &samples[2];
        assert_eq!(
            escaped.labels.get("message").map(String::as_str),
            Some("a\"b\\c\nd")
        );
        assert_eq!(escaped.labels.get("empty").map(String::as_str), Some(""));
    }

    #[test]
    fn ignores_blank_comments_and_malformed_lines() {
        let text = r#"
   
# comment
metric{a="x", b="y"} 10
metric missing_value
metric{broken} 1
metric{a=unquoted} 1
metric{a="unterminated} 1
metric{label_no_value} 1
metric{a="x"} not_a_number
metric{a="x"} NaN
"#;
        let samples = parse_prometheus(text);
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].name, "metric");
        assert_eq!(samples[0].labels.len(), 2);
        assert_eq!(samples[0].labels.get("b").map(String::as_str), Some("y"));
        assert_eq!(samples[0].value, 10.0);
    }

    #[test]
    fn parses_labels_with_whitespace_and_trailing_comma_variants() {
        let samples = parse_prometheus("m{ a = \"1\" , b = \"2\" } 3");
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].labels.get("a").map(String::as_str), Some("1"));
        assert_eq!(samples[0].labels.get("b").map(String::as_str), Some("2"));

        let trailing = parse_prometheus("m{a=\"1\",} 3");
        assert_eq!(trailing.len(), 1);
        assert_eq!(trailing[0].labels.get("a").map(String::as_str), Some("1"));

        let malformed = parse_prometheus("m{a=\"1\",,b=\"2\"} 3");
        assert!(malformed.is_empty());
    }
}
