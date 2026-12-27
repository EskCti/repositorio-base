use dioxus::prelude::*;
use dioxus_router::use_navigator;

use super::routes::Route;
use crate::widgets::BottomNav;

#[component]
pub fn AppShell(children: Element) -> Element {
    let nav = use_navigator();
    rsx! {
        div { class: "app-shell",
            {children}
            BottomNav {
                on_portfolio: move |_| {
                    let _ = nav.push(Route::Home {});
                },
                on_showcase: move |_| {
                    let _ = nav.push(Route::Showcase {});
                },
                on_profile: move |_| {
                    let _ = nav.push(Route::Profile {});
                },
            }
        }
    }
}
