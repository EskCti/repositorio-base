//! Páginas do Showcase no web admin (Leptos SSR).
//!
//! `/showcase` e `/showcase/{idea}` são públicas; `/showcase/{idea}/edit`
//! exige sessão (`RequireAuth`). Erros são exibidos por completo (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::{
    ErrorItems, ErrorList, SelectField, TextArea, TextField,
};
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;
use crate::features::showcase::application::{
    GetShowcaseEntryUseCase, IShowcaseApi, ListShowcaseUseCase, UpdateShowcaseEntryUseCase,
};
use crate::features::showcase::domain::{
    ReleaseTag, ShowcaseFilter, ShowcaseForm, ShowcaseStatus, ShowcaseTrack,
};
use crate::features::showcase::infrastructure::HttpShowcaseApi;

fn api() -> Arc<dyn IShowcaseApi> {
    Arc::new(HttpShowcaseApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn release_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todas".to_string())];
    for release in ReleaseTag::all() {
        options.push((release.as_str().to_string(), release.label().to_string()));
    }
    options
}

fn status_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for status in ShowcaseStatus::all() {
        options.push((status.as_str().to_string(), status.label().to_string()));
    }
    options
}

fn track_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todas".to_string())];
    for track in ShowcaseTrack::all() {
        options.push((track.as_str().to_string(), track.label().to_string()));
    }
    options
}

fn status_edit_options() -> Vec<(String, String)> {
    ShowcaseStatus::all()
        .into_iter()
        .map(|status| (status.as_str().to_string(), status.label().to_string()))
        .collect()
}

// ---------------------------------------------------------------------------
// /showcase (galeria pública)
// ---------------------------------------------------------------------------

#[component]
pub fn ShowcaseGalleryPage() -> impl IntoView {
    let release = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());
    let track = RwSignal::new(String::new());

    let page = Resource::new(
        move || (release.get(), status.get(), track.get()),
        move |(release, status, track)| async move {
            let filter = ShowcaseFilter {
                release: if release.trim().is_empty() {
                    None
                } else {
                    Some(release)
                },
                status: if status.trim().is_empty() {
                    None
                } else {
                    Some(status)
                },
                track: if track.trim().is_empty() {
                    None
                } else {
                    Some(track)
                },
                page: 1,
                per_page: 24,
            };
            ListShowcaseUseCase::new(api())
                .execute(filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <h1 class="text-2xl font-bold">"Showcase"</h1>
                    <p class="text-sm text-muted-foreground">
                        "Vitrine pública das 24 ideias do portfólio (20 ideias + trilha Modernização Protheus)."
                    </p>
                </div>
                <A href="/protheus" attr:class="text-sm text-primary underline">
                    "Ver trilha Modernização Protheus"
                </A>
            </div>

            <div class="grid gap-4 md:grid-cols-3">
                <SelectField
                    id="showcase-filter-release"
                    label="Release"
                    value=release
                    options=release_filter_options()
                    on_change=Callback::new(move |value| release.set(value))
                />
                <SelectField
                    id="showcase-filter-status"
                    label="Status"
                    value=status
                    options=status_filter_options()
                    on_change=Callback::new(move |value| status.set(value))
                />
                <SelectField
                    id="showcase-filter-track"
                    label="Trilha"
                    value=track
                    options=track_filter_options()
                    on_change=Callback::new(move |value| track.set(value))
                />
            </div>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match page.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(page)) => view! {
                        <div class="space-y-4">
                            <p class="text-sm text-muted-foreground">
                                {format!("{} ideia(s)", page.total)}
                            </p>
                            <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
                                <For
                                    each=move || page.items.clone()
                                    key=|card| card.id.clone()
                                    children=move |card| {
                                        let href = format!("/showcase/{}", card.idea_number);
                                        view! {
                                            <article class="space-y-2 rounded-lg border border-border p-4">
                                                <div class="flex items-center justify-between text-xs text-muted-foreground">
                                                    <span>{format!("#{:02}", card.idea_number)}</span>
                                                    <span>
                                                        {format!(
                                                            "{} · {} · {}",
                                                            card.release_enum().label(),
                                                            card.status_enum().label(),
                                                            card.track_enum().label()
                                                        )}
                                                    </span>
                                                </div>
                                                <h2 class="font-semibold">
                                                    <A href=href>{card.title.clone()}</A>
                                                </h2>
                                                <p class="text-sm text-muted-foreground">
                                                    {card.summary.clone()}
                                                </p>
                                            </article>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    }.into_any(),
                }}
            </Transition>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /showcase/:idea (detalhe público)
// ---------------------------------------------------------------------------

#[component]
pub fn ShowcaseDetailPage() -> impl IntoView {
    let params = use_params_map();
    let entry = Resource::new(
        move || params.read().get("idea").unwrap_or_default(),
        move |raw| async move {
            let idea = raw
                .trim()
                .parse::<u32>()
                .map_err(|_| vec!["ideia inválida".to_string()])?;
            GetShowcaseEntryUseCase::new(api())
                .execute(idea)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="mx-auto max-w-3xl space-y-4">
            <A href="/showcase" attr:class="text-sm text-primary underline">"Voltar ao showcase"</A>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match entry.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(detail)) => {
                        let edit_href = format!("/showcase/{}/edit", detail.idea_number);
                        view! {
                            <article class="space-y-4">
                                <header class="space-y-2">
                                    <div class="flex items-center justify-between gap-4">
                                        <span class="text-sm text-muted-foreground">
                                            {format!("#{:02}", detail.idea_number)}
                                        </span>
                                        <A href=edit_href attr:class="text-sm text-primary underline">
                                            "Editar"
                                        </A>
                                    </div>
                                    <h1 class="text-2xl font-bold">{detail.title.clone()}</h1>
                                    <p class="text-sm text-muted-foreground">
                                        {format!(
                                            "{} · {} · {}",
                                            detail.release_enum().label(),
                                            detail.status_enum().label(),
                                            detail.track_enum().label()
                                        )}
                                    </p>
                                    <p>{detail.summary.clone()}</p>
                                    {detail.demo_link.clone().map(|link| view! {
                                        <p>
                                            <a
                                                href=link.clone()
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="text-sm text-primary underline"
                                            >
                                                {format!("Abrir demo: {link}")}
                                            </a>
                                        </p>
                                    })}
                                </header>
                                <section class="space-y-2">
                                    <h2 class="font-semibold">"Por que esta arquitetura?"</h2>
                                    {if detail.readme_md.trim().is_empty() {
                                        view! {
                                            <p class="text-sm text-muted-foreground">
                                                "README ainda não publicado."
                                            </p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <pre class="whitespace-pre-wrap rounded-md border border-border bg-muted/20 p-4 text-sm">
                                                {detail.readme_md.clone()}
                                            </pre>
                                        }.into_any()
                                    }}
                                </section>
                            </article>
                        }.into_any()
                    }
                }}
            </Transition>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /showcase/:idea/edit (edição protegida)
// ---------------------------------------------------------------------------

#[component]
pub fn ShowcaseEditPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ShowcaseEditContent/>
        </RequireAuth>
    }
}

#[component]
fn ShowcaseEditContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let entry = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("idea").unwrap_or_default(),
            )
        },
        move |(token, raw)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            let idea = raw
                .trim()
                .parse::<u32>()
                .map_err(|_| vec!["ideia inválida".to_string()])?;
            GetShowcaseEntryUseCase::new(api())
                .execute(idea)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
            {move || match entry.get() {
                None => view! { <p>"Carregando…"</p> }.into_any(),
                Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                Some(Ok(detail)) => view! { <ShowcaseEditForm detail=detail/> }.into_any(),
            }}
        </Transition>
    }
}

#[component]
fn ShowcaseEditForm(detail: crate::features::showcase::domain::ShowcaseDetail) -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let idea_number = detail.idea_number;
    let initial = ShowcaseForm::from_detail(&detail);

    let status = RwSignal::new(initial.status);
    let demo_link = RwSignal::new(initial.demo_link);
    let readme_md = RwSignal::new(initial.readme_md);
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let form = ShowcaseForm {
            status: status.get_untracked(),
            demo_link: demo_link.get_untracked(),
            readme_md: readme_md.get_untracked(),
        };
        let token = ctx.token().unwrap_or_default();
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = UpdateShowcaseEntryUseCase::new(api())
                .execute(&token, idea_number, form)
                .await;
            submitting.set(false);
            match result {
                Ok(_) => navigate(
                    &format!("/showcase/{idea_number}"),
                    NavigateOptions::default(),
                ),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    let back_href = format!("/showcase/{idea_number}");

    view! {
        <div class="mx-auto max-w-2xl space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Editar entrada do Showcase"</h1>
                <A href=back_href attr:class="text-sm text-primary underline">"Voltar"</A>
            </div>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <SelectField
                    id="showcase-edit-status"
                    label="Status"
                    value=status
                    options=status_edit_options()
                    on_change=Callback::new(move |value| status.set(value))
                />
                <TextField
                    id="showcase-edit-demo-link"
                    label="Demo link (http/https)"
                    value=demo_link
                    on_input=Callback::new(move |value| demo_link.set(value))
                    required=false
                />
                <TextArea
                    id="showcase-edit-readme"
                    label="README (Markdown)"
                    value=readme_md
                    on_input=Callback::new(move |value| readme_md.set(value))
                />
                <p class="text-xs text-muted-foreground">
                    "Publicar (status Concluído) exige README não vazio e demo link válido."
                </p>
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Salvando…" } else { "Salvar" }}
                </button>
            </form>
        </div>
    }
}
