use dioxus::prelude::*;

#[component]
pub fn GuardNotice(message: String) -> Element {
    rsx! {
        div { class: "card guard-notice",
            p { "{message}" }
        }
    }
}
