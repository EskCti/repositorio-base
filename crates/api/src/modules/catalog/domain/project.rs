use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use shared_kernel::{DomainErrors, DomainResult, Entity, EntityId};

use super::value_objects::{
    OwnerId, Period, ProjectDescription, ProjectId, ProjectName, ProjectStatus, TeamId, TechId,
};

/// Aggregate root do BC-01 Catalog.
///
/// Invariantes:
/// - **RN-001** — só arquiva em `Completed|Cancelled`.
/// - **DEC-011** — transições só para frente; `Archived` é terminal.
/// - Vínculos projeto↔equipe/tecnologia são idempotentes (`BTreeSet`).
#[derive(Debug, Clone)]
pub struct Project {
    id: ProjectId,
    name: ProjectName,
    description: ProjectDescription,
    status: ProjectStatus,
    period: Option<Period>,
    owner_id: OwnerId,
    archived_at: Option<DateTime<Utc>>,
    team_ids: BTreeSet<TeamId>,
    tech_ids: BTreeSet<TechId>,
}

impl Project {
    /// Cria um projeto novo no estado `Planned` (owner já validado pelo use case).
    pub fn create(
        id: ProjectId,
        name: ProjectName,
        description: ProjectDescription,
        period: Option<Period>,
        owner_id: OwnerId,
    ) -> Self {
        Self {
            id,
            name,
            description,
            status: ProjectStatus::Planned,
            period,
            owner_id,
            archived_at: None,
            team_ids: BTreeSet::new(),
            tech_ids: BTreeSet::new(),
        }
    }

    /// Reconstitui o aggregate a partir da persistência.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: ProjectId,
        name: ProjectName,
        description: ProjectDescription,
        status: ProjectStatus,
        period: Option<Period>,
        owner_id: OwnerId,
        archived_at: Option<DateTime<Utc>>,
        team_ids: BTreeSet<TeamId>,
        tech_ids: BTreeSet<TechId>,
    ) -> DomainResult<Self> {
        if (status == ProjectStatus::Archived) != archived_at.is_some() {
            return Err(DomainErrors::single("inconsistent archived state"));
        }
        Ok(Self {
            id,
            name,
            description,
            status,
            period,
            owner_id,
            archived_at,
            team_ids,
            tech_ids,
        })
    }

    pub fn rename(&mut self, name: ProjectName) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.name = name;
        Ok(())
    }

    pub fn change_description(&mut self, description: ProjectDescription) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.description = description;
        Ok(())
    }

    pub fn change_period(&mut self, period: Option<Period>) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.period = period;
        Ok(())
    }

    /// Altera o status validando a matriz de transições (DEC-011).
    ///
    /// O arquivamento (`→ Archived`) só é feito por [`Project::archive`].
    pub fn change_status(&mut self, next: ProjectStatus) -> DomainResult<()> {
        self.ensure_not_archived()?;
        if next == self.status {
            return Ok(());
        }
        if next == ProjectStatus::Archived {
            return Err(DomainErrors::single("use archive() to archive a project"));
        }
        if !can_transition(self.status, next) {
            return Err(DomainErrors::single(format!(
                "invalid project status transition from {} to {}",
                self.status.as_str(),
                next.as_str()
            )));
        }
        self.status = next;
        Ok(())
    }

    /// Arquiva o projeto (RN-001): só em `Completed|Cancelled`.
    pub fn archive(&mut self) -> DomainResult<()> {
        if self.is_archived() {
            return Err(DomainErrors::single("project is already archived"));
        }
        if !self.status.can_archive() {
            return Err(DomainErrors::single(
                "only completed or cancelled projects can be archived",
            ));
        }
        self.status = ProjectStatus::Archived;
        self.archived_at = Some(Utc::now());
        Ok(())
    }

    pub fn assign_owner(&mut self, owner_id: OwnerId) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.owner_id = owner_id;
        Ok(())
    }

    /// Vincula uma equipe de forma idempotente.
    pub fn link_team(&mut self, team_id: TeamId) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.team_ids.insert(team_id);
        Ok(())
    }

    /// Remove o vínculo com a equipe, se existir.
    pub fn unlink_team(&mut self, team_id: TeamId) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.team_ids.remove(&team_id);
        Ok(())
    }

    /// Vincula uma tecnologia de forma idempotente.
    pub fn link_technology(&mut self, tech_id: TechId) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.tech_ids.insert(tech_id);
        Ok(())
    }

    /// Remove o vínculo com a tecnologia, se existir.
    pub fn unlink_technology(&mut self, tech_id: TechId) -> DomainResult<()> {
        self.ensure_not_archived()?;
        self.tech_ids.remove(&tech_id);
        Ok(())
    }

    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some() || self.status == ProjectStatus::Archived
    }

    fn ensure_not_archived(&self) -> DomainResult<()> {
        if self.is_archived() {
            return Err(DomainErrors::single("project is archived"));
        }
        Ok(())
    }

    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    pub fn name(&self) -> &ProjectName {
        &self.name
    }

    pub fn description(&self) -> &ProjectDescription {
        &self.description
    }

    pub fn status(&self) -> ProjectStatus {
        self.status
    }

    pub fn period(&self) -> Option<Period> {
        self.period
    }

    pub fn owner_id(&self) -> &OwnerId {
        &self.owner_id
    }

    pub fn archived_at(&self) -> Option<DateTime<Utc>> {
        self.archived_at
    }

    pub fn team_ids(&self) -> &BTreeSet<TeamId> {
        &self.team_ids
    }

    pub fn tech_ids(&self) -> &BTreeSet<TechId> {
        &self.tech_ids
    }
}

fn can_transition(from: ProjectStatus, to: ProjectStatus) -> bool {
    matches!(
        (from, to),
        (ProjectStatus::Planned, ProjectStatus::InProgress)
            | (ProjectStatus::InProgress, ProjectStatus::Completed)
            | (ProjectStatus::InProgress, ProjectStatus::Cancelled)
    )
}

impl Entity for Project {
    fn id(&self) -> &EntityId {
        self.id.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn date(raw: &str) -> NaiveDate {
        NaiveDate::parse_from_str(raw, "%Y-%m-%d").unwrap()
    }

    fn build_project() -> Project {
        Project::create(
            ProjectId::new_v4(),
            ProjectName::try_new("Atlas").unwrap(),
            ProjectDescription::try_new("desc").unwrap(),
            Some(Period::try_new(date("2026-01-01"), date("2026-02-01")).unwrap()),
            OwnerId::new_v4(),
        )
    }

    #[test]
    fn create_starts_planned_without_links() {
        let project = build_project();
        assert_eq!(project.status(), ProjectStatus::Planned);
        assert!(!project.is_archived());
        assert!(project.team_ids().is_empty());
        assert!(project.tech_ids().is_empty());
        assert!(project.archived_at().is_none());
    }

    #[test]
    fn change_status_allows_only_forward_transitions() {
        let mut project = build_project();
        project.change_status(ProjectStatus::InProgress).unwrap();
        assert_eq!(project.status(), ProjectStatus::InProgress);
        project.change_status(ProjectStatus::Completed).unwrap();
        assert_eq!(project.status(), ProjectStatus::Completed);

        let mut project = build_project();
        project.change_status(ProjectStatus::InProgress).unwrap();
        project.change_status(ProjectStatus::Cancelled).unwrap();
        assert_eq!(project.status(), ProjectStatus::Cancelled);
    }

    #[test]
    fn change_status_rejects_regression_and_archive() {
        let mut project = build_project();
        assert!(project.change_status(ProjectStatus::Completed).is_err());

        project.change_status(ProjectStatus::InProgress).unwrap();
        project.change_status(ProjectStatus::Completed).unwrap();
        assert!(project.change_status(ProjectStatus::InProgress).is_err());
        assert!(project.change_status(ProjectStatus::Archived).is_err());
    }

    #[test]
    fn change_status_same_value_is_noop() {
        let mut project = build_project();
        project.change_status(ProjectStatus::Planned).unwrap();
        assert_eq!(project.status(), ProjectStatus::Planned);
    }

    #[test]
    fn archive_requires_completed_or_cancelled() {
        let mut project = build_project();
        assert_eq!(
            project.archive().unwrap_err().as_slice()[0].message(),
            "only completed or cancelled projects can be archived"
        );

        project.change_status(ProjectStatus::InProgress).unwrap();
        assert!(project.archive().is_err());

        project.change_status(ProjectStatus::Completed).unwrap();
        project.archive().unwrap();
        assert_eq!(project.status(), ProjectStatus::Archived);
        assert!(project.is_archived());
        assert!(project.archived_at().is_some());
    }

    #[test]
    fn archive_is_terminal() {
        let mut project = build_project();
        project.change_status(ProjectStatus::InProgress).unwrap();
        project.change_status(ProjectStatus::Cancelled).unwrap();
        project.archive().unwrap();

        assert!(project.archive().is_err());
        assert!(project
            .rename(ProjectName::try_new("Other").unwrap())
            .is_err());
        assert!(project.change_status(ProjectStatus::InProgress).is_err());
        assert!(project.link_team(TeamId::new_v4()).is_err());
    }

    #[test]
    fn links_are_idempotent_and_removable() {
        let mut project = build_project();
        let team = TeamId::new_v4();
        let tech = TechId::new_v4();

        project.link_team(team).unwrap();
        project.link_team(team).unwrap();
        assert_eq!(project.team_ids().len(), 1);

        project.link_technology(tech).unwrap();
        project.link_technology(tech).unwrap();
        assert_eq!(project.tech_ids().len(), 1);

        project.unlink_team(team).unwrap();
        project.unlink_team(team).unwrap();
        assert!(project.team_ids().is_empty());

        project.unlink_technology(tech).unwrap();
        assert!(project.tech_ids().is_empty());
    }

    #[test]
    fn mutations_update_fields_and_guard_archived() {
        let mut project = build_project();
        project
            .rename(ProjectName::try_new("New").unwrap())
            .unwrap();
        assert_eq!(project.name().as_str(), "New");

        project
            .change_description(ProjectDescription::try_new("new desc").unwrap())
            .unwrap();
        assert_eq!(project.description().as_str(), "new desc");

        project.change_period(None).unwrap();
        assert!(project.period().is_none());

        let owner = OwnerId::new_v4();
        project.assign_owner(owner).unwrap();
        assert_eq!(project.owner_id(), &owner);
    }

    #[test]
    fn restore_keeps_persisted_state() {
        let id = ProjectId::new_v4();
        let owner = OwnerId::new_v4();
        let team = TeamId::new_v4();
        let tech = TechId::new_v4();
        let archived_at = Utc::now();
        let mut teams = BTreeSet::new();
        teams.insert(team);
        let mut techs = BTreeSet::new();
        techs.insert(tech);

        let project = Project::restore(
            id,
            ProjectName::try_new("Restored").unwrap(),
            ProjectDescription::try_new("").unwrap(),
            ProjectStatus::Archived,
            None,
            owner,
            Some(archived_at),
            teams,
            techs,
        )
        .unwrap();

        assert_eq!(project.id(), &id);
        assert_eq!(project.owner_id(), &owner);
        assert_eq!(project.status(), ProjectStatus::Archived);
        assert_eq!(project.archived_at(), Some(archived_at));
        assert!(project.team_ids().contains(&team));
        assert!(project.tech_ids().contains(&tech));
        assert!(project.is_archived());
    }

    #[test]
    fn restore_rejects_inconsistent_archived_state() {
        let archived_without_timestamp = Project::restore(
            ProjectId::new_v4(),
            ProjectName::try_new("Restored").unwrap(),
            ProjectDescription::try_new("").unwrap(),
            ProjectStatus::Archived,
            None,
            OwnerId::new_v4(),
            None,
            BTreeSet::new(),
            BTreeSet::new(),
        );
        assert!(archived_without_timestamp.is_err());

        let active_with_timestamp = Project::restore(
            ProjectId::new_v4(),
            ProjectName::try_new("Restored").unwrap(),
            ProjectDescription::try_new("").unwrap(),
            ProjectStatus::Completed,
            None,
            OwnerId::new_v4(),
            Some(Utc::now()),
            BTreeSet::new(),
            BTreeSet::new(),
        );
        assert!(active_with_timestamp.is_err());
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let project = build_project();
        assert_eq!(project.id(), &project.id);
        assert_eq!(project.id().as_uuid(), Entity::id(&project));
    }
}
