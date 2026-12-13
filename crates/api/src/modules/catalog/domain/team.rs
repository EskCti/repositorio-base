use shared_kernel::{DomainErrors, DomainResult, Entity, EntityId};

use super::value_objects::{MemberEmail, MemberId, MemberName, MemberRole, TeamId, TeamName};

/// Entidade interna da `Team` (unicidade por e-mail dentro da equipe — DEC-012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    id: MemberId,
    name: MemberName,
    email: MemberEmail,
    role: MemberRole,
}

impl Member {
    pub fn create(id: MemberId, name: MemberName, email: MemberEmail, role: MemberRole) -> Self {
        Self {
            id,
            name,
            email,
            role,
        }
    }

    pub fn restore(id: MemberId, name: MemberName, email: MemberEmail, role: MemberRole) -> Self {
        Self::create(id, name, email, role)
    }

    pub fn id(&self) -> &MemberId {
        &self.id
    }

    pub fn name(&self) -> &MemberName {
        &self.name
    }

    pub fn email(&self) -> &MemberEmail {
        &self.email
    }

    pub fn role(&self) -> MemberRole {
        self.role
    }
}

/// Aggregate root do BC-01 Catalog para equipes.
///
/// Invariantes:
/// - **RN-004/DEC-012** — membro único por e-mail normalizado **dentro** da equipe;
///   a mesma pessoa pode participar de outras equipes.
#[derive(Debug, Clone)]
pub struct Team {
    id: TeamId,
    name: TeamName,
    members: Vec<Member>,
}

impl Team {
    pub fn create(id: TeamId, name: TeamName) -> Self {
        Self {
            id,
            name,
            members: Vec::new(),
        }
    }

    /// Reconstitui o aggregate validando a unicidade de e-mail da equipe.
    pub fn restore(id: TeamId, name: TeamName, members: Vec<Member>) -> DomainResult<Self> {
        let mut emails = std::collections::HashSet::new();
        for member in &members {
            if !emails.insert(member.email.as_str()) {
                return Err(DomainErrors::single("duplicate member email in team"));
            }
        }
        Ok(Self { id, name, members })
    }

    pub fn rename(&mut self, name: TeamName) {
        self.name = name;
    }

    /// Adiciona um membro deduplicando por e-mail (RN-004/DEC-012).
    pub fn add_member(&mut self, member: Member) -> DomainResult<()> {
        if self
            .members
            .iter()
            .any(|existing| existing.email == member.email)
        {
            return Err(DomainErrors::single("member email already exists in team"));
        }
        self.members.push(member);
        Ok(())
    }

    /// Remove o membro pelo id (idempotente).
    pub fn remove_member(&mut self, id: MemberId) {
        self.members.retain(|member| member.id != id);
    }

    pub fn change_member_role(&mut self, id: MemberId, role: MemberRole) -> DomainResult<()> {
        let member = self
            .members
            .iter_mut()
            .find(|member| member.id == id)
            .ok_or_else(|| DomainErrors::single("member not found"))?;
        member.role = role;
        Ok(())
    }

    pub fn id(&self) -> &TeamId {
        &self.id
    }

    pub fn name(&self) -> &TeamName {
        &self.name
    }

    pub fn members(&self) -> &[Member] {
        &self.members
    }
}

impl Entity for Team {
    fn id(&self) -> &EntityId {
        self.id.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_team() -> Team {
        Team::create(TeamId::new_v4(), TeamName::try_new("Core").unwrap())
    }

    fn member(email: &str, role: MemberRole) -> Member {
        Member::create(
            MemberId::new_v4(),
            MemberName::try_new("Ana").unwrap(),
            MemberEmail::try_new(email).unwrap(),
            role,
        )
    }

    #[test]
    fn create_starts_without_members() {
        let team = build_team();
        assert!(team.members().is_empty());
        assert_eq!(team.name().as_str(), "Core");
    }

    #[test]
    fn add_member_dedupes_by_normalized_email() {
        let mut team = build_team();
        team.add_member(member("ana@example.com", MemberRole::Developer))
            .unwrap();
        let errors = team
            .add_member(member("  ANA@Example.com ", MemberRole::Leader))
            .unwrap_err();
        assert_eq!(
            errors.as_slice()[0].message(),
            "member email already exists in team"
        );
        assert_eq!(team.members().len(), 1);
    }

    #[test]
    fn same_person_can_join_different_teams() {
        let mut first = build_team();
        let mut second = build_team();
        first
            .add_member(member("ana@example.com", MemberRole::Developer))
            .unwrap();
        second
            .add_member(member("ana@example.com", MemberRole::Designer))
            .unwrap();
        assert_eq!(first.members().len(), 1);
        assert_eq!(second.members().len(), 1);
    }

    #[test]
    fn remove_and_change_role() {
        let mut team = build_team();
        let member = member("ana@example.com", MemberRole::Developer);
        let id = *member.id();
        team.add_member(member).unwrap();

        team.change_member_role(id, MemberRole::Leader).unwrap();
        assert_eq!(team.members()[0].role(), MemberRole::Leader);

        team.remove_member(id);
        assert!(team.members().is_empty());

        // Remover novamente é idempotente.
        team.remove_member(id);
        assert!(team.members().is_empty());
    }

    #[test]
    fn change_role_requires_existing_member() {
        let mut team = build_team();
        assert!(team
            .change_member_role(MemberId::new_v4(), MemberRole::Leader)
            .is_err());
    }

    #[test]
    fn rename_replaces_name() {
        let mut team = build_team();
        team.rename(TeamName::try_new("Platform").unwrap());
        assert_eq!(team.name().as_str(), "Platform");
    }

    #[test]
    fn restore_rejects_duplicate_emails() {
        let id = TeamId::new_v4();
        let members = vec![
            member("ana@example.com", MemberRole::Developer),
            member("ana@example.com", MemberRole::Leader),
        ];
        assert!(Team::restore(id, TeamName::try_new("Core").unwrap(), members).is_err());
    }

    #[test]
    fn restore_keeps_valid_members() {
        let id = TeamId::new_v4();
        let members = vec![member("ana@example.com", MemberRole::Developer)];
        let team = Team::restore(id, TeamName::try_new("Core").unwrap(), members).unwrap();
        assert_eq!(team.id(), &id);
        assert_eq!(team.members().len(), 1);
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let team = build_team();
        assert_eq!(team.id(), &team.id);
        assert_eq!(team.id().as_uuid(), Entity::id(&team));
    }
}
