//! Filtros e formulários de Feature Flags no cliente.

/// Filtro/paginação da listagem (`GET /api/flags`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlagFilter {
    pub environment: Option<String>,
    pub status: Option<String>,
    pub q: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl FlagFilter {
    pub fn new(
        environment: Option<String>,
        status: Option<String>,
        q: Option<String>,
        page: u32,
        per_page: u32,
    ) -> Self {
        Self {
            environment,
            status,
            q,
            page,
            per_page,
        }
    }
}

/// Dados do formulário de criação de flag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateFlagForm {
    pub key: String,
    pub environment: String,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub rollout_percentage: i64,
    pub target_subjects: Vec<String>,
}

/// Alterações parciais do formulário de edição de flag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateFlagForm {
    pub name: Option<String>,
    pub description: Option<String>,
    pub enabled: Option<bool>,
    pub rollout_percentage: Option<i64>,
    pub target_subjects: Option<Vec<String>>,
}

/// Converte texto separado por vírgulas/quebras de linha em lista de subjects.
pub fn parse_subjects(raw: &str) -> Vec<String> {
    raw.split([',', '\n'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

/// Converte a lista de subjects em texto editável (separado por vírgulas).
pub fn subjects_to_text(subjects: &[String]) -> String {
    subjects.join(", ")
}

/// Normaliza um filtro de texto opcional (trim + vazio vira `None`).
pub fn optional_filter(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_subjects_trims_drops_blanks_and_supports_lines() {
        assert_eq!(
            parse_subjects(" alice , bob\ncarol, ,  "),
            vec!["alice", "bob", "carol"]
        );
        assert!(parse_subjects("  \n , ").is_empty());
        assert_eq!(
            subjects_to_text(&["alice".into(), "bob".into()]),
            "alice, bob"
        );
        assert_eq!(subjects_to_text(&[]), "");
    }

    #[test]
    fn optional_filter_and_filter_constructor() {
        assert_eq!(optional_filter("  "), None);
        assert_eq!(optional_filter(" prod "), Some("prod".into()));
        let filter = FlagFilter::new(
            Some("production".into()),
            Some("active".into()),
            Some("checkout".into()),
            2,
            10,
        );
        assert_eq!(filter.page, 2);
        assert_eq!(filter.per_page, 10);
        assert_eq!(filter.q.as_deref(), Some("checkout"));
        assert_eq!(FlagFilter::default().page, 0);
    }
}
