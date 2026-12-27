use dioxus::prelude::*;
use dioxus_router::Router;

use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::use_auth_store;

#[component]
pub fn App() -> Element {
    let services = use_context_provider(AppServices::from_env);
    let auth = use_auth_store(services.session.clone());
    use_context_provider(|| auth);
    rsx! {
        Router::<Route> {}
    }
}
