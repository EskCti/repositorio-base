use std::sync::Arc;

use crate::features::catalog::application::{
    GetHealthDashboardUseCase, ListProjectsUseCase, LoadProjectUseCase, SaveProjectUseCase,
};
use crate::features::catalog::domain::ports::{HealthGateway, ProjectGateway};
use crate::features::catalog::infrastructure::{HttpHealthGateway, HttpProjectGateway};
use crate::features::identity::application::{
    InMemorySessionStorage, LoadProfileUseCase, LoginUseCase, LogoutUseCase, SessionManager,
    UpdateProfileUseCase,
};
use crate::features::identity::domain::ports::{AuthGateway, ProfileGateway, SessionStoragePort};
use crate::features::identity::infrastructure::{HttpAuthGateway, HttpProfileGateway};
use crate::features::showcase::application::{GetShowcaseEntryUseCase, ListShowcaseUseCase};
use crate::features::showcase::domain::ports::ShowcaseGateway;
use crate::features::showcase::infrastructure::HttpShowcaseGateway;

use super::api_client::{configured_base_url, ApiClient, RetryPolicy};

/// Composition root: instancia adapters/use cases e injeta sessão compartilhada.
#[derive(Clone)]
pub struct AppServices {
    pub session: Arc<SessionManager>,
    pub login: Arc<LoginUseCase>,
    pub logout: Arc<LogoutUseCase>,
    pub load_profile: Arc<LoadProfileUseCase>,
    pub update_profile: Arc<UpdateProfileUseCase>,
    pub get_health_dashboard: Arc<GetHealthDashboardUseCase>,
    pub list_projects: Arc<ListProjectsUseCase>,
    pub load_project: Arc<LoadProjectUseCase>,
    pub save_project: Arc<SaveProjectUseCase>,
    pub list_showcase: Arc<ListShowcaseUseCase>,
    pub get_showcase_entry: Arc<GetShowcaseEntryUseCase>,
}

impl AppServices {
    pub fn new(
        base_url: &str,
        session_storage: Arc<dyn SessionStoragePort>,
        retry_policy: RetryPolicy,
    ) -> Self {
        let session = Arc::new(SessionManager::new(session_storage));
        let client = ApiClient::new(
            base_url,
            Some(session.clone()),
            Some(session.clone()),
            retry_policy,
        );

        let auth_gateway: Arc<dyn AuthGateway> = Arc::new(HttpAuthGateway::new(client.clone()));
        let profile_gateway: Arc<dyn ProfileGateway> =
            Arc::new(HttpProfileGateway::new(client.clone()));
        let health_gateway: Arc<dyn HealthGateway> =
            Arc::new(HttpHealthGateway::new(client.clone()));
        let project_gateway: Arc<dyn ProjectGateway> =
            Arc::new(HttpProjectGateway::new(client.clone()));
        let showcase_gateway: Arc<dyn ShowcaseGateway> = Arc::new(HttpShowcaseGateway::new(client));

        Self {
            session: session.clone(),
            login: Arc::new(LoginUseCase::new(auth_gateway.clone(), session.clone())),
            logout: Arc::new(LogoutUseCase::new(auth_gateway, session.clone())),
            load_profile: Arc::new(LoadProfileUseCase::new(profile_gateway.clone())),
            update_profile: Arc::new(UpdateProfileUseCase::new(profile_gateway, session.clone())),
            get_health_dashboard: Arc::new(GetHealthDashboardUseCase::new(health_gateway)),
            list_projects: Arc::new(ListProjectsUseCase::new(project_gateway.clone())),
            load_project: Arc::new(LoadProjectUseCase::new(project_gateway.clone())),
            save_project: Arc::new(SaveProjectUseCase::new(project_gateway)),
            list_showcase: Arc::new(ListShowcaseUseCase::with_default_cache(
                showcase_gateway.clone(),
            )),
            get_showcase_entry: Arc::new(GetShowcaseEntryUseCase::with_default_cache(
                showcase_gateway,
            )),
        }
    }

    pub fn from_env() -> Self {
        Self::new(
            &configured_base_url(),
            Arc::new(InMemorySessionStorage::new()),
            RetryPolicy::default(),
        )
    }
}
