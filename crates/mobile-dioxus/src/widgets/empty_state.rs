use dioxus::prelude::*;

#[component]
pub fn EmptyState(message: String) -> Element {
    rsx! {
        p { class: "muted empty", "{message}" }
    }
}
