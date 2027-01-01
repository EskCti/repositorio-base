//! Páginas do Showcase no web admin (Leptos SSR).
//!
//! `/showcase` e `/showcase/{idea}` são públicas; `/showcase/{idea}/edit`
//! exige sessão (`RequireAuth`). Erros são exibidos por completo (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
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
    MediaEditorState, ReleaseTag, ShowcaseFilter, ShowcaseForm, ShowcaseStatus, ShowcaseTrack,
};
use crate::features::showcase::infrastructure::HttpShowcaseApi;
use crate::features::showcase::presentation::components::{
    LinkPreviewPopover, MediaEditor, MediaGrid, ShowcaseCardView, ShowcaseMediaModal,
};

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

#[component]
fn FilterPills(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    options: Vec<(String, String)>,
) -> impl IntoView {
    view! {
        <fieldset class="min-w-0 space-y-2">
            <legend class="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
                {label}
            </legend>
            <div class="flex flex-wrap gap-2">
                {options
                    .into_iter()
                    .map(|(option_value, option_label)| {
                        let value_class = value;
                        let value_aria = value;
                        let selected = option_value.clone();
                        let clicked = option_value.clone();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if value_class.get() == selected {
                                        "showcase-filter-pill showcase-filter-pill-active"
                                    } else {
                                        "showcase-filter-pill"
                                    }
                                }
                                aria-pressed=move || {
                                    (value_aria.get() == option_value).to_string()
                                }
                                on:click=move |_| value.set(clicked.clone())
                            >
                                {option_label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </fieldset>
    }
}

// ---------------------------------------------------------------------------
// /showcase (galeria pública)
// ---------------------------------------------------------------------------

#[component]
pub fn ShowcaseGalleryPage() -> impl IntoView {
    let release = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());
    let track = RwSignal::new(String::new());
    let navigate = use_navigate();
    let query_map = use_query_map();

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

    let modal_entry = Resource::new(
        move || {
            query_map
                .read()
                .get("quadro")
                .and_then(|raw| raw.trim().parse::<u32>().ok())
        },
        move |idea| async move {
            let idea = idea?;
            Some(
                GetShowcaseEntryUseCase::new(api())
                    .execute(idea)
                    .await
                    .map_err(errors_to_messages),
            )
        },
    );

    let navigate_close = navigate.clone();
    let close_modal = Callback::new(move |_: ()| {
        navigate_close("/showcase", NavigateOptions::default());
    });

    view! {
        <div class="showcase-page space-y-8">
            <header class="showcase-hero space-y-3">
                <div class="flex flex-wrap items-start justify-between gap-4">
                    <div class="max-w-2xl space-y-2">
                        <p class="text-xs font-semibold uppercase tracking-[0.25em] text-primary">
                            "Portfolio Hub"
                        </p>
                        <h1 class="text-3xl font-black tracking-tight md:text-4xl">"Showcase"</h1>
                        <p class="text-sm text-muted-foreground md:text-base">
                            "Vitrine imersiva das 24 ideias do portfólio (20 ideias + trilha Modernização Protheus)."
                        </p>
                    </div>
                    <A href="/protheus" attr:class="text-sm text-primary underline">
                        "Ver trilha Modernização Protheus"
                    </A>
                </div>
            </header>

            <div class="showcase-filters grid gap-5 rounded-2xl border border-white/10 bg-white/[0.03] p-5 md:grid-cols-3">
                <FilterPills
                    label="Release"
                    value=release
                    options=release_filter_options()
                />
                <FilterPills
                    label="Status"
                    value=status
                    options=status_filter_options()
                />
                <FilterPills
                    label="Trilha"
                    value=track
                    options=track_filter_options()
                />
            </div>

            <Transition fallback=|| view! {
                <div class="showcase-grid">
                    {(0..6).map(|_| view! { <div class="showcase-skeleton"></div> }).collect_view()}
                </div>
            }>
                {move || match page.get() {
                    None => view! {
                        <div class="showcase-grid">
                            {(0..6).map(|_| view! { <div class="showcase-skeleton"></div> }).collect_view()}
                        </div>
                    }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(page)) => view! {
                        <div class="space-y-4">
                            <p class="text-sm text-muted-foreground">
                                {format!("{} ideia(s)", page.total)}
                            </p>
                            <div class="showcase-grid">
                                <For
                                    each=move || page.items.clone()
                                    key=|card| card.id.clone()
                                    children=move |card| view! { <ShowcaseCardView card=card/> }
                                />
                            </div>
                        </div>
                    }.into_any(),
                }}
            </Transition>

            {move || {
                if query_map.read().get("quadro").is_none() {
                    return view! { <span class="hidden"></span> }.into_any();
                }
                match modal_entry.get() {
                    None => view! {
                        <div class="showcase-modal-root">
                            <div class="showcase-modal-backdrop"></div>
                            <div class="showcase-modal-loading">"Carregando galeria…"</div>
                        </div>
                    }.into_any(),
                    Some(Some(Ok(detail))) => view! {
                        <ShowcaseMediaModal detail=detail on_close=close_modal/>
                    }.into_any(),
                    Some(Some(Err(errors))) => view! {
                        <div class="showcase-modal-root">
                            <button
                                type="button"
                                class="showcase-modal-backdrop"
                                aria-label="Fechar galeria"
                                on:click=move |_| close_modal.run(())
                            ></button>
                            <div class="showcase-modal-panel space-y-4 p-6">
                                <ErrorItems errors=errors/>
                                <button
                                    type="button"
                                    class="showcase-editor-button"
                                    on:click=move |_| close_modal.run(())
                                >
                                    "Fechar"
                                </button>
                            </div>
                        </div>
                    }.into_any(),
                    Some(None) => view! { <span class="hidden"></span> }.into_any(),
                }
            }}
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
        <div class="showcase-page mx-auto max-w-4xl space-y-5">
            <A href="/showcase" attr:class="text-sm text-primary underline">"Voltar ao showcase"</A>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match entry.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(detail)) => {
                        let edit_href = format!("/showcase/{}/edit", detail.idea_number);
                        let labels = format!(
                            "{} · {} · {}",
                            detail.release_enum().label(),
                            detail.status_enum().label(),
                            detail.track_enum().label()
                        );
                        let details_md = detail.details_md.clone();
                        let has_details = !details_md.trim().is_empty();
                        let has_media = !detail.media.is_empty();
                        view! {
                            <article class="space-y-6">
                                <header class="space-y-3">
                                    <div class="flex items-center justify-between gap-4">
                                        <span class="text-sm text-muted-foreground">
                                            {format!("#{:02}", detail.idea_number)}
                                        </span>
                                        <A href=edit_href attr:class="text-sm text-primary underline">
                                            "Editar"
                                        </A>
                                    </div>
                                    <h1 class="text-3xl font-bold">{detail.title.clone()}</h1>
                                    <p class="text-sm text-muted-foreground">{labels}</p>
                                    <p>{detail.summary.clone()}</p>
                                    <div class="flex flex-wrap items-center gap-3">
                                        <LinkPreviewPopover
                                            title=detail.title.clone()
                                            summary=detail.summary.clone()
                                            details_md=detail.details_md.clone()
                                            demo_link=detail.demo_link.clone()
                                            demo_link_label=detail.demo_link_label.clone()
                                            repo_link=detail.repo_link.clone()
                                            cover_url=detail.cover_url()
                                        />
                                        {detail.repo_link.clone().map(|link| {
                                            view! {
                                                <a
                                                    href=link
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    class="text-sm text-primary underline"
                                                >
                                                    "Repositório (GitHub)"
                                                </a>
                                            }
                                        })}
                                    </div>
                                </header>

                                {has_media.then(|| {
                                    view! {
                                        <section class="space-y-2">
                                            <h2 class="font-semibold">"Galeria"</h2>
                                            <MediaGrid media=detail.media.clone()/>
                                        </section>
                                    }
                                })}

                                {has_details.then(|| {
                                    view! {
                                        <section class="space-y-2">
                                            <h2 class="font-semibold">"Sobre este projeto"</h2>
                                            <p class="whitespace-pre-wrap rounded-2xl border border-white/10 bg-white/[0.03] p-4 text-sm text-foreground/85">
                                                {details_md.clone()}
                                            </p>
                                        </section>
                                    }
                                })}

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
                                            <pre class="showcase-readme">{detail.readme_md.clone()}</pre>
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
    let demo_link_label = RwSignal::new(initial.demo_link_label);
    let repo_link = RwSignal::new(initial.repo_link);
    let details_md = RwSignal::new(initial.details_md);
    let readme_md = RwSignal::new(initial.readme_md);
    let media_state = RwSignal::new(MediaEditorState::new(initial.media));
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
            details_md: details_md.get_untracked(),
            repo_link: repo_link.get_untracked(),
            demo_link_label: demo_link_label.get_untracked(),
            media: media_state.get_untracked().into_items(),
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
        <div class="showcase-page mx-auto max-w-3xl space-y-5">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Editar entrada do Showcase"</h1>
                <A href=back_href attr:class="text-sm text-primary underline">"Voltar"</A>
            </div>
            <ErrorList errors=errors/>
            <form class="space-y-5" on:submit=on_submit>
                <div class="showcase-form-card grid gap-4 md:grid-cols-2">
                    <SelectField
                        id="showcase-edit-status"
                        label="Status"
                        value=status
                        options=status_edit_options()
                        on_change=Callback::new(move |value| status.set(value))
                    />
                    <TextField
                        id="showcase-edit-demo-label"
                        label="Rótulo do link de demo"
                        value=demo_link_label
                        on_input=Callback::new(move |value| demo_link_label.set(value))
                        required=false
                    />
                    <TextField
                        id="showcase-edit-demo-link"
                        label="Demo link (http/https)"
                        value=demo_link
                        on_input=Callback::new(move |value| demo_link.set(value))
                        required=false
                    />
                    <TextField
                        id="showcase-edit-repo-link"
                        label="Repositório (https://github.com/...)"
                        value=repo_link
                        on_input=Callback::new(move |value| repo_link.set(value))
                        required=false
                    />
                    <div class="md:col-span-2">
                        <TextArea
                            id="showcase-edit-details"
                            label="Descrição detalhada"
                            value=details_md
                            on_input=Callback::new(move |value| details_md.set(value))
                        />
                    </div>
                    <div class="md:col-span-2">
                        <TextArea
                            id="showcase-edit-readme"
                            label="README (Markdown)"
                            value=readme_md
                            on_input=Callback::new(move |value| readme_md.set(value))
                        />
                    </div>
                </div>

                <div class="showcase-form-card">
                    <MediaEditor state=media_state/>
                </div>

                <p class="text-xs text-muted-foreground">
                    "Publicar (status Concluído) exige README não vazio e demo link válido. Campos vazios limpam links, rótulos e galeria."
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
