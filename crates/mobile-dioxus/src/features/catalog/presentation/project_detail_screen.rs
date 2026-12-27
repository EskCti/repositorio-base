use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::catalog::domain::Project;
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::error_messages;
use crate::widgets::{ErrorList, LoadingState};

#[component]
pub fn ProjectDetailView(
    project: Option<Project>,
    errors: Vec<String>,
    loading: bool,
    read_only: bool,
    on_edit: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "Detalhe do projeto" }
            if loading {
                LoadingState { message: "Carregando projeto...".to_string() }
            } else {
                ErrorList { errors }
                if let Some(project) = project {
                    div { class: "card",
                        h2 { "{project.name}" }
                        if read_only {
                            p { class: "muted", "Projeto arquivado (somente leitura)." }
                        }
                        p { "{project.description}" }
                        p {
                            span { class: "field-label", "Status: " }
                            "{project.status}"
                        }
                        p {
                            span { class: "field-label", "Período: " }
                            "{project.start.clone().unwrap_or_default()} → {project.end.clone().unwrap_or_default()}"
                        }
                        p {
                            span { class: "field-label", "Owner: " }
                            "{project.owner_id}"
                        }
                        p {
                            span { class: "field-label", "Equipes: " }
                            "{project.team_ids.join(\", \")}"
                        }
                        p {
                            span { class: "field-label", "Tecnologias: " }
                            "{project.tech_ids.join(\", \")}"
                        }
                    }
                    if !read_only {
                        button {
                            class: "button",
                            r#type: "button",
                            onclick: move |_| on_edit.call(()),
                            "Editar"
                        }
                    }
                }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_back.call(()),
                    "Voltar"
                }
            }
        }
    }
}

#[component]
pub fn ProjectDetailScreen(id: String) -> Element {
    let services = use_context::<AppServices>();
    let nav = use_navigator();

    let services_for_resource = services.clone();
    let id_for_resource = id.clone();
    let resource = use_resource(move || {
        let services = services_for_resource.clone();
        let id = id_for_resource.clone();
        async move { services.load_project.execute(&id).await }
    });

    let current = {
        let value = resource.value();
        let borrowed = value.read_unchecked();
        (*borrowed).clone()
    };

    let (project, errors, loading) = match current {
        None => (None, Vec::new(), true),
        Some(Ok(project)) => (Some(project), Vec::new(), false),
        Some(Err(found)) => (None, error_messages(&found), false),
    };
    let read_only = project.as_ref().map(Project::is_archived).unwrap_or(false);

    rsx! {
        ProjectDetailView {
            project,
            errors,
            loading,
            read_only,
            on_edit: move |_| {
                let nav = nav;
                let id = id.clone();
                let _ = nav.push(Route::ProjectEdit { id });
            },
            on_back: move |_| {
                let nav = nav;
                let _ = nav.push(Route::Projects {});
            },
        }
    }
}
