use dioxus::prelude::*;

#[component]
pub fn BottomNav(
    on_portfolio: EventHandler<()>,
    on_showcase: EventHandler<()>,
    on_profile: EventHandler<()>,
) -> Element {
    rsx! {
        nav { class: "bottom-nav",
            button {
                r#type: "button",
                onclick: move |_| on_portfolio.call(()),
                "Portfólio"
            }
            button {
                r#type: "button",
                onclick: move |_| on_showcase.call(()),
                "Showcase"
            }
            button {
                r#type: "button",
                onclick: move |_| on_profile.call(()),
                "Perfil"
            }
        }
    }
}
