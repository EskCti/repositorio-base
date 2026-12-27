use dioxus::prelude::*;

#[component]
pub fn LoadingState(message: String) -> Element {
    rsx! {
        p { class: "muted loading", "{message}" }
    }
}
