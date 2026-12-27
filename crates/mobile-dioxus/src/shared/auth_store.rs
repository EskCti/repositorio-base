use std::sync::Arc;

use dioxus::prelude::*;

use crate::features::identity::application::{SessionManager, SessionState};
use crate::features::identity::domain::CurrentUser;

/// Wrapper reativo de signals sobre o `SessionManager` (sem expor token).
#[derive(Clone)]
pub struct AuthStore {
    state: Signal<SessionState>,
    manager: Arc<SessionManager>,
}

impl AuthStore {
    pub fn new(state: Signal<SessionState>, manager: Arc<SessionManager>) -> Self {
        Self { state, manager }
    }

    pub fn is_authenticated(&self) -> bool {
        self.state.read().is_authenticated()
    }

    pub fn user(&self) -> Option<CurrentUser> {
        self.state.read().user().cloned()
    }

    /// Sincroniza o signal após uma ação que alterou o `SessionManager`.
    pub fn sync(&self) {
        let mut state = self.state;
        state.set(self.manager.snapshot());
    }
}

/// Hook que cria o `AuthStore` e assina mudanças do `SessionManager`.
pub fn use_auth_store(manager: Arc<SessionManager>) -> AuthStore {
    let mut state = use_signal(|| manager.snapshot());
    let subscription_manager = manager.clone();
    use_hook(move || {
        let mut receiver = subscription_manager.subscribe();
        spawn(async move {
            while receiver.changed().await.is_ok() {
                state.set(receiver.borrow().clone());
            }
        });
    });
    AuthStore::new(state, manager)
}
