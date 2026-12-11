//! `SessionContext`: sessão reativa do cliente + persistência no `localStorage`.
//!
//! - **SSR**: renderiza estado anônimo (`ready = false` até a hidratação).
//! - **Browser (wasm)**: reidrata do `localStorage` após o mount e mantém o
//!   `AuthSession` (token + nome + role) em um `RwSignal`.
//!
//! A senha nunca é persistida; o token fica apenas em memória/`localStorage`.

use leptos::prelude::*;

use crate::features::identity::domain::AuthSession;

/// Chave do `localStorage` usada para reidratar a sessão.
pub const SESSION_STORAGE_KEY: &str = "portfolio.auth.session";

/// Sessão reativa compartilhada por toda a aplicação.
#[derive(Clone, Copy)]
pub struct SessionContext {
    /// Sessão atual (ou `None` quando anônimo).
    pub session: RwSignal<Option<AuthSession>>,
    /// Indica que a tentativa de reidratar do `localStorage` terminou.
    pub ready: RwSignal<bool>,
}

impl SessionContext {
    /// Cria os sinais e registra o contexto no `Owner` atual.
    pub fn provide() -> Self {
        let context = Self {
            session: RwSignal::new(None),
            ready: RwSignal::new(false),
        };
        provide_context(context);
        context
    }

    /// Define a sessão e persiste no `localStorage` (no browser).
    pub fn set_session(&self, session: AuthSession) {
        persist_session(&session);
        self.session.set(Some(session));
    }

    /// Limpa a sessão em memória e no `localStorage`.
    pub fn clear(&self) {
        self.session.set(None);
        clear_stored_session();
    }

    /// Token atual (para as chamadas protegidas).
    pub fn token(&self) -> Option<String> {
        self.session.get().map(|session| session.token)
    }

    /// Sessão autenticada atual.
    pub fn current(&self) -> Option<AuthSession> {
        self.session.get()
    }

    /// `true` se o usuário autenticado é `Admin`.
    pub fn is_admin(&self) -> bool {
        self.session
            .get()
            .map(|session| session.role.is_admin())
            .unwrap_or(false)
    }
}

/// Acessa o contexto de sessão já registrado na árvore.
pub fn expect_session_context() -> SessionContext {
    expect_context::<SessionContext>()
}

// ---------------------------------------------------------------------------
// Persistência (wasm) / no-op (SSR)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

/// Lê a sessão persistida. No SSR retorna `None` (estado anônimo).
#[cfg(target_arch = "wasm32")]
pub fn load_stored_session() -> Option<AuthSession> {
    let raw = storage()?.get_item(SESSION_STORAGE_KEY).ok().flatten()?;
    serde_json::from_str(&raw).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_stored_session() -> Option<AuthSession> {
    None
}

#[cfg(target_arch = "wasm32")]
pub fn persist_session(session: &AuthSession) {
    if let Some(storage) = storage() {
        if let Ok(raw) = serde_json::to_string(session) {
            let _ = storage.set_item(SESSION_STORAGE_KEY, &raw);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn persist_session(_session: &AuthSession) {}

#[cfg(target_arch = "wasm32")]
pub fn clear_stored_session() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(SESSION_STORAGE_KEY);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear_stored_session() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_key_is_stable() {
        assert_eq!(SESSION_STORAGE_KEY, "portfolio.auth.session");
    }

    #[test]
    fn non_wasm_helpers_are_no_ops() {
        // Em testes nativos (não-wasm) não há `localStorage`.
        assert!(load_stored_session().is_none());
        clear_stored_session();
    }
}
