//! Componentes de apresentação do Catalog (Tailwind).

use leptos::prelude::*;

/// Lista de erros reativa (formulários) — exibe todas as mensagens (RN-008).
#[component]
pub fn ErrorList(errors: RwSignal<Vec<String>>) -> impl IntoView {
    let entries = move || {
        errors
            .get()
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, String)>>()
    };
    view! {
        <Show when=move || !errors.get().is_empty()>
            <ul
                class="list-disc space-y-1 rounded-md bg-red-500/10 px-5 py-3 text-sm text-red-400"
                role="alert"
            >
                <For
                    each=entries
                    key=|(index, _)| *index
                    children=move |(_, message)| view! { <li>{message}</li> }
                />
            </ul>
        </Show>
    }
}

/// Lista de erros estática (erros de `Resource`).
#[component]
pub fn ErrorItems(errors: Vec<String>) -> impl IntoView {
    let entries = errors
        .into_iter()
        .enumerate()
        .collect::<Vec<(usize, String)>>();
    view! {
        <ul class="list-disc space-y-1 rounded-md bg-red-500/10 px-5 py-3 text-sm text-red-400" role="alert">
            <For
                each=move || entries.clone()
                key=|(index, _)| *index
                children=move |(_, message)| view! { <li>{message}</li> }
            />
        </ul>
    }
}

/// Feedback de sucesso.
#[component]
pub fn SuccessNotice(#[prop(into)] message: String) -> impl IntoView {
    view! {
        <p class="rounded-md bg-emerald-500/10 px-3 py-2 text-sm text-emerald-400" role="status">
            {message}
        </p>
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
    #[prop(default = true)] required: bool,
) -> impl IntoView {
    let id_for = id.clone();
    let input_id = id.clone();
    view! {
        <div class="space-y-1">
            <label for=id_for class="block text-sm font-medium">{label}</label>
            <input
                id=input_id
                type=input_type
                autofocus=autofocus
                required=required
                class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                prop:value=move || value.get()
                on:input=move |ev| on_input.run(event_target_value(&ev))
            />
        </div>
    }
}

/// Área de texto com label acessível.
#[component]
pub fn TextArea(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(into)] on_input: Callback<String>,
) -> impl IntoView {
    let id_for = id.clone();
    let area_id = id.clone();
    view! {
        <div class="space-y-1">
            <label for=id_for class="block text-sm font-medium">{label}</label>
            <textarea
                id=area_id
                rows="3"
                class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                prop:value=move || value.get()
                on:input=move |ev| on_input.run(event_target_value(&ev))
            ></textarea>
        </div>
    }
}

/// Select com label acessível; `options` é (valor, rótulo).
#[component]
pub fn SelectField(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(into)] options: Vec<(String, String)>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let id_for = id.clone();
    let select_id = id.clone();
    view! {
        <div class="space-y-1">
            <label for=id_for class="block text-sm font-medium">{label}</label>
            <select
                id=select_id
                class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                prop:value=move || value.get()
                on:change=move |ev| on_change.run(event_target_value(&ev))
            >
                {options
                    .into_iter()
                    .map(|(option_value, option_label)| {
                        view! { <option value=option_value>{option_label}</option> }
                    })
                    .collect_view()}
            </select>
        </div>
    }
}
