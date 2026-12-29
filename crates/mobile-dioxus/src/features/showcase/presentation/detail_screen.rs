use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::showcase::domain::ShowcaseEntry;
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::error_messages;
use crate::widgets::{ErrorList, LoadingState};

fn detail_meta(entry: &ShowcaseEntry) -> String {
    match entry
        .track
        .as_deref()
        .filter(|track| !track.trim().is_empty())
    {
        Some(track) => format!("{} · {} · {}", entry.release, entry.status, track),
        None => format!("{} · {}", entry.release, entry.status),
    }
}

#[component]
pub fn ShowcaseDetailView(
    entry: Option<ShowcaseEntry>,
    errors: Vec<String>,
    loading: bool,
    on_back: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "Detalhe da ideia" }
            if loading {
                LoadingState { message: "Carregando ideia...".to_string() }
            } else {
                ErrorList { errors }
                if let Some(entry) = entry {
                    div { class: "card",
                        div { class: "row",
                            strong { "#{entry.idea_number} {entry.title}" }
                            span { class: "muted", "{detail_meta(&entry)}" }
                        }
                        p { "{entry.summary}" }
                        h2 { "README" }
                        pre { class: "readme", "{entry.readme_md}" }
                        if let Some(demo_link) = entry.demo_link {
                            p {
                                a {
                                    href: "{demo_link}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "{demo_link}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_back.call(()),
                    "Voltar à galeria"
                }
            }
        }
    }
}

#[component]
pub fn ShowcaseDetailScreen(idea: String) -> Element {
    let services = use_context::<AppServices>();
    let nav = use_navigator();

    let services_for_resource = services.clone();
    let idea_for_resource = idea.clone();
    let resource = use_resource(move || {
        let services = services_for_resource.clone();
        let idea = idea_for_resource.clone();
        async move { services.get_showcase_entry.execute(&idea).await }
    });

    let current = {
        let value = resource.value();
        let borrowed = value.read_unchecked();
        (*borrowed).clone()
    };

    let (entry, errors, loading) = match current {
        None => (None, Vec::new(), true),
        Some(Ok(entry)) => (Some(entry), Vec::new(), false),
        Some(Err(found)) => (None, error_messages(&found), false),
    };

    rsx! {
        ShowcaseDetailView {
            entry,
            errors,
            loading,
            on_back: move |_| {
                let nav = nav;
                let _ = nav.push(Route::Showcase {});
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(track: Option<&str>) -> ShowcaseEntry {
        ShowcaseEntry {
            id: "s1".into(),
            idea_number: 21,
            title: "API REST TLPP".into(),
            summary: "resumo".into(),
            status: "Planned".into(),
            release: "R2".into(),
            track: track.map(str::to_string),
            demo_link: None,
            readme_md: String::new(),
            project_ref: None,
        }
    }

    #[test]
    fn detail_meta_includes_track_when_present() {
        assert_eq!(
            detail_meta(&entry(Some("Protheus"))),
            "R2 · Planned · Protheus"
        );
        assert_eq!(detail_meta(&entry(Some("  "))), "R2 · Planned");
        assert_eq!(detail_meta(&entry(None)), "R2 · Planned");
    }
}
