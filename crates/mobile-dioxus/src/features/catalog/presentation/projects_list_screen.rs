use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::catalog::domain::value_objects::PROJECT_STATUS_FILTERS;
use crate::features::catalog::domain::ProjectSummary;
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::error_messages;
use crate::widgets::{EmptyState, ErrorList, LoadingState};

#[component]
pub fn ProjectsListView(
    items: Vec<ProjectSummary>,
    page: u32,
    per_page: u32,
    total: i64,
    status_filter: String,
    errors: Vec<String>,
    loading: bool,
    on_status: EventHandler<String>,
    on_prev: EventHandler<()>,
    on_next: EventHandler<()>,
    on_open: EventHandler<String>,
    on_new: EventHandler<()>,
) -> Element {
    let has_prev = page > 1;
    let has_next = i64::from(page) * i64::from(per_page) < total;
    rsx! {
        section { class: "screen",
            div { class: "row",
                h1 { class: "screen-title", "Projetos" }
                button {
                    class: "button",
                    r#type: "button",
                    onclick: move |_| on_new.call(()),
                    "Novo projeto"
                }
            }
            div { class: "field",
                label { class: "field-label", r#for: "status-filter", "Status" }
                select {
                    id: "status-filter",
                    class: "select",
                    value: "{status_filter}",
                    onchange: move |event| on_status.call(event.value()),
                    option { value: "", "Todos" }
                    for status in PROJECT_STATUS_FILTERS {
                        option { value: "{status}", selected: status_filter == status, "{status}" }
                    }
                }
            }
            ErrorList { errors }
            if loading {
                LoadingState { message: "Carregando projetos...".to_string() }
            } else if items.is_empty() {
                EmptyState { message: "Nenhum projeto encontrado.".to_string() }
            } else {
                for item in items {
                    div { class: "card",
                        div { class: "row",
                            strong { "{item.name}" }
                            span { class: "muted", "{item.status}" }
                        }
                        p { class: "muted", "{item.start.clone().unwrap_or_default()} → {item.end.clone().unwrap_or_default()}" }
                        button {
                            class: "button-link",
                            r#type: "button",
                            onclick: {
                                let id = item.id.clone();
                                move |_| on_open.call(id.clone())
                            },
                            "Ver detalhes"
                        }
                    }
                }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    disabled: !has_prev,
                    onclick: move |_| on_prev.call(()),
                    "Anterior"
                }
                span { class: "muted", "Página {page} — {total} projeto(s)" }
                button {
                    class: "button-link",
                    r#type: "button",
                    disabled: !has_next,
                    onclick: move |_| on_next.call(()),
                    "Próxima"
                }
            }
        }
    }
}

#[component]
pub fn ProjectsListScreen() -> Element {
    let services = use_context::<AppServices>();
    let nav = use_navigator();
    let page = use_signal(|| 1u32);
    let status = use_signal(String::new);

    let services_for_resource = services.clone();
    let resource = use_resource(move || {
        let services = services_for_resource.clone();
        let status_value = status();
        let page_value = page();
        async move {
            let status_opt = if status_value.trim().is_empty() {
                None
            } else {
                Some(status_value.as_str())
            };
            services
                .list_projects
                .execute(status_opt, page_value, 20)
                .await
        }
    });

    let current = {
        let value = resource.value();
        let borrowed = value.read_unchecked();
        (*borrowed).clone()
    };

    let (items, page_value, per_page, total, errors, loading) = match current {
        None => (Vec::new(), page(), 20, 0, Vec::new(), true),
        Some(Ok(data)) => (
            data.items,
            data.page,
            data.per_page,
            data.total,
            Vec::new(),
            false,
        ),
        Some(Err(found)) => (Vec::new(), page(), 20, 0, error_messages(&found), false),
    };

    let has_next = i64::from(page_value) * i64::from(per_page) < total;

    rsx! {
        ProjectsListView {
            items,
            page: page_value,
            per_page,
            total,
            status_filter: status(),
            errors,
            loading,
            on_status: move |value| {
                let mut page = page;
                let mut status = status;
                status.set(value);
                page.set(1);
            },
            on_prev: move |_| {
                let mut page = page;
                if page() > 1 {
                    page.set(page() - 1);
                }
            },
            on_next: move |_| {
                let mut page = page;
                if has_next {
                    page.set(page() + 1);
                }
            },
            on_open: move |id| {
                let nav = nav;
                let _ = nav.push(Route::ProjectDetail { id });
            },
            on_new: move |_| {
                let nav = nav;
                let _ = nav.push(Route::ProjectNew {});
            },
        }
    }
}
