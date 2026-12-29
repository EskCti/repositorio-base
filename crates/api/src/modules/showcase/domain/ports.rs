use async_trait::async_trait;
use shared_kernel::DomainResult;
use uuid::Uuid;

use super::protheus_track::ProtheusProofSnapshot;
use super::showcase_entry::ShowcaseEntry;
use super::value_objects::{IdeaNumber, ReleaseTag, ShowcaseStatus, ShowcaseTrack};

/// Porta de persistência do aggregate `ShowcaseEntry`.
#[async_trait]
pub trait ShowcaseEntryRepository: Send + Sync {
    async fn save(&self, entry: &ShowcaseEntry) -> DomainResult<()>;
    async fn find_by_id(&self, id: Uuid) -> DomainResult<Option<ShowcaseEntry>>;
    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseEntry>>;
    async fn delete(&self, id: Uuid) -> DomainResult<()>;
    /// Upsert idempotente por `idea_number` (seed das 20 ideias).
    async fn bulk_upsert_seed(&self, entries: &[ShowcaseEntry]) -> DomainResult<()>;
}

/// Página genérica de leitura (CQRS) do Showcase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: u32, per_page: u32, total: i64) -> Self {
        Self {
            items,
            page,
            per_page,
            total,
        }
    }
}

/// Filtros da listagem pública do Showcase.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShowcaseFilter {
    pub release: Option<ReleaseTag>,
    pub status: Option<ShowcaseStatus>,
    pub track: Option<ShowcaseTrack>,
}

/// Projeção de card da galeria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseCard {
    pub id: Uuid,
    pub idea_number: IdeaNumber,
    pub title: String,
    pub summary: String,
    pub status: ShowcaseStatus,
    pub release: ReleaseTag,
    pub track: ShowcaseTrack,
    pub demo_link: Option<String>,
    pub project_ref: Option<Uuid>,
}

/// Projeção de detalhe (inclui README).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseDetail {
    pub id: Uuid,
    pub idea_number: IdeaNumber,
    pub title: String,
    pub summary: String,
    pub status: ShowcaseStatus,
    pub release: ReleaseTag,
    pub track: ShowcaseTrack,
    pub demo_link: Option<String>,
    pub readme_md: String,
    pub project_ref: Option<Uuid>,
}

/// Porta da prova viva da trilha Modernização Protheus (ACL ao mock).
#[async_trait]
pub trait ProtheusTrackProofPort: Send + Sync {
    async fn fetch_proof(&self) -> DomainResult<ProtheusProofSnapshot>;
}

/// Porta de leitura (CQRS) do Showcase.
#[async_trait]
pub trait ShowcaseReadRepository: Send + Sync {
    async fn list(
        &self,
        filter: &ShowcaseFilter,
        page: u32,
        per_page: u32,
    ) -> DomainResult<Page<ShowcaseCard>>;

    async fn find_by_idea_number(
        &self,
        idea_number: IdeaNumber,
    ) -> DomainResult<Option<ShowcaseDetail>>;
}
