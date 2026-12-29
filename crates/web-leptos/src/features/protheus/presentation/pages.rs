//! Página pública `/protheus` (Leptos SSR + hydrate).
//!
//! Mostra os 4 passos (problema → método → prova) e a prova viva do mock
//! Protheus em uma única tela. Erros da API são exibidos por completo (RN-008);
//! quando a prova está indisponível, os passos continuam visíveis.

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::ErrorItems;
use crate::features::protheus::application::{GetProtheusTrackUseCase, IProtheusTrackApi};
use crate::features::protheus::domain::{ProtheusProof, ProtheusTrack};
use crate::features::protheus::infrastructure::HttpProtheusTrackApi;

fn api() -> Arc<dyn IProtheusTrackApi> {
    Arc::new(HttpProtheusTrackApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn http_status_label(status: u16) -> String {
    format!("HTTP {status}")
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "sim"
    } else {
        "não"
    }
}

#[component]
pub fn ProtheusTrackPage() -> impl IntoView {
    let track = Resource::new(
        || (),
        |_| async move {
            GetProtheusTrackUseCase::new(api())
                .execute()
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-6">
            <header class="space-y-2">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <h1 class="text-2xl font-bold">"Trilha Modernização Protheus"</h1>
                    <div class="flex items-center gap-4 text-sm">
                        <A href="/showcase" attr:class="text-primary underline">"Showcase"</A>
                        <a
                            href="/docs"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-primary underline"
                        >
                            "OpenAPI /docs"
                        </a>
                    </div>
                </div>
                <p class="text-sm text-muted-foreground">
                    "Problema → método (skills Protheus) → prova viva no mock Protheus, em uma única tela."
                </p>
            </header>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match track.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(data)) => view! { <TrackView track=data/> }.into_any(),
                }}
            </Transition>
        </div>
    }
}

#[component]
fn TrackView(track: ProtheusTrack) -> impl IntoView {
    let steps = track.ordered_steps();
    let proof = track.proof.clone();

    view! {
        <div class="space-y-6">
            <section class="space-y-3" aria-label="Prova viva">
                <ProofBlock proof=proof/>
            </section>

            <section class="space-y-4" aria-label="Passos da trilha">
                <h2 class="text-lg font-semibold">"Passos: problema → método → prova"</h2>
                {if steps.is_empty() {
                    view! {
                        <p class="text-sm text-muted-foreground">
                            "Nenhum passo disponível."
                        </p>
                    }.into_any()
                } else {
                    view! {
                        <div class="space-y-4">
                            <For
                                each=move || steps.clone()
                                key=|step| step.idea_number
                                children=move |step| {
                                    let href = step.showcase_link();
                                    let idea_label = step.idea_label();
                                    let method = step.method.clone();
                                    let status = step.showcase_status.clone();
                                    view! {
                                        <article class="space-y-2 rounded-lg border border-border p-4">
                                            <header class="flex flex-wrap items-center justify-between gap-2">
                                                <div class="flex items-center gap-2">
                                                    <span class="text-sm text-muted-foreground">
                                                        {idea_label}
                                                    </span>
                                                    <h3 class="font-semibold">{step.title.clone()}</h3>
                                                </div>
                                                <div class="flex items-center gap-3 text-sm">
                                                    {status.map(|status| view! {
                                                        <span class="text-xs text-muted-foreground">
                                                            {status}
                                                        </span>
                                                    })}
                                                    <a href=href class="text-primary underline">
                                                        "Ver entrada no Showcase"
                                                    </a>
                                                </div>
                                            </header>
                                            <div class="space-y-1">
                                                <h4 class="text-xs font-semibold uppercase text-muted-foreground">
                                                    "Problema"
                                                </h4>
                                                <p class="text-sm">{step.problem.clone()}</p>
                                            </div>
                                            <div class="space-y-1">
                                                <h4 class="text-xs font-semibold uppercase text-muted-foreground">
                                                    "Método"
                                                </h4>
                                                <div class="flex flex-wrap gap-2">
                                                    <For
                                                        each=move || method.clone()
                                                        key=|skill| skill.clone()
                                                        children=move |skill| view! {
                                                            <span class="rounded-full border border-border bg-muted/20 px-2 py-0.5 text-xs">
                                                                {skill}
                                                            </span>
                                                        }
                                                    />
                                                </div>
                                            </div>
                                            <div class="space-y-1">
                                                <h4 class="text-xs font-semibold uppercase text-muted-foreground">
                                                    "Prova"
                                                </h4>
                                                <p class="text-sm">{step.proof.clone()}</p>
                                            </div>
                                        </article>
                                    }
                                }
                            />
                        </div>
                    }.into_any()
                }}
            </section>
        </div>
    }
}

#[component]
fn ProofBlock(proof: ProtheusProof) -> impl IntoView {
    let status_label = proof.status_label();
    let note = proof.availability_note();
    let errors = proof.errors.clone();
    let show_errors = proof.is_unavailable() || !errors.is_empty();
    let available = proof.is_available();

    let contract_lines = proof.contract.as_ref().map(|contract| {
        vec![
            format!(
                "Pedidos: {} ({})",
                contract.orders_count,
                http_status_label(contract.orders_status)
            ),
            format!(
                "Clientes: {} ({})",
                contract.customers_count,
                http_status_label(contract.customers_status)
            ),
            format!("Amostra: {}", contract.sample_order),
        ]
    });
    let idempotency_lines = proof.idempotency.as_ref().map(|idempotency| {
        vec![
            format!(
                "Primeira criação: {}",
                http_status_label(idempotency.first_status)
            ),
            format!("Replay: {}", http_status_label(idempotency.replay_status)),
            format!("Mesmo recurso: {}", yes_no(idempotency.same_resource)),
        ]
    });
    let fiscal_lines = proof.fiscal_error.as_ref().map(|fiscal| {
        let mut lines = vec![format!("Rejeição: {}", http_status_label(fiscal.status))];
        lines.extend(fiscal.errors.iter().cloned());
        lines
    });

    view! {
        <div class="space-y-3 rounded-lg border border-border p-4">
            <div class="space-y-1">
                <h2 class="text-lg font-semibold">{status_label}</h2>
                <p class="text-sm text-muted-foreground">{note}</p>
            </div>

            {show_errors.then(move || view! {
                <ul class="list-disc space-y-1 pl-5 text-sm text-destructive">
                    <For
                        each=move || errors.clone()
                        key=|error| error.clone()
                        children=move |error| view! { <li>{error}</li> }
                    />
                </ul>
            })}

            {available.then(move || view! {
                <div class="grid gap-4 md:grid-cols-3">
                    <ProofCard title="Contrato" lines=contract_lines/>
                    <ProofCard title="Idempotência" lines=idempotency_lines/>
                    <ProofCard title="Erro fiscal simulado" lines=fiscal_lines/>
                </div>
            })}
        </div>
    }
}

#[component]
fn ProofCard(title: &'static str, lines: Option<Vec<String>>) -> impl IntoView {
    view! {
        <section class="space-y-1 rounded-md border border-border p-3">
            <h3 class="text-sm font-semibold">{title}</h3>
            {match lines {
                Some(lines) => view! {
                    <ul class="space-y-1 text-sm">
                        <For
                            each=move || lines.clone()
                            key=|line| line.clone()
                            children=move |line| view! { <li>{line}</li> }
                        />
                    </ul>
                }.into_any(),
                None => view! {
                    <p class="text-sm text-muted-foreground">"Não retornado pela prova."</p>
                }.into_any(),
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_format_status_and_booleans() {
        assert_eq!(http_status_label(422), "HTTP 422");
        assert_eq!(yes_no(true), "sim");
        assert_eq!(yes_no(false), "não");
    }

    #[test]
    fn converts_full_error_list() {
        let errors = DomainErrors::from(vec![
            shared_kernel::DomainError::external("erro 1"),
            shared_kernel::DomainError::external("erro 2"),
        ]);
        assert_eq!(errors_to_messages(errors), vec!["erro 1", "erro 2"]);
    }
}
