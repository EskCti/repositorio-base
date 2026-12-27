//! Camada de aplicação do BC-01 Catalog (use cases, DTOs e queries).

pub mod add_member;
pub mod archive_project;
pub mod change_member_role;
pub mod create_project;
pub mod create_team;
pub mod create_technology;
pub mod dto;
pub mod get_health_dashboard;
pub mod get_project;
pub mod get_team;
pub mod link_project_team;
pub mod link_project_technology;
pub mod list_projects;
pub mod list_teams;
pub mod list_technologies;
pub mod remove_member;
pub mod unlink_project_team;
pub mod unlink_project_technology;
pub mod update_project;
pub mod update_team;

#[cfg(test)]
pub mod test_support;

use std::collections::BTreeSet;

use chrono::NaiveDate;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::catalog::application::dto::MemberInDTO;
use crate::modules::catalog::domain::{
    Member, MemberEmail, MemberId, MemberName, MemberRole, Period, TeamId, TechId,
};

/// Acumula um resultado de VO, estendendo a lista completa de erros (RN-008).
pub(crate) fn accumulate<T>(result: DomainResult<T>, errors: &mut DomainErrors) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(found) => {
            errors.extend(found);
            None
        }
    }
}

pub(crate) const PROJECT_NOT_FOUND: &str = "project not found";

pub(crate) fn project_not_found() -> DomainErrors {
    DomainErrors::single(PROJECT_NOT_FOUND)
}

/// Identifica o erro de "projeto não encontrado" para mapear para HTTP 404.
pub(crate) fn is_project_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == PROJECT_NOT_FOUND)
}

pub(crate) fn owner_not_found() -> DomainErrors {
    DomainErrors::single("owner not found")
}

pub(crate) const TEAM_NOT_FOUND: &str = "team not found";

pub(crate) fn team_not_found() -> DomainErrors {
    DomainErrors::single(TEAM_NOT_FOUND)
}

pub(crate) fn is_team_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == TEAM_NOT_FOUND)
}

pub(crate) fn is_member_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == "member not found")
}

pub(crate) fn technology_already_exists() -> DomainErrors {
    DomainErrors::single("technology already exists")
}

pub(crate) const TECHNOLOGY_NOT_FOUND: &str = "technology not found";

pub(crate) fn technology_not_found() -> DomainErrors {
    DomainErrors::single(TECHNOLOGY_NOT_FOUND)
}

pub(crate) fn is_technology_not_found(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == TECHNOLOGY_NOT_FOUND)
}

pub(crate) const DATABASE_ERROR: &str = "database error";

/// Indica falha de infraestrutura (deve mapear para HTTP 500, não 400).
pub(crate) fn is_database_error(errors: &DomainErrors) -> bool {
    errors
        .as_slice()
        .iter()
        .any(|error| error.message() == DATABASE_ERROR)
}

/// Constrói um `Member` a partir do DTO acumulando erros de VO (RN-008/RN-009).
pub(crate) fn parse_member(input: &MemberInDTO) -> DomainResult<Member> {
    let mut errors = DomainErrors::new();

    let name = accumulate(MemberName::try_new(&input.name), &mut errors);
    let email = accumulate(MemberEmail::try_new(&input.email), &mut errors);
    let role = accumulate(MemberRole::parse(&input.role), &mut errors);

    match (name, email, role) {
        (Some(name), Some(email), Some(role)) => {
            Ok(Member::create(MemberId::new_v4(), name, email, role))
        }
        _ => Err(errors),
    }
}

fn parse_date(raw: &str, field: &str) -> DomainResult<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
        .map_err(|_| DomainErrors::single(format!("invalid {field} date (expected YYYY-MM-DD)")))
}

/// Constrói `Period` a partir de datas ISO, acumulando erros de parsing e RN-003.
pub(crate) fn parse_period(start: Option<&str>, end: Option<&str>) -> DomainResult<Option<Period>> {
    match (start, end) {
        (None, None) => Ok(None),
        (Some(_), None) => Err(DomainErrors::single(
            "end date is required when start date is provided",
        )),
        (None, Some(_)) => Err(DomainErrors::single(
            "start date is required when end date is provided",
        )),
        (Some(start_raw), Some(end_raw)) => {
            let mut errors = DomainErrors::new();
            let start = accumulate(parse_date(start_raw, "start"), &mut errors);
            let end = accumulate(parse_date(end_raw, "end"), &mut errors);
            match (start, end) {
                (Some(start), Some(end)) => Period::try_new(start, end).map(Some),
                _ => Err(errors),
            }
        }
    }
}

/// Converte uma lista de ids em `BTreeSet<TeamId>`, acumulando ids inválidos.
pub(crate) fn parse_team_ids(raw: &[String]) -> DomainResult<BTreeSet<TeamId>> {
    let mut ids = BTreeSet::new();
    let mut errors = DomainErrors::new();
    for value in raw {
        if let Some(id) = accumulate(TeamId::parse(value), &mut errors) {
            ids.insert(id);
        }
    }
    if errors.is_empty() {
        Ok(ids)
    } else {
        Err(errors)
    }
}

/// Converte uma lista de ids em `BTreeSet<TechId>`, acumulando ids inválidos.
pub(crate) fn parse_tech_ids(raw: &[String]) -> DomainResult<BTreeSet<TechId>> {
    let mut ids = BTreeSet::new();
    let mut errors = DomainErrors::new();
    for value in raw {
        if let Some(id) = accumulate(TechId::parse(value), &mut errors) {
            ids.insert(id);
        }
    }
    if errors.is_empty() {
        Ok(ids)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(raw: &str) -> NaiveDate {
        NaiveDate::parse_from_str(raw, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn parse_period_handles_none_partial_and_valid() {
        assert!(parse_period(None, None).unwrap().is_none());
        assert!(parse_period(Some("2026-01-01"), None).is_err());
        assert!(parse_period(None, Some("2026-01-01")).is_err());

        let period = parse_period(Some("2026-01-01"), Some("2026-02-01"))
            .unwrap()
            .unwrap();
        assert_eq!(period.start(), date("2026-01-01"));
        assert_eq!(period.end(), date("2026-02-01"));
    }

    #[test]
    fn parse_period_accumulates_invalid_dates_and_range() {
        let errors = parse_period(Some("bad"), Some("also-bad")).unwrap_err();
        assert_eq!(errors.as_slice().len(), 2);

        let errors = parse_period(Some("2026-02-01"), Some("2026-01-01")).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);
    }

    #[test]
    fn parse_ids_collect_and_accumulate() {
        let id = uuid::Uuid::new_v4().to_string();
        let teams = parse_team_ids(&[id.clone(), id.clone()]).unwrap();
        assert_eq!(teams.len(), 1);

        let errors = parse_team_ids(&["bad".into()]).unwrap_err();
        assert_eq!(errors.as_slice().len(), 1);

        let techs = parse_tech_ids(&[id]).unwrap();
        assert_eq!(techs.len(), 1);
        assert!(parse_tech_ids(&["bad".into()]).is_err());
    }

    #[test]
    fn error_helpers_and_accumulate() {
        assert_eq!(
            project_not_found().as_slice()[0].message(),
            "project not found"
        );
        assert_eq!(owner_not_found().as_slice()[0].message(), "owner not found");

        let mut errors = DomainErrors::new();
        let value: Option<u32> = accumulate(Ok(1), &mut errors);
        assert_eq!(value, Some(1));
        assert!(errors.is_empty());

        let value: Option<u32> = accumulate(Err(DomainErrors::single("boom")), &mut errors);
        assert!(value.is_none());
        assert_eq!(errors.as_slice().len(), 1);
    }

    #[test]
    fn technology_not_found_helper_matches_only_its_message() {
        let errors = technology_not_found();
        assert!(is_technology_not_found(&errors));
        assert_eq!(errors.as_slice()[0].message(), "technology not found");
        assert!(!is_technology_not_found(&project_not_found()));
    }
}
