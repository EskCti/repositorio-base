use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::{error_messages, AuthStore};
use crate::widgets::ErrorList;

#[component]
pub fn LoginView(
    email: String,
    password: String,
    errors: Vec<String>,
    loading: bool,
    on_email: EventHandler<String>,
    on_password: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_showcase: EventHandler<()>,
) -> Element {
    let submit_label = if loading { "Entrando..." } else { "Entrar" };
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "Entrar" }
            ErrorList { errors }
            form {
                class: "card",
                onsubmit: move |event| {
                    event.prevent_default();
                    on_submit.call(());
                },
                div { class: "field",
                    label { class: "field-label", r#for: "login-email", "E-mail" }
                    input {
                        id: "login-email",
                        class: "input",
                        r#type: "email",
                        value: "{email}",
                        disabled: loading,
                        oninput: move |event| on_email.call(event.value()),
                    }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "login-password", "Senha" }
                    input {
                        id: "login-password",
                        class: "input",
                        r#type: "password",
                        value: "{password}",
                        disabled: loading,
                        oninput: move |event| on_password.call(event.value()),
                    }
                }
                button { class: "button", r#type: "submit", disabled: loading, "{submit_label}" }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_showcase.call(()),
                    "Ver vitrine pública (Showcase)"
                }
            }
        }
    }
}

#[component]
pub fn LoginScreen() -> Element {
    let services = use_context::<AppServices>();
    let auth = use_context::<AuthStore>();
    let nav = use_navigator();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let errors = use_signal(Vec::<String>::new);
    let loading = use_signal(|| false);

    let on_submit = move |_| {
        if loading() {
            return;
        }
        let services: AppServices = services.clone();
        let auth = auth.clone();
        let nav = nav;
        let email_value = email();
        let password_value = password();
        spawn(async move {
            let mut errors = errors;
            let mut loading = loading;
            loading.set(true);
            errors.set(Vec::new());
            match services.login.execute(&email_value, &password_value).await {
                Ok(_) => {
                    auth.sync();
                    loading.set(false);
                    let _ = nav.push(Route::Home {});
                }
                Err(found) => {
                    loading.set(false);
                    errors.set(error_messages(&found));
                }
            }
        });
    };

    let on_showcase = move |_| {
        let nav = nav;
        let _ = nav.push(Route::Showcase {});
    };

    rsx! {
        LoginView {
            email: email(),
            password: password(),
            errors: errors(),
            loading: loading(),
            on_email: move |value| email.set(value),
            on_password: move |value| password.set(value),
            on_submit,
            on_showcase,
        }
    }
}
