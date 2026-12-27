use std::sync::{Arc, Mutex, RwLock};

use tokio::sync::watch;

use super::super::domain::ports::{SessionInvalidatorPort, SessionStoragePort, TokenProvider};
use super::super::domain::{AuthSession, CurrentUser};

/// Snapshot imutável/observável da sessão.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionState {
    session: Option<AuthSession>,
}

impl SessionState {
    pub fn new(session: Option<AuthSession>) -> Self {
        Self { session }
    }

    pub fn session(&self) -> Option<&AuthSession> {
        self.session.as_ref()
    }

    pub fn user(&self) -> Option<&CurrentUser> {
        self.session.as_ref().map(AuthSession::user)
    }

    pub fn token(&self) -> Option<String> {
        self.session
            .as_ref()
            .map(|session| session.token().to_string())
    }

    pub fn is_authenticated(&self) -> bool {
        self.session.is_some()
    }
}

/// Storage em memória (sessão não persiste entre reinícios do app).
#[derive(Clone, Default)]
pub struct InMemorySessionStorage {
    session: Arc<Mutex<Option<AuthSession>>>,
}

impl InMemorySessionStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SessionStoragePort for InMemorySessionStorage {
    fn load(&self) -> Option<AuthSession> {
        self.session.lock().expect("session storage lock").clone()
    }

    fn save(&self, session: &AuthSession) {
        *self.session.lock().expect("session storage lock") = Some(session.clone());
    }

    fn clear(&self) {
        *self.session.lock().expect("session storage lock") = None;
    }
}

/// Serviço de sessão da aplicação (puro, sem Dioxus).
pub struct SessionManager {
    state: RwLock<SessionState>,
    storage: Arc<dyn SessionStoragePort>,
    sender: watch::Sender<SessionState>,
}

impl SessionManager {
    pub fn new(storage: Arc<dyn SessionStoragePort>) -> Self {
        let initial = SessionState::new(storage.load());
        let (sender, _receiver) = watch::channel(initial.clone());
        Self {
            state: RwLock::new(initial),
            storage,
            sender,
        }
    }

    pub fn snapshot(&self) -> SessionState {
        self.state.read().expect("session state lock").clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<SessionState> {
        self.sender.subscribe()
    }

    pub fn set_session(&self, session: AuthSession) {
        self.storage.save(&session);
        self.publish(SessionState::new(Some(session)));
    }

    pub fn update_user(&self, user: CurrentUser) {
        let updated = {
            let mut state = self.state.write().expect("session state lock");
            let Some(session) = state.session.take() else {
                return;
            };
            let session = session.with_user(user);
            *state = SessionState::new(Some(session));
            state.clone()
        };
        if let Some(session) = updated.session() {
            self.storage.save(session);
        }
        self.sender.send_replace(updated);
    }

    pub fn clear(&self) {
        self.storage.clear();
        self.publish(SessionState::default());
    }

    fn publish(&self, state: SessionState) {
        *self.state.write().expect("session state lock") = state.clone();
        self.sender.send_replace(state);
    }
}

impl TokenProvider for SessionManager {
    fn token(&self) -> Option<String> {
        self.snapshot().token()
    }
}

impl SessionInvalidatorPort for SessionManager {
    fn invalidate(&self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::identity::application::test_support::{sample_session, sample_user};

    #[test]
    fn in_memory_storage_round_trip_and_clear() {
        let storage = InMemorySessionStorage::new();
        assert!(storage.load().is_none());
        let session = sample_session();
        storage.save(&session);
        assert_eq!(storage.load(), Some(session));
        storage.clear();
        assert!(storage.load().is_none());
    }

    #[test]
    fn manager_loads_existing_session_from_storage_and_exposes_state() {
        let storage = Arc::new(InMemorySessionStorage::new());
        let session = sample_session();
        storage.save(&session);
        let manager = SessionManager::new(storage);

        let snapshot = manager.snapshot();
        assert!(snapshot.is_authenticated());
        assert_eq!(snapshot.session(), Some(&session));
        assert_eq!(snapshot.user(), Some(session.user()));
        assert_eq!(snapshot.token().as_deref(), Some("token"));
        assert_eq!(manager.token().as_deref(), Some("token"));
    }

    #[test]
    fn set_update_and_clear_propagate_to_storage_and_snapshot() {
        let storage = Arc::new(InMemorySessionStorage::new());
        let manager = SessionManager::new(storage.clone());
        assert!(!manager.snapshot().is_authenticated());

        manager.set_session(sample_session());
        assert!(storage.load().is_some());
        assert!(manager.snapshot().is_authenticated());

        let updated = sample_user();
        manager.update_user(updated.clone());
        assert_eq!(manager.snapshot().user(), Some(&updated));
        assert_eq!(storage.load().unwrap().user(), &updated);

        manager.invalidate();
        assert!(storage.load().is_none());
        assert!(!manager.snapshot().is_authenticated());
    }

    #[test]
    fn update_user_without_session_is_noop() {
        let storage = Arc::new(InMemorySessionStorage::new());
        let manager = SessionManager::new(storage.clone());
        manager.update_user(sample_user());
        assert!(storage.load().is_none());
        assert!(!manager.snapshot().is_authenticated());
    }

    #[tokio::test]
    async fn subscribers_receive_session_changes() {
        let manager = SessionManager::new(Arc::new(InMemorySessionStorage::new()));
        let mut receiver = manager.subscribe();
        assert!(!receiver.borrow().is_authenticated());

        manager.set_session(sample_session());
        receiver.changed().await.unwrap();
        assert!(receiver.borrow().is_authenticated());

        manager.clear();
        receiver.changed().await.unwrap();
        assert!(!receiver.borrow().is_authenticated());
    }
}
