use dioxus::prelude::*;

/// Renderiza a lista completa de erros (RN-008), nunca apenas o primeiro.
#[component]
pub fn ErrorList(errors: Vec<String>) -> Element {
    if errors.is_empty() {
        return rsx! {};
    }
    rsx! {
        ul { class: "error-list",
            for (index, error) in errors.iter().enumerate() {
                li { key: "{index}", "{error}" }
            }
        }
    }
}
