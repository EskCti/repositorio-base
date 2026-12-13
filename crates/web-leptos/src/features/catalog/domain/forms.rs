//! Formulários e filtros espelho usados pela UI do Catalog.
//!
//! Contêineres de valores digitados; nenhuma validação de negócio aqui — o
//! backend responde `{ "errors": [...] }` (RN-008).

/// Filtros/paginação da listagem de projetos (RF-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFilter {
    pub status: Option<String>,
    pub team: Option<String>,
    pub tech: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl Default for ProjectFilter {
    fn default() -> Self {
        Self {
            status: None,
            team: None,
            tech: None,
            page: 1,
            per_page: 20,
        }
    }
}

/// Criação de projeto (`POST /api/projects`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectForm {
    pub name: String,
    pub description: String,
    pub start: String,
    pub end: String,
    pub owner_id: String,
    pub team_ids: Vec<String>,
    pub tech_ids: Vec<String>,
}

/// Edição de projeto (`PUT /api/projects/{id}`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectEditForm {
    pub name: String,
    pub description: String,
    pub start: String,
    pub end: String,
    pub status: String,
}

/// Membro de equipe no formulário.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemberForm {
    pub name: String,
    pub email: String,
    pub role: String,
}

/// Criação de equipe (`POST /api/teams`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamForm {
    pub name: String,
    pub members: Vec<MemberForm>,
}

/// Criação de tecnologia (`POST /api/technologies`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TechnologyForm {
    pub tag: String,
    /// Vazio = sem categoria.
    pub category: String,
}
