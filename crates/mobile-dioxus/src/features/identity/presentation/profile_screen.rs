use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::{error_messages, AuthStore};
use crate::widgets::{ErrorList, LoadingState};

#[component]
pub fn ProfileView(
    name: String,
    email: String,
    role: String,
    status: String,
    created_at: String,
    errors: Vec<String>,
    loading: bool,
    saving: bool,
    on_name: EventHandler<String>,
    on_email: EventHandler<String>,
    on_save: EventHandler<()>,
    on_logout: EventHandler<()>,
) -> Element {
    let save_label = if saving {
        "Salvando..."
    } else {
        "Salvar perfil"
    };
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "Perfil" }
            if loading {
                LoadingState { message: "Carregando perfil...".to_string() }
            } else {
                ErrorList { errors }
                form {
                    class: "card",
                    onsubmit: move |event| {
                        event.prevent_default();
                        on_save.call(());
                    },
                    div { class: "field",
                        label { class: "field-label", r#for: "profile-name", "Nome" }
                        input {
                            id: "profile-name",
                            class: "input",
                            value: "{name}",
                            disabled: saving,
                            oninput: move |event| on_name.call(event.value()),
                        }
                    }
                    div { class: "field",
                        label { class: "field-label", r#for: "profile-email", "E-mail" }
                        input {
                            id: "profile-email",
                            class: "input",
                            r#type: "email",
                            value: "{email}",
                            disabled: saving,
                            oninput: move |event| on_email.call(event.value()),
                        }
                    }
                    div { class: "field",
                        span { class: "field-label", "Papel" }
                        span { class: "muted", "{role}" }
                    }
                    div { class: "field",
                        span { class: "field-label", "Status" }
                        span { class: "muted", "{status}" }
                    }
                    div { class: "field",
                        span { class: "field-label", "Criado em" }
                        span { class: "muted", "{created_at}" }
                    }
                    button { class: "button", r#type: "submit", disabled: saving, "{save_label}" }
                }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_logout.call(()),
                    "Sair"
                }
            }
        }
    }
}

#[component]
pub fn ProfileScreen() -> Element {
    let services = use_context::<AppServices>();
    let auth = use_context::<AuthStore>();
    let nav = use_navigator();

    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut role = use_signal(String::new);
    let mut status = use_signal(String::new);
    let mut created_at = use_signal(String::new);
    let errors = use_signal(Vec::<String>::new);
    let loading = use_signal(|| true);
    let saving = use_signal(|| false);

    let load_services = services.clone();
    use_effect(move || {
        let services = load_services.clone();
        spawn(async move {
            let mut name = name;
            let mut email = email;
            let mut role = role;
            let mut status = status;
            let mut created_at = created_at;
            let mut errors = errors;
            let mut loading = loading;
            loading.set(true);
            match services.load_profile.execute().await {
                Ok(profile) => {
                    name.set(profile.name().to_string());
                    email.set(profile.email().to_string());
                    role.set(profile.role().to_string());
                    status.set(profile.status().to_string());
                    created_at.set(profile.created_at().to_string());
                    errors.set(Vec::new());
                }
                Err(found) => {
                    errors.set(error_messages(&found));
                }
            }
            loading.set(false);
        });
    });

    let save_services = services.clone();
    let save_auth = auth.clone();
    let on_save = move |_| {
        if saving() {
            return;
        }
        let services = save_services.clone();
        let auth = save_auth.clone();
        let name_value = name();
        let email_value = email();
        spawn(async move {
            let mut saving = saving;
            let mut errors = errors;
            saving.set(true);
            errors.set(Vec::new());
            match services
                .update_profile
                .execute(&name_value, &email_value)
                .await
            {
                Ok(profile) => {
                    auth.sync();
                    name.set(profile.name().to_string());
                    email.set(profile.email().to_string());
                    role.set(profile.role().to_string());
                    status.set(profile.status().to_string());
                    created_at.set(profile.created_at().to_string());
                    saving.set(false);
                }
                Err(found) => {
                    saving.set(false);
                    errors.set(error_messages(&found));
                }
            }
        });
    };

    let logout_services = services.clone();
    let logout_auth = auth.clone();
    let on_logout = move |_| {
        let services = logout_services.clone();
        let auth = logout_auth.clone();
        let nav = nav;
        spawn(async move {
            let _ = services.logout.execute().await;
            auth.sync();
            let _ = nav.push(Route::Login {});
        });
    };

    rsx! {
        ProfileView {
            name: name(),
            email: email(),
            role: role(),
            status: status(),
            created_at: created_at(),
            errors: errors(),
            loading: loading(),
            saving: saving(),
            on_name: move |value| name.set(value),
            on_email: move |value| email.set(value),
            on_save,
            on_logout,
        }
    }
}
