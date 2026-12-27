use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::showcase::domain::{ShowcaseCard, SHOWCASE_RELEASES, SHOWCASE_STATUSES};
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::error_messages;
use crate::widgets::{EmptyState, ErrorList, LoadingState};

#[allow(clippy::too_many_arguments)]
#[component]
pub fn ShowcaseGalleryView(
    items: Vec<ShowcaseCard>,
    page: u32,
    per_page: u32,
    total: i64,
    release_filter: String,
    status_filter: String,
    errors: Vec<String>,
    loading: bool,
    on_release: EventHandler<String>,
    on_status: EventHandler<String>,
    on_prev: EventHandler<()>,
    on_next: EventHandler<()>,
    on_open: EventHandler<String>,
    on_refresh: EventHandler<()>,
) -> Element {
    let has_prev = page > 1;
    let has_next = i64::from(page) * i64::from(per_page) < total;
    rsx! {
        section { class: "screen",
            div { class: "row",
                h1 { class: "screen-title", "Showcase" }
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_refresh.call(()),
                    "Atualizar"
                }
            }
            div { class: "card",
                div { class: "field",
                    label { class: "field-label", r#for: "showcase-release", "Release" }
                    select {
                        id: "showcase-release",
                        class: "select",
                        value: "{release_filter}",
                        onchange: move |event| on_release.call(event.value()),
                        option { value: "", "Todas" }
                        for release in SHOWCASE_RELEASES {
                            option { value: "{release}", selected: release_filter == release, "{release}" }
                        }
                    }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "showcase-status", "Status" }
                    select {
                        id: "showcase-status",
                        class: "select",
                        value: "{status_filter}",
                        onchange: move |event| on_status.call(event.value()),
                        option { value: "", "Todos" }
                        for status in SHOWCASE_STATUSES {
                            option { value: "{status}", selected: status_filter == status, "{status}" }
                        }
                    }
                }
            }
            ErrorList { errors }
            if loading {
                LoadingState { message: "Carregando vitrine...".to_string() }
            } else if items.is_empty() {
                EmptyState { message: "Nenhuma ideia encontrada.".to_string() }
            } else {
                for card in items {
                    div { class: "card",
                        div { class: "row",
                            strong { "#{card.idea_number} {card.title}" }
                            span { class: "muted", "{card.release} · {card.status}" }
                        }
                        p { class: "muted", "{card.summary}" }
                        button {
                            class: "button-link",
                            r#type: "button",
                            onclick: {
                                let idea = card.idea_number.to_string();
                                move |_| on_open.call(idea.clone())
                            },
                            "Ver detalhe"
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
                span { class: "muted", "Página {page} — {total} ideia(s)" }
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
pub fn ShowcaseGalleryScreen() -> Element {
    let services = use_context::<AppServices>();
    let nav = use_navigator();
    let page = use_signal(|| 1u32);
    let release = use_signal(String::new);
    let status = use_signal(String::new);
    let refresh = use_signal(|| 0u32);

    let services_for_resource = services.clone();
    let resource = use_resource(move || {
        let services = services_for_resource.clone();
        let release_value = release();
        let status_value = status();
        let page_value = page();
        let _ = refresh();
        async move {
            let release_opt = if release_value.trim().is_empty() {
                None
            } else {
                Some(release_value.as_str())
            };
            let status_opt = if status_value.trim().is_empty() {
                None
            } else {
                Some(status_value.as_str())
            };
            services
                .list_showcase
                .execute(release_opt, status_opt, page_value, 20)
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
        ShowcaseGalleryView {
            items,
            page: page_value,
            per_page,
            total,
            release_filter: release(),
            status_filter: status(),
            errors,
            loading,
            on_release: move |value| {
                let mut release = release;
                let mut page = page;
                release.set(value);
                page.set(1);
            },
            on_status: move |value| {
                let mut status = status;
                let mut page = page;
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
            on_open: move |idea| {
                let nav = nav;
                let _ = nav.push(Route::ShowcaseDetail { idea });
            },
            on_refresh: move |_| {
                let mut refresh = refresh;
                refresh.set(refresh() + 1);
            },
        }
    }
}
