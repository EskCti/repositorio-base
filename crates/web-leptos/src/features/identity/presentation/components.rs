//! Componentes reutilizáveis de apresentação do Identity (Tailwind).

use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::identity::domain::{Role, UserSummary};

/// Lista de erros reativa (formulários). Exibe **todas** as mensagens (RN-008).
#[component]
pub fn ErrorList(errors: RwSignal<Vec<String>>) -> impl IntoView {
    view! {
        <Show when=move || !errors.get().is_empty()>
            <ul
                class="list-disc space-y-1 rounded-md bg-red-500/10 px-5 py-3 text-sm text-red-400"
                role="alert"
                aria-live="assertive"
            >
                <For
                    each=move || errors.get()
                    key=|message| message.clone()
                    children=move |message| view! { <li>{message}</li> }
                />
            </ul>
        </Show>
    }
}

/// Lista de erros estática (para erros vindos de `Resource`).
#[component]
pub fn ErrorItems(errors: Vec<String>) -> impl IntoView {
    view! {
        <ul
            class="list-disc space-y-1 rounded-md bg-red-500/10 px-5 py-3 text-sm text-red-400"
            role="alert"
            aria-live="assertive"
        >
            <For
                each=move || errors.clone()
                key=|message| message.clone()
                children=move |message| view! { <li>{message}</li> }
            />
        </ul>
    }
}

/// Feedback de sucesso acessível.
#[component]
pub fn SuccessNotice(#[prop(into)] message: String) -> impl IntoView {
    view! {
        <p
            class="rounded-md bg-emerald-500/10 px-3 py-2 text-sm text-emerald-400"
            role="status"
        >
            {message}
        </p>
    }
}

/// Tabela de usuários com link para troca de papel.
#[component]
pub fn UserTable(users: Vec<UserSummary>) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class="w-full border-collapse text-sm">
                <caption class="sr-only">"Lista de usuários"</caption>
                <thead>
                    <tr class="border-b border-border text-left">
                        <th scope="col" class="p-2">"Nome"</th>
                        <th scope="col" class="p-2">"Email"</th>
                        <th scope="col" class="p-2">"Papel"</th>
                        <th scope="col" class="p-2">"Status"</th>
                        <th scope="col" class="p-2">"Ações"</th>
                    </tr>
                </thead>
                <tbody>
                    <For
                        each=move || users.clone()
                        key=|user| user.id.clone()
                        children=move |user| {
                            let role_href = format!("/users/{}/role", user.id);
                            let is_admin = user.role == Role::Admin;
                            view! {
                                <tr class="border-b border-border/50">
                                    <td class="p-2">{user.name}</td>
                                    <td class="p-2">{user.email}</td>
                                    <td class="p-2">
                                        <span class=if is_admin {
                                            "rounded bg-primary/20 px-2 py-0.5 text-xs text-primary"
                                        } else {
                                            "rounded bg-muted px-2 py-0.5 text-xs"
                                        }>
                                            {user.role.label()}
                                        </span>
                                    </td>
                                    <td class="p-2">{user.status.label()}</td>
                                    <td class="p-2">
                                        <A
                                            href=role_href
                                            attr:class="text-primary underline"
                                        >
                                            "Alterar papel"
                                        </A>
                                    </td>
                                </tr>
                            }
                        }
                    />
                </tbody>
            </table>
        </div>
    }
}

/// Campo de texto com label acessível.
#[component]
pub fn TextField(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(into)] on_input: Callback<String>,
    #[prop(default = "text")] input_type: &'static str,
    #[prop(default = false)] autofocus: bool,
    #[prop(default = "")] autocomplete: &'static str,
) -> impl IntoView {
    let id_for = id.clone();
    let input_id = id.clone();
    view! {
        <div class="space-y-1">
            <label for=id_for class="block text-sm font-medium">{label}</label>
            <input
                id=input_id
                type=input_type
                autocomplete=autocomplete
                autofocus=autofocus
                required=true
                class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                prop:value=move || value.get()
                on:input=move |ev| on_input.run(event_target_value(&ev))
            />
        </div>
    }
}
