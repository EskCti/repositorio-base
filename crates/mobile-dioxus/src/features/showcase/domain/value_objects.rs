use shared_kernel::{DomainErrors, DomainResult, ValueObject};

pub const SHOWCASE_RELEASES: [&str; 5] = ["Mvp", "R1", "R2", "R3", "R4"];
pub const SHOWCASE_STATUSES: [&str; 3] = ["Planned", "InProgress", "Done"];

/// Número da ideia no intervalo 1..=24 (20 ideias + 4 passos da trilha Protheus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdeaNumber(u8);

impl IdeaNumber {
    pub fn try_new(value: u8) -> DomainResult<Self> {
        if (1..=24).contains(&value) {
            Ok(Self(value))
        } else {
            Err(DomainErrors::single(
                "Número de ideia inválido: use um valor entre 1 e 24.",
            ))
        }
    }

    pub fn try_parse(raw: &str) -> DomainResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainErrors::single("Informe o número da ideia."));
        }
        let value = trimmed.parse::<u8>().map_err(|_| {
            DomainErrors::single("Número de ideia inválido: use um valor entre 1 e 24.")
        })?;
        Self::try_new(value)
    }

    pub fn as_u8(&self) -> u8 {
        self.0
    }
}

impl ValueObject for IdeaNumber {}

/// Normaliza o filtro de release para o valor canônico aceito pela API.
pub fn normalize_release_filter(raw: Option<&str>) -> Option<String> {
    normalize_filter(raw, &["mvp", "r1", "r2", "r3", "r4"], &SHOWCASE_RELEASES)
}

/// Normaliza o filtro de status para o valor canônico aceito pela API.
pub fn normalize_status_filter(raw: Option<&str>) -> Option<String> {
    normalize_filter(raw, &["planned", "inprogress", "done"], &SHOWCASE_STATUSES)
}

fn normalize_filter(raw: Option<&str>, keys: &[&str], canonical: &[&str]) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized: String = trimmed
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-'))
        .collect();
    match keys.iter().position(|key| *key == normalized) {
        Some(index) => Some(canonical[index].to_string()),
        None => Some(trimmed.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idea_number_validates_range_and_parses_text() {
        assert_eq!(IdeaNumber::try_new(1).unwrap().as_u8(), 1);
        assert_eq!(IdeaNumber::try_new(20).unwrap().as_u8(), 20);
        assert_eq!(IdeaNumber::try_new(21).unwrap().as_u8(), 21);
        assert_eq!(IdeaNumber::try_new(24).unwrap().as_u8(), 24);
        assert!(IdeaNumber::try_new(0).is_err());
        assert!(IdeaNumber::try_new(25).is_err());

        assert_eq!(IdeaNumber::try_parse(" 4 ").unwrap().as_u8(), 4);
        assert_eq!(IdeaNumber::try_parse("21").unwrap().as_u8(), 21);
        assert_eq!(IdeaNumber::try_parse("24").unwrap().as_u8(), 24);
        assert_eq!(
            IdeaNumber::try_parse("").unwrap_err().as_slice()[0].message(),
            "Informe o número da ideia."
        );
        assert_eq!(
            IdeaNumber::try_parse("25").unwrap_err().as_slice()[0].message(),
            "Número de ideia inválido: use um valor entre 1 e 24."
        );
        assert!(IdeaNumber::try_parse("abc").is_err());
        assert!(IdeaNumber::try_parse("0").is_err());
    }

    #[test]
    fn filters_normalize_case_and_unknown_values_pass_through() {
        assert_eq!(normalize_release_filter(None), None);
        assert_eq!(normalize_release_filter(Some("  ")), None);
        assert_eq!(
            normalize_release_filter(Some("mvp")).as_deref(),
            Some("Mvp")
        );
        assert_eq!(
            normalize_release_filter(Some("MVP")).as_deref(),
            Some("Mvp")
        );
        assert_eq!(normalize_release_filter(Some("r1")).as_deref(), Some("R1"));
        assert_eq!(
            normalize_release_filter(Some("unknown")).as_deref(),
            Some("unknown")
        );

        assert_eq!(
            normalize_status_filter(Some("in_progress")).as_deref(),
            Some("InProgress")
        );
        assert_eq!(
            normalize_status_filter(Some("DONE")).as_deref(),
            Some("Done")
        );
        assert_eq!(
            normalize_status_filter(Some("planned")).as_deref(),
            Some("Planned")
        );
        assert_eq!(
            normalize_status_filter(Some("bogus")).as_deref(),
            Some("bogus")
        );
        assert_eq!(SHOWCASE_RELEASES.len(), 5);
        assert_eq!(SHOWCASE_STATUSES.len(), 3);
    }
}
