//! Filtros e formulário de upload do Bulk Process no cliente.

/// Filtro/paginação da listagem (`GET /api/bulk/jobs`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BulkJobFilter {
    pub status: Option<String>,
    pub page: u32,
    pub per_page: u32,
}

impl BulkJobFilter {
    pub fn new(status: Option<String>, page: u32, per_page: u32) -> Self {
        Self {
            status,
            page,
            per_page,
        }
    }
}

/// Texto do arquivo lido no browser para envio via server fn multipart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BulkJobForm {
    pub file_name: String,
    pub content: String,
}
