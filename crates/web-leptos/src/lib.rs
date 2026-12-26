#![recursion_limit = "512"]

pub mod app;
pub mod components;
pub mod features;
pub mod layouts;
pub mod pages;
pub mod shared;

/// Entry point de hidratação do bundle wasm (cargo-leptos chama `mod.hydrate()`).
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use leptos::prelude::*;

    leptos::mount::hydrate_body(|| view! { <crate::app::App/> });
}
