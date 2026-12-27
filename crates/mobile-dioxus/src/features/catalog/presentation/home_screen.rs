use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::catalog::domain::HealthDashboard;
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::error_messages;
use crate::widgets::{ErrorList, LoadingState};

#[component]
pub fn HomeView(
    dashboard: Option<HealthDashboard>,
    errors: Vec<String>,
    loading: bool,
    on_projects: EventHandler<()>,
    on_refresh: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "Portfólio" }
            if loading {
                LoadingState { message: "Carregando resumo...".to_string() }
            } else {
                ErrorList { errors }
                if let Some(dashboard) = dashboard {
                    div { class: "card",
                        span { class: "muted", "Total de projetos" }
                        p { class: "screen-title", "{dashboard.total_projects}" }
                    }
                    div { class: "card",
                        h2 { "Por status" }
                        if dashboard.by_status.is_empty() {
                            p { class: "muted", "Sem dados." }
                        }
                        for item in dashboard.by_status {
                            div { class: "row",
                                span { "{item.status}" }
                                span { "{item.total}" }
                            }
                        }
                    }
                    div { class: "card",
                        h2 { "Por equipe" }
                        if dashboard.by_team.is_empty() {
                            p { class: "muted", "Sem dados." }
                        }
                        for item in dashboard.by_team {
                            div { class: "row",
                                span { "{item.team_id}" }
                                span { "{item.total}" }
                            }
                        }
                    }
                    div { class: "card",
                        h2 { "Por tecnologia" }
                        if dashboard.by_technology.is_empty() {
                            p { class: "muted", "Sem dados." }
                        }
                        for item in dashboard.by_technology {
                            div { class: "row",
                                span { "{item.tech_id}" }
                                span { "{item.total}" }
                            }
                        }
                    }
                }
            }
            div { class: "row",
                button {
                    class: "button",
                    r#type: "button",
                    onclick: move |_| on_projects.call(()),
                    "Ver projetos"
                }
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_refresh.call(()),
                    "Atualizar"
                }
            }
        }
    }
}

#[component]
pub fn HomeScreen() -> Element {
    let services = use_context::<AppServices>();
    let nav = use_navigator();
    let refresh = use_signal(|| 0u32);

    let services_for_resource = services.clone();
    let resource = use_resource(move || {
        let services = services_for_resource.clone();
        let _ = refresh();
        async move { services.get_health_dashboard.execute().await }
    });

    let current = {
        let value = resource.value();
        let borrowed = value.read_unchecked();
        (*borrowed).clone()
    };

    let (dashboard, errors, loading) = match current {
        None => (None, Vec::new(), true),
        Some(Ok(data)) => (Some(data), Vec::new(), false),
        Some(Err(found)) => (None, error_messages(&found), false),
    };

    rsx! {
        HomeView {
            dashboard,
            errors,
            loading,
            on_projects: move |_| {
                let nav = nav;
                let _ = nav.push(Route::Projects {});
            },
            on_refresh: move |_| {
                let mut refresh = refresh;
                refresh.set(refresh() + 1);
            },
        }
    }
}
