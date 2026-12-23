//! Módulo PDF (EP-104): geração de relatórios em streaming com baixo consumo
//! de memória.
//!
//! Camadas: `domain` (VOs, aggregate, layout puro, portas), `application`
//! (use cases/DTOs), `infrastructure` (writer PDF, adapter do Catalog) e
//! `interfaces::http`.

use crate::config::PdfSettings;

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

/// Dependências compartilhadas do módulo PDF mantidas no `AppState`.
#[derive(Clone, Debug, Default)]
pub struct PdfRuntime {
    pub settings: PdfSettings,
}

impl PdfRuntime {
    pub fn new(settings: PdfSettings) -> Self {
        Self { settings }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_keeps_settings() {
        let settings = PdfSettings {
            max_sections: 10,
            max_rows: 100,
            chunk_bytes: 1024,
        };
        let runtime = PdfRuntime::new(settings.clone());
        assert_eq!(runtime.settings, settings);
        assert_eq!(PdfRuntime::default().settings, PdfSettings::default());
    }
}
