use async_trait::async_trait;
use shared_kernel::{DomainErrors, DomainResult};

use super::super::domain::{
    AuthGateway, AuthSession, CurrentUser, LoginCredentials, ProfileGateway, UserProfile,
    UserProfileDraft,
};

pub fn sample_user() -> CurrentUser {
    CurrentUser::new("u1", "Ana", "ana@example.com", "Member")
}

pub fn sample_session() -> AuthSession {
    AuthSession::new("token", "Bearer", 3600, sample_user())
}

pub fn sample_profile() -> UserProfile {
    UserProfile::new(
        "u1",
        "Ana",
        "ana@example.com",
        "Member",
        "Active",
        "2026-01-01T00:00:00Z",
    )
}

pub struct FakeAuthGateway {
    login_result: std::sync::Mutex<DomainResult<AuthSession>>,
    logout_result: std::sync::Mutex<DomainResult<()>>,
    login_calls: std::sync::atomic::AtomicUsize,
    logout_calls: std::sync::atomic::AtomicUsize,
}

impl FakeAuthGateway {
    pub fn new() -> Self {
        Self {
            login_result: std::sync::Mutex::new(Ok(sample_session())),
            logout_result: std::sync::Mutex::new(Ok(())),
            login_calls: std::sync::atomic::AtomicUsize::new(0),
            logout_calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn with_login_result(result: DomainResult<AuthSession>) -> Self {
        let gateway = Self::new();
        *gateway.login_result.lock().expect("login result") = result;
        gateway
    }

    pub fn with_logout_result(result: DomainResult<()>) -> Self {
        let gateway = Self::new();
        *gateway.logout_result.lock().expect("logout result") = result;
        gateway
    }

    pub fn login_calls(&self) -> usize {
        self.login_calls.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn logout_calls(&self) -> usize {
        self.logout_calls.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Default for FakeAuthGateway {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AuthGateway for FakeAuthGateway {
    async fn login(&self, _credentials: LoginCredentials) -> DomainResult<AuthSession> {
        self.login_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.login_result.lock().expect("login result").clone()
    }

    async fn logout(&self) -> DomainResult<()> {
        self.logout_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.logout_result.lock().expect("logout result").clone()
    }
}

pub struct FakeProfileGateway {
    load_result: std::sync::Mutex<DomainResult<UserProfile>>,
    update_result: std::sync::Mutex<DomainResult<UserProfile>>,
    last_draft: std::sync::Mutex<Option<UserProfileDraft>>,
    load_calls: std::sync::atomic::AtomicUsize,
    update_calls: std::sync::atomic::AtomicUsize,
}

impl FakeProfileGateway {
    pub fn new() -> Self {
        Self {
            load_result: std::sync::Mutex::new(Ok(sample_profile())),
            update_result: std::sync::Mutex::new(Ok(sample_profile())),
            last_draft: std::sync::Mutex::new(None),
            load_calls: std::sync::atomic::AtomicUsize::new(0),
            update_calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn with_load_result(result: DomainResult<UserProfile>) -> Self {
        let gateway = Self::new();
        *gateway.load_result.lock().expect("load result") = result;
        gateway
    }

    pub fn with_update_result(result: DomainResult<UserProfile>) -> Self {
        let gateway = Self::new();
        *gateway.update_result.lock().expect("update result") = result;
        gateway
    }

    pub fn set_update_result(&self, result: DomainResult<UserProfile>) {
        *self.update_result.lock().expect("update result") = result;
    }

    pub fn last_draft(&self) -> Option<UserProfileDraft> {
        self.last_draft.lock().expect("last draft").clone()
    }

    pub fn load_calls(&self) -> usize {
        self.load_calls.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn update_calls(&self) -> usize {
        self.update_calls.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Default for FakeProfileGateway {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProfileGateway for FakeProfileGateway {
    async fn load_profile(&self) -> DomainResult<UserProfile> {
        self.load_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.load_result.lock().expect("load result").clone()
    }

    async fn update_profile(&self, draft: &UserProfileDraft) -> DomainResult<UserProfile> {
        self.update_calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *self.last_draft.lock().expect("last draft") = Some(draft.clone());
        self.update_result.lock().expect("update result").clone()
    }
}

pub fn errors(messages: &[&str]) -> DomainErrors {
    DomainErrors::from(
        messages
            .iter()
            .map(|message| shared_kernel::DomainError::new(*message))
            .collect::<Vec<_>>(),
    )
}
