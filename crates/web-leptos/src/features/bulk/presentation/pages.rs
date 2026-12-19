//! Páginas do Bulk Process no web admin (Leptos SSR + hydrate).
//!
//! `/bulk` e `/bulk/{id}` exigem sessão (`RequireAuth`). Erros são exibidos
//! por completo (RN-008) e o detalhe faz polling de 2s enquanto o job está
//! `Pending`/`Processing`.

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use shared_kernel::DomainErrors;

use crate::features::bulk::application::{
    CreateBulkJobUseCase, GetBulkJobUseCase, IBulkApi, ListBulkJobErrorsUseCase,
    ListBulkJobsUseCase,
};
use crate::features::bulk::domain::{
    BulkJob, BulkJobFilter, BulkJobForm, BulkJobPage, BulkJobStatus, BulkRowError, BulkRowErrorPage,
};
use crate::features::bulk::infrastructure::HttpBulkApi;
use crate::features::catalog::presentation::components::{
    ErrorItems, ErrorList, SelectField, SuccessNotice,
};
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;

fn api() -> Arc<dyn IBulkApi> {
    Arc::new(HttpBulkApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn status_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for status in BulkJobStatus::all() {
        options.push((status.as_str().to_string(), status.label().to_string()));
    }
    options
}

fn format_error_row(error: &BulkRowError) -> String {
    match error
        .field
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
    {
        Some(field) => format!("{} ({field})", error.message),
        None => error.message.clone(),
    }
}

fn empty_errors_page(page: u32, per_page: u32) -> BulkRowErrorPage {
    BulkRowErrorPage {
        items: Vec::new(),
        page,
        per_page,
        total: 0,
    }
}

// ---------------------------------------------------------------------------
// Leitura de arquivo no browser (wasm) via FileReader
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
fn read_selected_file(
    input: &web_sys::HtmlInputElement,
    selected_name: RwSignal<String>,
    content_text: RwSignal<String>,
    errors: RwSignal<Vec<String>>,
) {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    let Some(file) = input.files().and_then(|files| files.get(0)) else {
        selected_name.set(String::new());
        content_text.set(String::new());
        return;
    };
    selected_name.set(file.name());
    content_text.set(String::new());
    errors.set(Vec::new());

    let reader = match web_sys::FileReader::new() {
        Ok(reader) => reader,
        Err(_) => {
            errors.set(vec!["Não foi possível ler o arquivo.".into()]);
            return;
        }
    };
    let reader_for_callback = reader.clone();
    let onload = Closure::<dyn FnMut()>::new(move || match reader_for_callback.result() {
        Ok(value) => match value.as_string() {
            Some(text) => {
                content_text.set(text);
                errors.set(Vec::new());
            }
            None => errors.set(vec!["O arquivo precisa ser texto UTF-8.".into()]),
        },
        Err(_) => errors.set(vec!["Falha ao ler o arquivo.".into()]),
    });
    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
    onload.forget();
    if reader.read_as_text(&file).is_err() {
        errors.set(vec!["Falha ao ler o arquivo.".into()]);
    }
}

// ---------------------------------------------------------------------------
// /bulk (upload + listagem paginada)
// ---------------------------------------------------------------------------

#[component]
pub fn BulkJobsPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <BulkJobsContent/>
        </RequireAuth>
    }
}

#[component]
fn BulkJobsContent() -> impl IntoView {
    let ctx = expect_session_context();
    let status_filter = RwSignal::new(String::new());
    let page = RwSignal::new(1_u32);
    let reload = RwSignal::new(0_u32);

    let selected_name = RwSignal::new(String::new());
    let content_text = RwSignal::new(String::new());
    let upload_errors = RwSignal::new(Vec::<String>::new());
    let uploading = RwSignal::new(false);
    let notice = RwSignal::new(String::new());

    let jobs = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                status_filter.get(),
                page.get(),
                reload.get(),
            )
        },
        move |(token, status, page_number, _)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            let filter = BulkJobFilter::new(
                if status.trim().is_empty() {
                    None
                } else {
                    Some(status)
                },
                page_number,
                20,
            );
            ListBulkJobsUseCase::new(api())
                .execute(&token, filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    let on_file_change = move |ev: leptos::ev::Event| {
        #[cfg(target_arch = "wasm32")]
        {
            let input = event_target::<web_sys::HtmlInputElement>(&ev);
            read_selected_file(&input, selected_name, content_text, upload_errors);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&ev, selected_name, content_text, upload_errors);
        }
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if uploading.get_untracked() {
            return;
        }
        upload_errors.set(Vec::new());
        notice.set(String::new());
        if selected_name.get_untracked().trim().is_empty() {
            upload_errors.set(vec!["Selecione um arquivo CSV ou XML.".to_string()]);
            return;
        }
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            upload_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        uploading.set(true);
        let form = BulkJobForm {
            file_name: selected_name.get_untracked(),
            content: content_text.get_untracked(),
        };
        leptos::task::spawn_local(async move {
            let result = CreateBulkJobUseCase::new(api()).execute(&token, form).await;
            uploading.set(false);
            match result {
                Ok(created) => {
                    let message = if created.deduplicated {
                        format!(
                            "Arquivo já enviado anteriormente: job {} (deduplicado).",
                            created.job.id
                        )
                    } else {
                        format!("Job {} criado e enfileirado.", created.job.id)
                    };
                    notice.set(message);
                    selected_name.set(String::new());
                    content_text.set(String::new());
                    page.set(1);
                    reload.update(|value| *value += 1);
                }
                Err(errors) => upload_errors.set(errors_to_messages(errors)),
            }
        });
    };

    view! {
        <div class="space-y-6">
            <div>
                <h1 class="text-2xl font-bold">"Processamento em Lote"</h1>
                <p class="text-sm text-muted-foreground">
                    "Envie arquivos CSV/XML de pedidos e acompanhe o processamento e os erros por linha."
                </p>
            </div>

            <section class="space-y-3 rounded-lg border border-border p-4">
                <h2 class="font-semibold">"Enviar arquivo"</h2>
                <ErrorList errors=upload_errors/>
                <Show when=move || !notice.get().is_empty()>
                    <SuccessNotice message=notice.get()/>
                </Show>
                <form class="space-y-3" on:submit=on_submit>
                    <div class="space-y-1">
                        <label for="bulk-file" class="block text-sm font-medium">
                            "Arquivo CSV ou XML (máx. 10 MB)"
                        </label>
                        <input
                            id="bulk-file"
                            type="file"
                            accept=".csv,.xml,text/csv,application/xml,text/xml"
                            class="block w-full text-sm text-muted-foreground"
                            on:change=on_file_change
                        />
                        <Show when=move || !selected_name.get().is_empty()>
                            <p class="text-xs text-muted-foreground">
                                {move || format!("Selecionado: {}", selected_name.get())}
                            </p>
                        </Show>
                    </div>
                    <button
                        type="submit"
                        disabled=move || uploading.get()
                        class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                    >
                        {move || if uploading.get() { "Enviando…" } else { "Enviar" }}
                    </button>
                </form>
            </section>

            <section class="space-y-3">
                <div class="flex flex-wrap items-end justify-between gap-4">
                    <h2 class="font-semibold">"Jobs"</h2>
                    <div class="w-56">
                        <SelectField
                            id="bulk-filter-status"
                            label="Status"
                            value=status_filter
                            options=status_filter_options()
                            on_change=Callback::new(move |value| {
                                status_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                </div>

                <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                    {move || match jobs.get() {
                        None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                        Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                        Some(Ok(page_data)) if page_data.items.is_empty() => view! {
                            <p class="text-muted-foreground">"Nenhum job encontrado."</p>
                        }.into_any(),
                        Some(Ok(page_data)) => view! {
                            <BulkJobsTable page=page_data page_signal=page/>
                        }.into_any(),
                    }}
                </Transition>
            </section>
        </div>
    }
}

#[component]
fn BulkJobsTable(page: BulkJobPage, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = page.page;
    let total_pages = page.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-3">
            <p class="text-sm text-muted-foreground">
                {format!("{} job(s) — página {} de {}", page.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Job"</th>
                            <th class="px-3 py-2">"Arquivo"</th>
                            <th class="px-3 py-2">"Status"</th>
                            <th class="px-3 py-2">"Progresso"</th>
                            <th class="px-3 py-2">"Criado em"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || page.items.clone()
                            key=|job| job.id.clone()
                            children=move |job| {
                                let id = job.id.clone();
                                let href = format!("/bulk/{id}");
                                let file = format!("{} ({})", job.file_name, job.format);
                                let status = job.status_enum().label();
                                let progress = job.progress_label();
                                let created_at = job.created_at.clone();
                                view! {
                                    <tr class="border-t border-border">
                                        <td class="px-3 py-2 font-mono text-xs">
                                            <A href=href>{id}</A>
                                        </td>
                                        <td class="px-3 py-2">{file}</td>
                                        <td class="px-3 py-2">{status}</td>
                                        <td class="px-3 py-2">{progress}</td>
                                        <td class="px-3 py-2 text-xs text-muted-foreground">
                                            {created_at}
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
// /bulk/:id (detalhe com polling e relatório paginado de erros)
// ---------------------------------------------------------------------------

#[component]
pub fn BulkJobDetailPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <BulkJobDetailContent/>
        </RequireAuth>
    }
}

#[component]
fn BulkJobDetailContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let tick = RwSignal::new(0_u32);
    let terminal = RwSignal::new(false);

    #[cfg(target_arch = "wasm32")]
    {
        set_interval(
            move || {
                if !terminal.get_untracked() {
                    tick.update(|value| *value += 1);
                }
            },
            std::time::Duration::from_secs(2),
        );
    }

    let job = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
                tick.get(),
            )
        },
        move |(token, id, _)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            if id.trim().is_empty() {
                return Err(vec!["job inválido".to_string()]);
            }
            GetBulkJobUseCase::new(api())
                .execute(&token, &id)
                .await
                .map_err(errors_to_messages)
        },
    );

    Effect::new(move |_| {
        let done = job
            .get()
            .and_then(Result::ok)
            .map(|job| job.status_enum().is_terminal())
            .unwrap_or(false);
        if done {
            terminal.set(true);
        }
    });

    let error_page = RwSignal::new(1_u32);
    let errors_enabled = Memo::new(move |_| {
        job.get()
            .and_then(Result::ok)
            .map(|job| job.error_rows > 0 || job.status_enum().is_terminal())
            .unwrap_or(false)
    });
    let row_errors = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
                error_page.get(),
                errors_enabled.get(),
            )
        },
        move |(token, id, page_number, enabled)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            if !enabled || id.trim().is_empty() {
                return Ok(empty_errors_page(page_number, 20));
            }
            ListBulkJobErrorsUseCase::new(api())
                .execute(&token, &id, page_number, 20)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="mx-auto max-w-5xl space-y-4">
            <A href="/bulk" attr:class="text-sm text-primary underline">"Voltar aos jobs"</A>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match job.get() {
                    None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(detail)) => view! {
                        <BulkJobSummary job=detail/>
                    }.into_any(),
                }}
            </Transition>

            <Show when=move || errors_enabled.get()>
                <section class="space-y-2">
                    <h2 class="font-semibold">"Erros por linha"</h2>
                    <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando erros…"</p> }>
                        {move || match row_errors.get() {
                            None => view! { <p>"Carregando erros…"</p> }.into_any(),
                            Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                            Some(Ok(page_data)) if page_data.total == 0 => view! {
                                <p class="text-sm text-muted-foreground">"Nenhum erro encontrado."</p>
                            }.into_any(),
                            Some(Ok(page_data)) => view! {
                                <BulkRowErrorsTable page=page_data page_signal=error_page/>
                            }.into_any(),
                        }}
                    </Transition>
                </section>
            </Show>
        </div>
    }
}

#[component]
fn BulkJobSummary(job: BulkJob) -> impl IntoView {
    view! {
        <article class="space-y-3 rounded-lg border border-border p-4">
            <header class="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h1 class="text-2xl font-bold">{job.file_name.clone()}</h1>
                    <p class="font-mono text-xs text-muted-foreground">{job.id.clone()}</p>
                </div>
                <span class="rounded-full bg-muted/40 px-3 py-1 text-sm">
                    {job.status_enum().label()}
                </span>
            </header>
            <dl class="grid gap-3 text-sm md:grid-cols-3">
                <div>
                    <dt class="text-muted-foreground">"Progresso"</dt>
                    <dd>{job.progress_label()}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Sucesso / erros"</dt>
                    <dd>{format!("{} / {}", job.success_rows, job.error_rows)}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Formato / tamanho"</dt>
                    <dd>{format!("{} · {} bytes", job.format, job.file_size_bytes)}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Criado em"</dt>
                    <dd>{job.created_at.clone()}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Iniciado em"</dt>
                    <dd>{job.started_at.clone().unwrap_or_else(|| "—".to_string())}</dd>
                </div>
                <div>
                    <dt class="text-muted-foreground">"Finalizado em"</dt>
                    <dd>{job.finished_at.clone().unwrap_or_else(|| "—".to_string())}</dd>
                </div>
            </dl>
            {job.failure_reason.clone().map(|reason| view! {
                <p class="rounded-md bg-red-500/10 px-3 py-2 text-sm text-red-400" role="alert">
                    {format!("Motivo da falha: {reason}")}
                </p>
            })}
        </article>
    }
}

#[component]
fn BulkRowErrorsTable(page: BulkRowErrorPage, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = page.page;
    let total_pages = page.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-2">
            <p class="text-sm text-muted-foreground">
                {format!("{} erro(s) — página {} de {}", page.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Linha"</th>
                            <th class="px-3 py-2">"Campo"</th>
                            <th class="px-3 py-2">"Erro"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || page.items.clone()
                            key=|error| (error.row_number, error.field.clone(), error.message.clone())
                            children=move |error| view! {
                                <tr class="border-t border-border">
                                    <td class="px-3 py-2">{error.row_number}</td>
                                    <td class="px-3 py-2">
                                        {error.field.clone().unwrap_or_else(|| "—".to_string())}
                                    </td>
                                    <td class="px-3 py-2">{format_error_row(&error)}</td>
                                </tr>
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
    fn filter_options_include_all_statuses() {
        let options = status_filter_options();
        assert_eq!(options.len(), 6);
        assert_eq!(options[0], (String::new(), "Todos".to_string()));
        assert_eq!(options[1], ("Pending".to_string(), "Pendente".to_string()));
        assert!(options
            .iter()
            .any(|(value, _)| value == "CompletedWithErrors"));
    }

    #[test]
    fn error_row_formatting_and_page_helper() {
        let with_field = BulkRowError {
            row_number: 3,
            field: Some("cliente".into()),
            message: "obrigatório".into(),
        };
        assert_eq!(format_error_row(&with_field), "obrigatório (cliente)");
        let without_field = BulkRowError {
            row_number: 4,
            field: Some("  ".into()),
            message: "pedido inválido".into(),
        };
        assert_eq!(format_error_row(&without_field), "pedido inválido");
        let page = empty_errors_page(2, 10);
        assert_eq!(page.page, 2);
        assert_eq!(page.per_page, 10);
        assert_eq!(page.total, 0);
        assert_eq!(page.total_pages(), 1);
    }

    #[test]
    fn errors_to_messages_preserves_all_messages() {
        let mut errors = DomainErrors::single("primeiro");
        errors.extend(DomainErrors::single("segundo"));
        assert_eq!(errors_to_messages(errors), vec!["primeiro", "segundo"]);
    }
}
