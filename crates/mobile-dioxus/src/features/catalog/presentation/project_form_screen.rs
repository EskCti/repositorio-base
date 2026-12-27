use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::features::catalog::domain::value_objects::{ProjectDraft, PROJECT_STATUS_EDIT_OPTIONS};
use crate::navigation::Route;
use crate::services::AppServices;
use crate::shared::{error_messages, AuthStore};
use crate::widgets::{ErrorList, LoadingState};

#[allow(clippy::too_many_arguments)]
#[component]
pub fn ProjectFormView(
    is_edit: bool,
    archived: bool,
    name: String,
    description: String,
    start: String,
    end: String,
    owner_id: String,
    status: String,
    errors: Vec<String>,
    loading: bool,
    saving: bool,
    on_name: EventHandler<String>,
    on_description: EventHandler<String>,
    on_start: EventHandler<String>,
    on_end: EventHandler<String>,
    on_owner: EventHandler<String>,
    on_status: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    let title = if is_edit {
        "Editar projeto"
    } else {
        "Novo projeto"
    };
    let submit_label = if saving {
        "Salvando..."
    } else {
        "Salvar projeto"
    };
    let disabled = loading || saving || archived;
    rsx! {
        section { class: "screen",
            h1 { class: "screen-title", "{title}" }
            if loading {
                LoadingState { message: "Carregando projeto...".to_string() }
            } else {
                ErrorList { errors }
                if archived {
                    p { class: "muted", "Projeto arquivado (somente leitura)." }
                }
                form {
                    class: "card",
                    onsubmit: move |event| {
                        event.prevent_default();
                        on_submit.call(());
                    },
                    div { class: "field",
                        label { class: "field-label", r#for: "project-name", "Nome" }
                        input {
                            id: "project-name",
                            class: "input",
                            value: "{name}",
                            disabled,
                            oninput: move |event| on_name.call(event.value()),
                        }
                    }
                    div { class: "field",
                        label { class: "field-label", r#for: "project-description", "Descrição" }
                        textarea {
                            id: "project-description",
                            class: "textarea",
                            value: "{description}",
                            disabled,
                            oninput: move |event| on_description.call(event.value()),
                        }
                    }
                    div { class: "field",
                        label { class: "field-label", r#for: "project-start", "Início (AAAA-MM-DD)" }
                        input {
                            id: "project-start",
                            class: "input",
                            value: "{start}",
                            placeholder: "AAAA-MM-DD",
                            disabled,
                            oninput: move |event| on_start.call(event.value()),
                        }
                    }
                    div { class: "field",
                        label { class: "field-label", r#for: "project-end", "Término (AAAA-MM-DD)" }
                        input {
                            id: "project-end",
                            class: "input",
                            value: "{end}",
                            placeholder: "AAAA-MM-DD",
                            disabled,
                            oninput: move |event| on_end.call(event.value()),
                        }
                    }
                    div { class: "field",
                        label { class: "field-label", r#for: "project-owner", "Owner (ID)" }
                        input {
                            id: "project-owner",
                            class: "input",
                            value: "{owner_id}",
                            disabled,
                            oninput: move |event| on_owner.call(event.value()),
                        }
                    }
                    if is_edit {
                        div { class: "field",
                            label { class: "field-label", r#for: "project-status", "Status" }
                            select {
                                id: "project-status",
                                class: "select",
                                value: "{status}",
                                disabled,
                                onchange: move |event| on_status.call(event.value()),
                                for option_status in PROJECT_STATUS_EDIT_OPTIONS {
                                    option { value: "{option_status}", selected: status == option_status, "{option_status}" }
                                }
                            }
                        }
                    }
                    if !archived {
                        button { class: "button", r#type: "submit", disabled, "{submit_label}" }
                    }
                }
            }
            div { class: "row",
                button {
                    class: "button-link",
                    r#type: "button",
                    onclick: move |_| on_back.call(()),
                    "Voltar"
                }
            }
        }
    }
}

#[component]
pub fn ProjectFormScreen(project_id: Option<String>) -> Element {
    let services = use_context::<AppServices>();
    let auth = use_context::<AuthStore>();
    let nav = use_navigator();

    let default_owner = auth
        .user()
        .map(|user| user.id().to_string())
        .unwrap_or_default();
    let is_edit = project_id.is_some();

    let mut name = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut start = use_signal(String::new);
    let mut end = use_signal(String::new);
    let mut owner_id = use_signal(|| default_owner);
    let mut status = use_signal(String::new);
    let errors = use_signal(Vec::<String>::new);
    let loading = use_signal(|| is_edit);
    let saving = use_signal(|| false);
    let archived = use_signal(|| false);

    let load_services = services.clone();
    let initial_id = project_id.clone();
    use_effect(move || {
        let Some(id) = initial_id.clone() else {
            return;
        };
        let services = load_services.clone();
        spawn(async move {
            let mut name = name;
            let mut description = description;
            let mut start = start;
            let mut end = end;
            let mut owner_id = owner_id;
            let mut status = status;
            let mut errors = errors;
            let mut loading = loading;
            let mut archived = archived;
            loading.set(true);
            match services.load_project.execute(&id).await {
                Ok(project) => {
                    let is_archived = project.is_archived();
                    name.set(project.name);
                    description.set(project.description);
                    start.set(project.start.unwrap_or_default());
                    end.set(project.end.unwrap_or_default());
                    owner_id.set(project.owner_id);
                    status.set(project.status);
                    archived.set(is_archived);
                    errors.set(Vec::new());
                }
                Err(found) => {
                    errors.set(error_messages(&found));
                }
            }
            loading.set(false);
        });
    });

    let submit_services = services.clone();
    let submit_project_id = project_id.clone();
    let on_submit = move |_| {
        if loading() || saving() || archived() {
            return;
        }
        let status_opt = if submit_project_id.is_some() {
            Some(status())
        } else {
            None
        };
        let draft = match ProjectDraft::try_new(
            &name(),
            &description(),
            &start(),
            &end(),
            &owner_id(),
            status_opt.as_deref(),
        ) {
            Ok(draft) => draft,
            Err(found) => {
                let mut errors = errors;
                errors.set(error_messages(&found));
                return;
            }
        };
        let services = submit_services.clone();
        let project_id = submit_project_id.clone();
        let nav = nav;
        spawn(async move {
            let mut saving = saving;
            let mut errors = errors;
            saving.set(true);
            errors.set(Vec::new());
            match services
                .save_project
                .execute(project_id.as_deref(), draft)
                .await
            {
                Ok(project) => {
                    saving.set(false);
                    let _ = nav.push(Route::ProjectDetail { id: project.id });
                }
                Err(found) => {
                    saving.set(false);
                    errors.set(error_messages(&found));
                }
            }
        });
    };

    rsx! {
        ProjectFormView {
            is_edit,
            archived: archived(),
            name: name(),
            description: description(),
            start: start(),
            end: end(),
            owner_id: owner_id(),
            status: status(),
            errors: errors(),
            loading: loading(),
            saving: saving(),
            on_name: move |value| name.set(value),
            on_description: move |value| description.set(value),
            on_start: move |value| start.set(value),
            on_end: move |value| end.set(value),
            on_owner: move |value| owner_id.set(value),
            on_status: move |value| status.set(value),
            on_submit,
            on_back: move |_| {
                let nav = nav;
                let _ = nav.push(Route::Projects {});
            },
        }
    }
}
