//! Página `/pdf` do web admin (Leptos SSR + hydrate).
//!
//! Protegida por `RequireAuth`: gera/baixa o relatório do portfólio e monta
//! relatórios customizados. Os erros da API são exibidos por completo (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::{
    ErrorList, SelectField, SuccessNotice, TextField,
};
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;
use crate::features::pdf::application::{
    GenerateCustomPdfUseCase, GeneratePortfolioPdfUseCase, IPdfApi,
};
use crate::features::pdf::domain::{CustomReportForm, PortfolioPdfFilter, ReportSectionForm};
use crate::features::pdf::infrastructure::HttpPdfApi;
use crate::features::pdf::presentation::download::trigger_download;

fn api() -> Arc<dyn IPdfApi> {
    Arc::new(HttpPdfApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn status_options() -> Vec<(String, String)> {
    vec![
        (String::new(), "Todos".to_string()),
        ("Planned".to_string(), "Planejado".to_string()),
        ("InProgress".to_string(), "Em andamento".to_string()),
        ("Completed".to_string(), "Concluído".to_string()),
        ("Cancelled".to_string(), "Cancelado".to_string()),
        ("Archived".to_string(), "Arquivado".to_string()),
    ]
}

#[component]
pub fn PdfPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <PdfContent/>
        </RequireAuth>
    }
}

#[component]
fn PdfContent() -> impl IntoView {
    let ctx = expect_session_context();

    let portfolio_status = RwSignal::new(String::new());
    let portfolio_busy = RwSignal::new(false);
    let portfolio_errors = RwSignal::new(Vec::<String>::new());
    let portfolio_notice = RwSignal::new(String::new());

    let title = RwSignal::new(String::new());
    let subtitle = RwSignal::new(String::new());
    let sections = RwSignal::new(vec![ReportSectionForm::default()]);
    let custom_busy = RwSignal::new(false);
    let custom_errors = RwSignal::new(Vec::<String>::new());
    let custom_notice = RwSignal::new(String::new());

    let on_portfolio = move |_| {
        if portfolio_busy.get_untracked() {
            return;
        }
        portfolio_errors.set(Vec::new());
        portfolio_notice.set(String::new());
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            portfolio_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let status = portfolio_status.get_untracked();
        portfolio_busy.set(true);
        leptos::task::spawn_local(async move {
            let result = GeneratePortfolioPdfUseCase::new(api())
                .execute(&token, PortfolioPdfFilter::new(Some(status)))
                .await;
            portfolio_busy.set(false);
            match result {
                Ok(download) => {
                    if trigger_download(&download) {
                        portfolio_notice
                            .set(format!("Download de '{}' iniciado.", download.filename));
                    } else {
                        portfolio_errors.set(vec![
                            "Não foi possível iniciar o download neste ambiente.".to_string(),
                        ]);
                    }
                }
                Err(errors) => portfolio_errors.set(errors_to_messages(errors)),
            }
        });
    };

    let add_section = move |_| {
        sections.update(|list| list.push(ReportSectionForm::default()));
    };

    let section_indices = move || (0..sections.with(|list| list.len())).collect::<Vec<usize>>();

    let on_custom = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if custom_busy.get_untracked() {
            return;
        }
        custom_errors.set(Vec::new());
        custom_notice.set(String::new());
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            custom_errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let form = CustomReportForm {
            title: title.get_untracked(),
            subtitle: Some(subtitle.get_untracked()),
            sections: sections.get_untracked(),
        };
        custom_busy.set(true);
        leptos::task::spawn_local(async move {
            let result = GenerateCustomPdfUseCase::new(api())
                .execute(&token, form)
                .await;
            custom_busy.set(false);
            match result {
                Ok(download) => {
                    if trigger_download(&download) {
                        custom_notice.set(format!("Download de '{}' iniciado.", download.filename));
                    } else {
                        custom_errors.set(vec![
                            "Não foi possível iniciar o download neste ambiente.".to_string(),
                        ]);
                    }
                }
                Err(errors) => custom_errors.set(errors_to_messages(errors)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-5xl space-y-6">
            <header class="space-y-1">
                <h1 class="text-2xl font-bold">"Gerador de PDF"</h1>
                <p class="text-sm text-muted-foreground">
                    "Relatórios gerados em streaming com baixo consumo de memória."
                </p>
            </header>

            <section class="space-y-4 rounded-lg border border-border p-4">
                <h2 class="text-lg font-semibold">"Relatório do portfólio"</h2>
                <ErrorList errors=portfolio_errors/>
                <Show when=move || !portfolio_notice.get().is_empty()>
                    <SuccessNotice message=portfolio_notice.get()/>
                </Show>
                <div class="flex flex-wrap items-end gap-3">
                    <div class="w-64">
                        <SelectField
                            id="pdf-portfolio-status"
                            label="Status dos projetos"
                            value=portfolio_status
                            options=status_options()
                            on_change=Callback::new(move |value| portfolio_status.set(value))
                        />
                    </div>
                    <button
                        type="button"
                        disabled=move || portfolio_busy.get()
                        on:click=on_portfolio
                        class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                    >
                        {move || if portfolio_busy.get() { "Gerando…" } else { "Gerar e baixar PDF" }}
                    </button>
                </div>
            </section>

            <section class="space-y-4 rounded-lg border border-border p-4">
                <h2 class="text-lg font-semibold">"Relatório customizado"</h2>
                <ErrorList errors=custom_errors/>
                <Show when=move || !custom_notice.get().is_empty()>
                    <SuccessNotice message=custom_notice.get()/>
                </Show>
                <form class="space-y-4" on:submit=on_custom>
                    <div class="grid gap-4 md:grid-cols-2">
                        <TextField
                            id="pdf-custom-title"
                            label="Título"
                            value=title
                            on_input=Callback::new(move |value| title.set(value))
                        />
                        <TextField
                            id="pdf-custom-subtitle"
                            label="Subtítulo (opcional)"
                            value=subtitle
                            required=false
                            on_input=Callback::new(move |value| subtitle.set(value))
                        />
                    </div>

                    <div class="space-y-3">
                        <For
                            each=section_indices
                            key=|index| *index
                            children=move |index| view! {
                                <SectionEditor index=index sections=sections/>
                            }
                        />
                        <button
                            type="button"
                            on:click=add_section
                            class="rounded-md border border-border px-3 py-1 text-sm"
                        >
                            "Adicionar seção"
                        </button>
                    </div>

                    <button
                        type="submit"
                        disabled=move || custom_busy.get()
                        class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                    >
                        {move || if custom_busy.get() { "Gerando…" } else { "Gerar e baixar PDF customizado" }}
                    </button>
                </form>
            </section>
        </div>
    }
}

#[component]
fn SectionEditor(index: usize, sections: RwSignal<Vec<ReportSectionForm>>) -> impl IntoView {
    let heading_value = move || {
        sections.with(|list| {
            list.get(index)
                .map(|section| section.heading.clone())
                .unwrap_or_default()
        })
    };
    let paragraphs_value = move || {
        sections.with(|list| {
            list.get(index)
                .map(|section| section.paragraphs_text.clone())
                .unwrap_or_default()
        })
    };
    let table_enabled = move || {
        sections.with(|list| {
            list.get(index)
                .map(|section| section.table_enabled)
                .unwrap_or(false)
        })
    };
    let headers_value = move || {
        sections.with(|list| {
            list.get(index)
                .map(|section| section.headers_text.clone())
                .unwrap_or_default()
        })
    };
    let rows_value = move || {
        sections.with(|list| {
            list.get(index)
                .map(|section| section.rows_text.clone())
                .unwrap_or_default()
        })
    };

    let on_heading = move |ev| {
        let value = event_target_value(&ev);
        sections.update(|list| {
            if let Some(section) = list.get_mut(index) {
                section.heading = value;
            }
        });
    };
    let on_paragraphs = move |ev| {
        let value = event_target_value(&ev);
        sections.update(|list| {
            if let Some(section) = list.get_mut(index) {
                section.paragraphs_text = value;
            }
        });
    };
    let on_table_enabled = move |ev| {
        let value = event_target_checked(&ev);
        sections.update(|list| {
            if let Some(section) = list.get_mut(index) {
                section.table_enabled = value;
            }
        });
    };
    let on_headers = move |ev| {
        let value = event_target_value(&ev);
        sections.update(|list| {
            if let Some(section) = list.get_mut(index) {
                section.headers_text = value;
            }
        });
    };
    let on_rows = move |ev| {
        let value = event_target_value(&ev);
        sections.update(|list| {
            if let Some(section) = list.get_mut(index) {
                section.rows_text = value;
            }
        });
    };
    let on_remove = move |_| {
        sections.update(|list| {
            if list.len() > 1 && index < list.len() {
                list.remove(index);
            }
        });
    };

    let heading_id = format!("pdf-section-heading-{index}");
    let paragraphs_id = format!("pdf-section-paragraphs-{index}");
    let headers_id = format!("pdf-section-headers-{index}");
    let rows_id = format!("pdf-section-rows-{index}");

    view! {
        <div class="space-y-3 rounded-md border border-border p-4">
            <div class="flex items-center justify-between gap-2">
                <h3 class="text-sm font-semibold">{format!("Seção {}", index + 1)}</h3>
                <button
                    type="button"
                    disabled=move || sections.with(|list| list.len() <= 1)
                    on:click=on_remove
                    class="rounded-md border border-red-500/50 px-3 py-1 text-xs text-red-400 disabled:opacity-50"
                >
                    "Remover seção"
                </button>
            </div>

            <div class="space-y-1">
                <label for=heading_id.clone() class="block text-sm font-medium">
                    "Título da seção"
                </label>
                <input
                    id=heading_id
                    type="text"
                    required=true
                    class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                    prop:value=heading_value
                    on:input=on_heading
                />
            </div>

            <div class="space-y-1">
                <label for=paragraphs_id.clone() class="block text-sm font-medium">
                    "Parágrafos (separe parágrafos por uma linha em branco)"
                </label>
                <textarea
                    id=paragraphs_id
                    rows="3"
                    class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                    prop:value=paragraphs_value
                    on:input=on_paragraphs
                ></textarea>
            </div>

            <label class="flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    prop:checked=table_enabled
                    on:change=on_table_enabled
                />
                "Incluir tabela"
            </label>

            <Show when=table_enabled>
                <div class="grid gap-4 md:grid-cols-2">
                    <div class="space-y-1">
                        <label for=headers_id.clone() class="block text-sm font-medium">
                            "Cabeçalhos (separados por |)"
                        </label>
                        <input
                            id=headers_id.clone()
                            type="text"
                            placeholder="Nome | Status"
                            class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                            prop:value=headers_value
                            on:input=on_headers
                        />
                    </div>
                    <div class="space-y-1">
                        <label for=rows_id.clone() class="block text-sm font-medium">
                            "Linhas (uma por linha; células separadas por |)"
                        </label>
                        <textarea
                            id=rows_id.clone()
                            rows="3"
                            placeholder="Alpha | Completed"
                            class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                            prop:value=rows_value
                            on:input=on_rows
                        ></textarea>
                    </div>
                </div>
            </Show>
        </div>
    }
}
