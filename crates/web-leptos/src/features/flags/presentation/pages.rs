//! Páginas de Feature Flags no web admin (Leptos SSR + hydrate).
//!
//! `/flags` e `/flags/{id}` exigem sessão (`RequireAuth`). Erros são exibidos
//! por completo (RN-008); a API decide o RBAC (403 chega como lista de erros).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::{
    ErrorItems, ErrorList, SelectField, SuccessNotice, TextArea, TextField,
};
use crate::features::flags::application::{
    ArchiveFlagUseCase, CreateFlagUseCase, EvaluateFlagUseCase, GetFlagUseCase, IFlagsApi,
    ListFlagHistoryUseCase, ListFlagsUseCase, UpdateFlagUseCase,
};
use crate::features::flags::domain::{
    optional_filter, parse_subjects, subjects_to_text, CreateFlagForm, FeatureFlag,
    FeatureFlagPage, FlagAuditPage, FlagEnvironment, FlagEvaluation, FlagFilter, FlagStatus,
    UpdateFlagForm,
};
use crate::features::flags::infrastructure::HttpFlagsApi;
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;

fn api() -> Arc<dyn IFlagsApi> {
    Arc::new(HttpFlagsApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn environment_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for environment in FlagEnvironment::all() {
        options.push((
            environment.as_str().to_string(),
            environment.label().to_string(),
        ));
    }
    options
}

fn environment_edit_options() -> Vec<(String, String)> {
    FlagEnvironment::all()
        .into_iter()
        .map(|environment| {
            (
                environment.as_str().to_string(),
                environment.label().to_string(),
            )
        })
        .collect()
}

fn status_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for status in FlagStatus::all() {
        options.push((status.as_str().to_string(), status.label().to_string()));
    }
    options
}

fn parse_rollout(raw: &str) -> Result<i64, String> {
    raw.trim()
        .parse::<i64>()
        .map_err(|_| "Rollout deve ser um número inteiro entre 0 e 100.".to_string())
}

fn snapshot_summary(snapshot: &serde_json::Value) -> String {
    let status = snapshot
        .get("status")
        .and_then(|value| value.as_str())
        .unwrap_or("-");
    let enabled = snapshot
        .get("enabled")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let rollout = snapshot
        .get("rollout_percentage")
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    format!("status={status}, enabled={enabled}, rollout={rollout}%")
}

fn evaluation_status_label(evaluation: &FlagEvaluation) -> &'static str {
    if evaluation.enabled {
        "Habilitada"
    } else {
        "Desabilitada"
    }
}

// ---------------------------------------------------------------------------
// /flags (listagem paginada + criação)
// ---------------------------------------------------------------------------

#[component]
pub fn FlagsPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <FlagsContent/>
        </RequireAuth>
    }
}

#[component]
fn FlagsContent() -> impl IntoView {
    let ctx = expect_session_context();
    let environment_filter = RwSignal::new(String::new());
    let status_filter = RwSignal::new(String::new());
    let query_filter = RwSignal::new(String::new());
    let page = RwSignal::new(1_u32);
    let reload = RwSignal::new(0_u32);

    let key = RwSignal::new(String::new());
    let environment = RwSignal::new("production".to_string());
    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let enabled = RwSignal::new(true);
    let rollout = RwSignal::new("0".to_string());
    let targets = RwSignal::new(String::new());
    let form_errors = RwSignal::new(Vec::<String>::new());
    let saving = RwSignal::new(false);
    let notice = RwSignal::new(String::new());

    let flags = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                environment_filter.get(),
                status_filter.get(),
                query_filter.get(),
                page.get(),
                reload.get(),
            )
        },
        move |(token, environment, status, query, page_number, _)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            let filter = FlagFilter::new(
                optional_filter(&environment),
                optional_filter(&status),
                optional_filter(&query),
                page_number,
                20,
            );
            ListFlagsUseCase::new(api())
                .execute(&token, filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if saving.get_untracked() {
            return;
        }
        form_errors.set(Vec::new());
        notice.set(String::new());
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            form_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let rollout_value = match parse_rollout(&rollout.get_untracked()) {
            Ok(value) => value,
            Err(message) => {
                form_errors.set(vec![message]);
                return;
            }
        };
        let description_value = description.get_untracked();
        let form = CreateFlagForm {
            key: key.get_untracked(),
            environment: environment.get_untracked(),
            name: name.get_untracked(),
            description: optional_filter(&description_value),
            enabled: enabled.get_untracked(),
            rollout_percentage: rollout_value,
            target_subjects: parse_subjects(&targets.get_untracked()),
        };
        saving.set(true);
        leptos::task::spawn_local(async move {
            let result = CreateFlagUseCase::new(api()).execute(&token, form).await;
            saving.set(false);
            match result {
                Ok(created) => {
                    notice.set(format!("Flag '{}' criada com sucesso.", created.key));
                    key.set(String::new());
                    name.set(String::new());
                    description.set(String::new());
                    enabled.set(true);
                    rollout.set("0".to_string());
                    targets.set(String::new());
                    page.set(1);
                    reload.update(|value| *value += 1);
                }
                Err(errors) => form_errors.set(errors_to_messages(errors)),
            }
        });
    };

    view! {
        <div class="space-y-6">
            <div>
                <h1 class="text-2xl font-bold">"Feature Flags"</h1>
                <p class="text-sm text-muted-foreground">
                    "Gerencie flags por ambiente, rollout percentual e allowlist de subjects."
                </p>
            </div>

            <section class="space-y-3 rounded-lg border border-border p-4">
                <h2 class="font-semibold">"Nova flag"</h2>
                <ErrorList errors=form_errors/>
                <Show when=move || !notice.get().is_empty()>
                    <SuccessNotice message=notice.get()/>
                </Show>
                <form class="grid gap-4 md:grid-cols-2" on:submit=on_submit>
                    <TextField
                        id="flag-key"
                        label="Chave (a-z, 0-9, ., _, -)"
                        value=key
                        on_input=Callback::new(move |value| key.set(value))
                    />
                    <SelectField
                        id="flag-environment"
                        label="Ambiente"
                        value=environment
                        options=environment_edit_options()
                        on_change=Callback::new(move |value| environment.set(value))
                    />
                    <TextField
                        id="flag-name"
                        label="Nome"
                        value=name
                        on_input=Callback::new(move |value| name.set(value))
                    />
                    <TextField
                        id="flag-rollout"
                        label="Rollout (%)"
                        input_type="number"
                        value=rollout
                        on_input=Callback::new(move |value| rollout.set(value))
                    />
                    <div class="md:col-span-2">
                        <TextArea
                            id="flag-description"
                            label="Descrição"
                            value=description
                            on_input=Callback::new(move |value| description.set(value))
                        />
                    </div>
                    <div class="md:col-span-2">
                        <TextArea
                            id="flag-targets"
                            label="Subjects alvo (separados por vírgula)"
                            value=targets
                            on_input=Callback::new(move |value| targets.set(value))
                        />
                    </div>
                    <label class="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            prop:checked=move || enabled.get()
                            on:change=move |ev| enabled.set(event_target_checked(&ev))
                        />
                        "Habilitada"
                    </label>
                    <div class="md:col-span-2">
                        <button
                            type="submit"
                            disabled=move || saving.get()
                            class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                        >
                            {move || if saving.get() { "Salvando…" } else { "Criar flag" }}
                        </button>
                    </div>
                </form>
            </section>

            <section class="space-y-3">
                <div class="flex flex-wrap items-end gap-4">
                    <h2 class="font-semibold">"Flags"</h2>
                    <div class="w-48">
                        <SelectField
                            id="flag-filter-environment"
                            label="Ambiente"
                            value=environment_filter
                            options=environment_filter_options()
                            on_change=Callback::new(move |value| {
                                environment_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-48">
                        <SelectField
                            id="flag-filter-status"
                            label="Status"
                            value=status_filter
                            options=status_filter_options()
                            on_change=Callback::new(move |value| {
                                status_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-64">
                        <TextField
                            id="flag-filter-q"
                            label="Busca (key ou nome)"
                            value=query_filter
                            required=false
                            on_input=Callback::new(move |value| {
                                query_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                </div>
                <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                    {move || match flags.get() {
                        None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                        Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                        Some(Ok(page_data)) if page_data.items.is_empty() => view! {
                            <p class="text-muted-foreground">"Nenhuma flag encontrada."</p>
                        }.into_any(),
                        Some(Ok(page_data)) => view! {
                            <FlagsTable page=page_data page_signal=page/>
                        }.into_any(),
                    }}
                </Transition>
            </section>
        </div>
    }
}

#[component]
fn FlagsTable(page: FeatureFlagPage, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = page.page;
    let total_pages = page.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-3">
            <p class="text-sm text-muted-foreground">
                {format!("{} flag(s) — página {} de {}", page.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Chave"</th>
                            <th class="px-3 py-2">"Ambiente"</th>
                            <th class="px-3 py-2">"Nome"</th>
                            <th class="px-3 py-2">"Status"</th>
                            <th class="px-3 py-2">"Toggle"</th>
                            <th class="px-3 py-2">"Rollout"</th>
                            <th class="px-3 py-2">"Atualizada em"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || page.items.clone()
                            key=|flag| flag.id.clone()
                            children=move |flag| {
                                let id = flag.id.clone();
                                let href = format!("/flags/{id}");
                                let environment = flag.environment_enum().label();
                                let status = flag.status_enum().label();
                                let toggle = if flag.enabled { "Habilitada" } else { "Desabilitada" };
                                let rollout = format!("{}%", flag.rollout_percentage);
                                view! {
                                    <tr class="border-t border-border">
                                        <td class="px-3 py-2 font-mono text-xs">
                                            <A href=href>{flag.key.clone()}</A>
                                        </td>
                                        <td class="px-3 py-2">{environment}</td>
                                        <td class="px-3 py-2">{flag.name.clone()}</td>
                                        <td class="px-3 py-2">{status}</td>
                                        <td class="px-3 py-2">{toggle}</td>
                                        <td class="px-3 py-2">{rollout}</td>
                                        <td class="px-3 py-2 text-xs text-muted-foreground">
                                            {flag.updated_at.clone()}
                                        </td>
                                    </tr>
                                }
                            }
                        />
                    </tbody>
                </table>
            </div>
            <div class="flex items-center gap-2">
                <button
                    type="button"
                    disabled=!has_previous
                    on:click=move |_| page_signal.update(|value| *value = value.saturating_sub(1).max(1))
                    class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50"
                >
                    "Anterior"
                </button>
                <button
                    type="button"
                    disabled=!has_next
                    on:click=move |_| page_signal.update(|value| *value += 1)
                    class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50"
                >
                    "Próxima"
                </button>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /flags/:id (edição, arquivamento, histórico e simulador de avaliação)
// ---------------------------------------------------------------------------

#[component]
pub fn FlagEditPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <FlagEditContent/>
        </RequireAuth>
    }
}

#[component]
fn FlagEditContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let reload = RwSignal::new(0_u32);
    let history_page = RwSignal::new(1_u32);

    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let enabled = RwSignal::new(true);
    let rollout = RwSignal::new("0".to_string());
    let targets = RwSignal::new(String::new());
    let form_errors = RwSignal::new(Vec::<String>::new());
    let notice = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let subject = RwSignal::new(String::new());
    let evaluation = RwSignal::new(Option::<FlagEvaluation>::None);
    let evaluation_errors = RwSignal::new(Vec::<String>::new());

    let flag = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
                reload.get(),
            )
        },
        move |(token, id, _)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            if id.trim().is_empty() {
                return Err(vec!["flag inválida".to_string()]);
            }
            GetFlagUseCase::new(api())
                .execute(&token, &id)
                .await
                .map_err(errors_to_messages)
        },
    );

    Effect::new(move |_| {
        if let Some(Ok(detail)) = flag.get() {
            name.set(detail.name.clone());
            description.set(detail.description.clone().unwrap_or_default());
            enabled.set(detail.enabled);
            rollout.set(detail.rollout_percentage.to_string());
            targets.set(subjects_to_text(&detail.target_subjects));
        }
    });

    let history = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
                history_page.get(),
                reload.get(),
            )
        },
        move |(token, id, page_number, _)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            if id.trim().is_empty() {
                return Err(vec!["flag inválida".to_string()]);
            }
            ListFlagHistoryUseCase::new(api())
                .execute(&token, &id, page_number, 10)
                .await
                .map_err(errors_to_messages)
        },
    );

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        form_errors.set(Vec::new());
        notice.set(String::new());
        let token = ctx.token().unwrap_or_default();
        let id = params.read().get("id").unwrap_or_default();
        if token.is_empty() {
            form_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let rollout_value = match parse_rollout(&rollout.get_untracked()) {
            Ok(value) => value,
            Err(message) => {
                form_errors.set(vec![message]);
                return;
            }
        };
        let form = UpdateFlagForm {
            name: Some(name.get_untracked()),
            description: Some(description.get_untracked()),
            enabled: Some(enabled.get_untracked()),
            rollout_percentage: Some(rollout_value),
            target_subjects: Some(parse_subjects(&targets.get_untracked())),
        };
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = UpdateFlagUseCase::new(api())
                .execute(&token, &id, form)
                .await;
            busy.set(false);
            match result {
                Ok(updated) => {
                    notice.set(format!("Flag '{}' atualizada.", updated.key));
                    reload.update(|value| *value += 1);
                }
                Err(errors) => form_errors.set(errors_to_messages(errors)),
            }
        });
    };

    let on_archive = move |_| {
        if busy.get_untracked() {
            return;
        }
        form_errors.set(Vec::new());
        notice.set(String::new());
        let token = ctx.token().unwrap_or_default();
        let id = params.read().get("id").unwrap_or_default();
        if token.is_empty() {
            form_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = ArchiveFlagUseCase::new(api()).execute(&token, &id).await;
            busy.set(false);
            match result {
                Ok(archived) => {
                    notice.set(format!("Flag '{}' arquivada.", archived.key));
                    reload.update(|value| *value += 1);
                }
                Err(errors) => form_errors.set(errors_to_messages(errors)),
            }
        });
    };

    let on_evaluate = move |_| {
        evaluation_errors.set(Vec::new());
        evaluation.set(None);
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            evaluation_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let Some(Ok(detail)) = flag.get() else {
            evaluation_errors.set(vec!["flag ainda não carregada".to_string()]);
            return;
        };
        let subject_value = optional_filter(&subject.get_untracked());
        let environment = detail.environment.clone();
        let key = detail.key.clone();
        leptos::task::spawn_local(async move {
            match EvaluateFlagUseCase::new(api())
                .execute(&token, &environment, &key, subject_value)
                .await
            {
                Ok(result) => evaluation.set(Some(result)),
                Err(errors) => evaluation_errors.set(errors_to_messages(errors)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-5xl space-y-6">
            <A href="/flags" attr:class="text-sm text-primary underline">"Voltar às flags"</A>
            <ErrorList errors=form_errors/>
            <Show when=move || !notice.get().is_empty()>
                <SuccessNotice message=notice.get()/>
            </Show>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match flag.get() {
                    None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(detail)) => {
                        let archived = detail.is_archived();
                        view! {
                            <FlagSummary flag=detail/>
                            <section class="space-y-3 rounded-lg border border-border p-4">
                                <h2 class="font-semibold">"Editar flag"</h2>
                                <form class="grid gap-4 md:grid-cols-2" on:submit=on_save>
                                    <TextField
                                        id="flag-edit-name"
                                        label="Nome"
                                        value=name
                                        on_input=Callback::new(move |value| name.set(value))
                                    />
                                    <TextField
                                        id="flag-edit-rollout"
                                        label="Rollout (%)"
                                        input_type="number"
                                        value=rollout
                                        on_input=Callback::new(move |value| rollout.set(value))
                                    />
                                    <div class="md:col-span-2">
                                        <TextArea
                                            id="flag-edit-description"
                                            label="Descrição"
                                            value=description
                                            on_input=Callback::new(move |value| description.set(value))
                                        />
                                    </div>
                                    <div class="md:col-span-2">
                                        <TextArea
                                            id="flag-edit-targets"
                                            label="Subjects alvo (separados por vírgula)"
                                            value=targets
                                            on_input=Callback::new(move |value| targets.set(value))
                                        />
                                    </div>
                                    <label class="flex items-center gap-2 text-sm">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || enabled.get()
                                            on:change=move |ev| enabled.set(event_target_checked(&ev))
                                        />
                                        "Habilitada"
                                    </label>
                                    <div class="flex flex-wrap gap-2 md:col-span-2">
                                        <button
                                            type="submit"
                                            disabled=move || busy.get()
                                            class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                                        >
                                            {move || if busy.get() { "Salvando…" } else { "Salvar alterações" }}
                                        </button>
                                        <button
                                            type="button"
                                            disabled=move || busy.get() || archived
                                            on:click=on_archive
                                            class="rounded-md border border-red-500/50 px-4 py-2 text-sm text-red-400 disabled:opacity-50"
                                        >
                                            "Arquivar flag"
                                        </button>
                                    </div>
                                </form>
                            </section>
                            <section class="space-y-3 rounded-lg border border-border p-4">
                                <h2 class="font-semibold">"Simular avaliação"</h2>
                                <ErrorList errors=evaluation_errors/>
                                <div class="flex flex-wrap items-end gap-3">
                                    <div class="w-72">
                                        <TextField
                                            id="flag-eval-subject"
                                            label="Subject (opcional)"
                                            value=subject
                                            required=false
                                            on_input=Callback::new(move |value| subject.set(value))
                                        />
                                    </div>
                                    <button
                                        type="button"
                                        on:click=on_evaluate
                                        class="rounded-md border border-border px-4 py-2 text-sm"
                                    >
                                        "Avaliar"
                                    </button>
                                </div>
                                <Show when=move || evaluation.get().is_some()>
                                    {move || evaluation.get().map(|result| view! {
                                        <div class="rounded-md bg-muted/30 px-3 py-2 text-sm">
                                            <p class="font-medium">
                                                {format!("{} ({})", evaluation_status_label(&result), result.reason_label())}
                                            </p>
                                            <p class="text-xs text-muted-foreground">
                                                {format!("environment={} key={} reason={}", result.environment, result.key, result.reason)}
                                            </p>
                                        </div>
                                    })}
                                </Show>
                            </section>
                            <section class="space-y-2">
                                <h2 class="font-semibold">"Histórico de auditoria"</h2>
                                <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando histórico…"</p> }>
                                    {move || match history.get() {
                                        None => view! { <p class="text-muted-foreground">"Carregando histórico…"</p> }.into_any(),
                                        Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                                        Some(Ok(page_data)) if page_data.items.is_empty() => view! {
                                            <p class="text-sm text-muted-foreground">"Nenhuma alteração registrada."</p>
                                        }.into_any(),
                                        Some(Ok(page_data)) => view! {
                                            <FlagHistoryTable page=page_data page_signal=history_page/>
                                        }.into_any(),
                                    }}
                                </Transition>
                            </section>
                        }.into_any()
                    }
                }}
            </Transition>
        </div>
    }
}

#[component]
fn FlagSummary(flag: FeatureFlag) -> impl IntoView {
    view! {
        <article class="space-y-3 rounded-lg border border-border p-4">
            <header class="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h1 class="text-2xl font-bold">{flag.name.clone()}</h1>
                    <p class="font-mono text-xs text-muted-foreground">
                        {format!("{} · {}", flag.key, flag.id)}
                    </p>
                </div>
                <span class="rounded-full bg-muted/40 px-3 py-1 text-sm">
                    {flag.status_enum().label()}
                </span>
            </header>
            <dl class="grid gap-3 text-sm md:grid-cols-3">
                <div>
                    <dt class="text-muted-foreground">"Ambiente"</dt>
                    <dd>{flag.environment_enum().label()}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Toggle"</dt>
                    <dd>{if flag.enabled { "Habilitada" } else { "Desabilitada" }}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Rollout"</dt>
                    <dd>{format!("{}%", flag.rollout_percentage)}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Allowlist"</dt>
                    <dd>{if flag.target_subjects.is_empty() { "—".to_string() } else { flag.targets_text() }}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Criada em"</dt>
                    <dd>{flag.created_at.clone()}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Atualizada em"</dt>
                    <dd>{flag.updated_at.clone()}</dd>
                </div>
            </dl>
            {flag.description.clone().map(|description| view! {
                <p class="text-sm text-muted-foreground">{description}</p>
            })}
        </article>
    }
}

#[component]
fn FlagHistoryTable(page: FlagAuditPage, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = page.page;
    let total_pages = page.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-2">
            <p class="text-sm text-muted-foreground">
                {format!("{} registro(s) — página {} de {}", page.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Quando"</th>
                            <th class="px-3 py-2">"Ação"</th>
                            <th class="px-3 py-2">"Ator"</th>
                            <th class="px-3 py-2">"Estado"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || page.items.clone()
                            key=|entry| entry.id
                            children=move |entry| {
                                let summary = snapshot_summary(&entry.snapshot);
                                view! {
                                    <tr class="border-t border-border">
                                        <td class="px-3 py-2 text-xs text-muted-foreground">
                                            {entry.changed_at.clone()}
                                        </td>
                                        <td class="px-3 py-2">{entry.action_label()}</td>
                                        <td class="px-3 py-2 font-mono text-xs">{entry.actor_id.clone()}</td>
                                        <td class="px-3 py-2 font-mono text-xs">{summary}</td>
                                    </tr>
                                }
                            }
                        />
                    </tbody>
                </table>
            </div>
            <div class="flex items-center gap-2">
                <button
                    type="button"
                    disabled=!has_previous
                    on:click=move |_| page_signal.update(|value| *value = value.saturating_sub(1).max(1))
                    class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50"
                >
                    "Anterior"
                </button>
                <button
                    type="button"
                    disabled=!has_next
                    on:click=move |_| page_signal.update(|value| *value += 1)
                    class="rounded-md border border-border px-3 py-1 text-sm disabled:opacity-50"
                >
                    "Próxima"
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_and_edit_options_cover_all_environments_and_statuses() {
        let filter_env = environment_filter_options();
        assert_eq!(filter_env.len(), 4);
        assert_eq!(filter_env[0], (String::new(), "Todos".to_string()));
        assert!(filter_env.iter().any(|(value, _)| value == "production"));
        assert_eq!(environment_edit_options().len(), 3);
        assert_eq!(environment_edit_options()[0].0, "development");

        let statuses = status_filter_options();
        assert_eq!(statuses.len(), 3);
        assert_eq!(statuses[0], (String::new(), "Todos".to_string()));
        assert_eq!(statuses[1], ("active".to_string(), "Ativa".to_string()));
        assert_eq!(
            statuses[2],
            ("archived".to_string(), "Arquivada".to_string())
        );
    }

    #[test]
    fn rollout_parser_accepts_integers_and_rejects_garbage() {
        assert_eq!(parse_rollout(" 50 "), Ok(50));
        assert_eq!(parse_rollout("0"), Ok(0));
        assert!(parse_rollout("abc").is_err());
        assert!(parse_rollout("").is_err());
    }

    #[test]
    fn snapshot_summary_and_evaluation_labels() {
        let summary = snapshot_summary(&serde_json::json!({
            "status": "archived",
            "enabled": false,
            "rollout_percentage": 25
        }));
        assert_eq!(summary, "status=archived, enabled=false, rollout=25%");
        assert_eq!(
            snapshot_summary(&serde_json::json!({})),
            "status=-, enabled=false, rollout=0%"
        );

        let enabled = FlagEvaluation {
            enabled: true,
            ..Default::default()
        };
        let disabled = FlagEvaluation {
            enabled: false,
            ..Default::default()
        };
        assert_eq!(evaluation_status_label(&enabled), "Habilitada");
        assert_eq!(evaluation_status_label(&disabled), "Desabilitada");
    }

    #[test]
    fn errors_to_messages_preserves_all_messages() {
        let mut errors = DomainErrors::single("primeiro");
        errors.extend(DomainErrors::single("segundo"));
        assert_eq!(errors_to_messages(errors), vec!["primeiro", "segundo"]);
    }
}
