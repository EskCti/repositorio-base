//! Módulo do Bounded Context BC-02 Showcase (EP-003).

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

/// Runtime do BC-02 Showcase (configuração de mídia) injetado no `AppState`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShowcaseRuntime {
    pub settings: crate::config::ShowcaseSettings,
}

impl ShowcaseRuntime {
    pub fn new(settings: crate::config::ShowcaseSettings) -> Self {
        Self { settings }
    }
}
