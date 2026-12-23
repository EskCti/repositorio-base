use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Parâmetros de query do relatório do portfólio.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct PortfolioReportParams {
    #[serde(default)]
    pub status: Option<String>,
}

/// Corpo de uma tabela do relatório customizado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct TableInDTO {
    pub headers: Vec<String>,
    #[serde(default)]
    pub rows: Vec<Vec<String>>,
}

/// Corpo de uma seção do relatório customizado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct SectionInDTO {
    pub heading: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub table: Option<TableInDTO>,
}

/// Corpo do relatório customizado (`POST /api/pdf/reports/custom`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct CustomReportInDTO {
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    pub sections: Vec<SectionInDTO>,
}
