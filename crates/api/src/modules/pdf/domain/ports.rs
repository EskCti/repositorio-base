use async_trait::async_trait;
use chrono::NaiveDate;
use shared_kernel::DomainResult;

/// Porta de leitura dos dados do portfólio publicada pelo Catalog.
#[async_trait]
pub trait PortfolioReportSource: Send + Sync {
    /// Busca os agregados do dashboard e até `limit` projetos (opcionalmente
    /// filtrados por status canônico, ex.: `Completed`).
    async fn fetch(&self, status: Option<&str>, limit: usize) -> DomainResult<PortfolioSnapshot>;
}

/// Total de projetos por status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusCount {
    pub status: String,
    pub total: i64,
}

/// Linha de projeto para a tabela do relatório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioProject {
    pub name: String,
    pub status: String,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub team_count: usize,
    pub tech_count: usize,
}

/// Snapshot do portfólio usado para montar o relatório.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortfolioSnapshot {
    pub total_projects: i64,
    pub status_counts: Vec<StatusCount>,
    pub projects: Vec<PortfolioProject>,
    pub filtered_total: i64,
}
