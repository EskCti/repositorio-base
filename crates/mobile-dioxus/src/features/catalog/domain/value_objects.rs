use chrono::NaiveDate;
use shared_kernel::{DomainErrors, DomainResult, ValueObject};

pub const PROJECT_STATUS_FILTERS: [&str; 5] = [
    "Planned",
    "InProgress",
    "Completed",
    "Cancelled",
    "Archived",
];

pub const PROJECT_STATUS_EDIT_OPTIONS: [&str; 4] =
    ["Planned", "InProgress", "Completed", "Cancelled"];

pub fn is_archived_status(status: &str) -> bool {
    status.trim().eq_ignore_ascii_case("archived")
}

/// Normaliza o filtro de status para o valor canônico aceito pela API.
pub fn normalize_status_filter(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized: String = trimmed
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-'))
        .collect();
    let canonical = match normalized.as_str() {
        "planned" => "Planned",
        "inprogress" => "InProgress",
        "completed" => "Completed",
        "cancelled" => "Cancelled",
        "archived" => "Archived",
        _ => trimmed,
    };
    Some(canonical.to_string())
}

/// Nome de projeto validado para apresentação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

impl ProjectName {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        if value.is_empty() {
            return Err(DomainErrors::single("Informe o nome do projeto."));
        }
        if value.chars().count() > 120 {
            return Err(DomainErrors::single(
                "O nome do projeto deve ter no máximo 120 caracteres.",
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for ProjectName {}

/// Identificador do owner (validação mínima de obrigatoriedade).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerId(String);

impl OwnerId {
    pub fn try_new(raw: &str) -> DomainResult<Self> {
        let value = raw.trim();
        if value.is_empty() {
            return Err(DomainErrors::single("Informe o owner do projeto."));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ValueObject for OwnerId {}

/// Dados validados do formulário de projeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDraft {
    name: ProjectName,
    description: String,
    start: Option<String>,
    end: Option<String>,
    owner_id: OwnerId,
    status: Option<String>,
}

impl ProjectDraft {
    pub fn try_new(
        name: &str,
        description: &str,
        start: &str,
        end: &str,
        owner_id: &str,
        status: Option<&str>,
    ) -> DomainResult<Self> {
        let mut errors = DomainErrors::new();

        let name = collect(ProjectName::try_new(name), &mut errors);
        let owner_id = collect(OwnerId::try_new(owner_id), &mut errors);
        let period = match parse_period(start, end) {
            Ok(period) => Some(period),
            Err(found) => {
                errors.extend(found);
                None
            }
        };

        if !errors.is_empty() {
            return Err(errors);
        }

        match (name, owner_id, period) {
            (Some(name), Some(owner_id), Some((start, end))) => Ok(Self {
                name,
                description: description.trim().to_string(),
                start,
                end,
                owner_id,
                status: status
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string),
            }),
            _ => Err(DomainErrors::single("Projeto inválido.")),
        }
    }

    pub fn name(&self) -> &ProjectName {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn start(&self) -> Option<&str> {
        self.start.as_deref()
    }

    pub fn end(&self) -> Option<&str> {
        self.end.as_deref()
    }

    pub fn owner_id(&self) -> &OwnerId {
        &self.owner_id
    }

    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }
}

fn collect<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

fn parse_period(start_raw: &str, end_raw: &str) -> DomainResult<(Option<String>, Option<String>)> {
    let start_raw = start_raw.trim();
    let end_raw = end_raw.trim();
    match (start_raw.is_empty(), end_raw.is_empty()) {
        (true, true) => Ok((None, None)),
        (false, false) => {
            let start = NaiveDate::parse_from_str(start_raw, "%Y-%m-%d")
                .map_err(|_| DomainErrors::single("Data de início inválida: use AAAA-MM-DD."))?;
            let end = NaiveDate::parse_from_str(end_raw, "%Y-%m-%d")
                .map_err(|_| DomainErrors::single("Data de término inválida: use AAAA-MM-DD."))?;
            if start > end {
                return Err(DomainErrors::single(
                    "A data de início deve ser anterior ou igual à de término.",
                ));
            }
            Ok((
                Some(start.format("%Y-%m-%d").to_string()),
                Some(end.format("%Y-%m-%d").to_string()),
            ))
        }
        _ => Err(DomainErrors::single(
            "Informe início e fim do período ou deixe ambos vazios.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_helpers_and_filters() {
        assert!(is_archived_status("Archived"));
        assert!(is_archived_status(" archived "));
        assert!(!is_archived_status("Planned"));
        assert_eq!(normalize_status_filter(None), None);
        assert_eq!(normalize_status_filter(Some("  ")), None);
        assert_eq!(
            normalize_status_filter(Some("in_progress")).as_deref(),
            Some("InProgress")
        );
        assert_eq!(
            normalize_status_filter(Some("PLANNED")).as_deref(),
            Some("Planned")
        );
        assert_eq!(
            normalize_status_filter(Some("archived")).as_deref(),
            Some("Archived")
        );
        assert_eq!(
            normalize_status_filter(Some("desconhecido")).as_deref(),
            Some("desconhecido")
        );
        assert_eq!(PROJECT_STATUS_FILTERS.len(), 5);
        assert_eq!(PROJECT_STATUS_EDIT_OPTIONS.len(), 4);
    }

    #[test]
    fn project_name_and_owner_validate() {
        assert_eq!(ProjectName::try_new("  Atlas  ").unwrap().as_str(), "Atlas");
        assert_eq!(
            ProjectName::try_new(" ").unwrap_err().as_slice()[0].message(),
            "Informe o nome do projeto."
        );
        assert!(ProjectName::try_new(&"a".repeat(121)).is_err());
        assert!(ProjectName::try_new(&"a".repeat(120)).is_ok());

        assert_eq!(OwnerId::try_new("u1").unwrap().as_str(), "u1");
        assert_eq!(
            OwnerId::try_new("").unwrap_err().as_slice()[0].message(),
            "Informe o owner do projeto."
        );
    }

    #[test]
    fn draft_accepts_valid_data_and_normalizes_optional_fields() {
        let draft = ProjectDraft::try_new(
            " Atlas ",
            " descrição ",
            "2026-01-01",
            "2026-02-01",
            "u1",
            Some(" InProgress "),
        )
        .unwrap();
        assert_eq!(draft.name().as_str(), "Atlas");
        assert_eq!(draft.description(), "descrição");
        assert_eq!(draft.start(), Some("2026-01-01"));
        assert_eq!(draft.end(), Some("2026-02-01"));
        assert_eq!(draft.owner_id().as_str(), "u1");
        assert_eq!(draft.status(), Some("InProgress"));

        let without_period = ProjectDraft::try_new("Atlas", "", " ", "", "u1", Some("  ")).unwrap();
        assert_eq!(without_period.start(), None);
        assert_eq!(without_period.end(), None);
        assert_eq!(without_period.status(), None);
    }

    #[test]
    fn draft_accumulates_name_owner_and_period_errors() {
        let errors = ProjectDraft::try_new("", "d", "2026-01-01", "", "", None).unwrap_err();
        assert_eq!(errors.as_slice().len(), 3);
    }

    #[test]
    fn draft_rejects_invalid_dates_and_reversed_period() {
        assert_eq!(
            ProjectDraft::try_new("Atlas", "", "invalid", "2026-01-01", "u1", None)
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "Data de início inválida: use AAAA-MM-DD."
        );
        assert_eq!(
            ProjectDraft::try_new("Atlas", "", "2026-01-01", "invalid", "u1", None)
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "Data de término inválida: use AAAA-MM-DD."
        );
        assert_eq!(
            ProjectDraft::try_new("Atlas", "", "2026-02-01", "2026-01-01", "u1", None)
                .unwrap_err()
                .as_slice()[0]
                .message(),
            "A data de início deve ser anterior ou igual à de término."
        );
    }
}
