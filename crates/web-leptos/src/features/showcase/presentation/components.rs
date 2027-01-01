//! Componentes da experiência imersiva do Showcase (Leptos SSR/hydrate).

use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::showcase::domain::{
    CarouselState, HoverEvent, HoverPreviewState, HoverTransition, MediaAsset, MediaEditorState,
    MediaKind, ShowcaseCard, ShowcaseDetail, MEDIA_MAX_ITEMS,
};

#[cfg(target_arch = "wasm32")]
fn pointer_x(event: &ev::PointerEvent) -> Option<f64> {
    Some(event.client_x() as f64)
}

#[cfg(not(target_arch = "wasm32"))]
fn pointer_x(_event: &ev::PointerEvent) -> Option<f64> {
    None
}

fn apply_tilt(event: &ev::PointerEvent, reset: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;

        let Some(target) = event.current_target() else {
            return;
        };
        let Ok(element) = target.dyn_into::<web_sys::HtmlElement>() else {
            return;
        };
        if reset {
            let _ = element.remove_attribute("style");
            return;
        }
        let width = element.client_width().max(1) as f64;
        let height = element.client_height().max(1) as f64;
        let x = event.offset_x() as f64;
        let y = event.offset_y() as f64;
        let px = ((x / width) - 0.5) * 2.0;
        let py = ((y / height) - 0.5) * 2.0;
        let style = format!(
            "--tilt-x:{:.2}deg;--tilt-y:{:.2}deg;--spot-x:{:.1}%;--spot-y:{:.1}%;",
            -py * 6.0,
            px * 6.0,
            x / width * 100.0,
            y / height * 100.0
        );
        let _ = element.set_attribute("style", &style);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (event, reset);
    }
}

/// Popover de pré-visualização do link de demo/repositório.
#[component]
pub fn LinkPreviewPopover(
    #[prop(into)] title: String,
    #[prop(into)] summary: String,
    #[prop(into)] details_md: String,
    demo_link: Option<String>,
    demo_link_label: Option<String>,
    repo_link: Option<String>,
    cover_url: Option<String>,
) -> impl IntoView {
    let state = RwSignal::new(HoverPreviewState::default());
    let timer_generation = RwSignal::new(0u32);

    let dispatch = Callback::new(move |event: HoverEvent| {
        let mut transition = HoverTransition::None;
        state.update(|current| {
            transition = current.reduce(event);
        });
        match transition {
            HoverTransition::ScheduleOpen(delay_ms) => {
                timer_generation.update(|current| *current = current.wrapping_add(1));
                let generation = timer_generation.get_untracked();
                set_timeout(
                    move || {
                        if timer_generation.get_untracked() == generation {
                            state.update(|current| {
                                let _ = current.reduce(HoverEvent::OpenTimeout);
                            });
                        }
                    },
                    Duration::from_millis(delay_ms),
                );
            }
            HoverTransition::ScheduleClose(delay_ms) => {
                timer_generation.update(|current| *current = current.wrapping_add(1));
                let generation = timer_generation.get_untracked();
                set_timeout(
                    move || {
                        if timer_generation.get_untracked() == generation {
                            state.update(|current| {
                                let _ = current.reduce(HoverEvent::CloseTimeout);
                            });
                        }
                    },
                    Duration::from_millis(delay_ms),
                );
            }
            HoverTransition::CancelOpen
            | HoverTransition::CancelClose
            | HoverTransition::Open
            | HoverTransition::Close => {
                timer_generation.update(|current| *current = current.wrapping_add(1));
            }
            HoverTransition::None => {}
        }
    });

    let key_listener = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            dispatch.run(HoverEvent::Escape);
        }
    });
    on_cleanup(move || key_listener.remove());

    let label = demo_link_label
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Abrir demonstração")
        .to_string();
    let has_demo = demo_link.is_some();
    let trigger_href = demo_link.clone().unwrap_or_default();
    let preview_title = title.clone();
    let preview_summary = summary.clone();
    let preview_repo = repo_link.clone();
    let preview_cover = cover_url.clone();
    let preview_demo = demo_link.clone();

    let handle_enter = Callback::new(move |_: ()| dispatch.run(HoverEvent::PointerEnterLink));
    let handle_leave = Callback::new(move |_: ()| dispatch.run(HoverEvent::PointerLeaveLink));
    let handle_focus = Callback::new(move |_: ()| dispatch.run(HoverEvent::Focus));
    let handle_blur = Callback::new(move |_: ()| dispatch.run(HoverEvent::Blur));
    let handle_preview_enter =
        Callback::new(move |_: ()| dispatch.run(HoverEvent::PointerEnterPreview));
    let handle_preview_leave =
        Callback::new(move |_: ()| dispatch.run(HoverEvent::PointerLeavePreview));
    let handle_touch = Callback::new(move |_: ()| dispatch.run(HoverEvent::TouchTap));
    let handle_escape = Callback::new(move |_: ()| dispatch.run(HoverEvent::Escape));

    let details_trimmed = details_md.trim().to_string();

    view! {
        <div
            class="showcase-link-preview relative inline-flex items-center gap-1"
            on:keydown=move |event| {
                if event.key() == "Escape" {
                    handle_escape.run(());
                }
            }
        >
            <Show
                when=move || has_demo
                fallback=move || view! {
                    <span class="showcase-demo-soon">"Demo em breve"</span>
                }
            >
                <a
                    href=trigger_href.clone()
                    target="_blank"
                    rel="noopener noreferrer"
                    class="showcase-demo-link"
                    on:pointerenter=move |_| handle_enter.run(())
                    on:pointerleave=move |_| handle_leave.run(())
                    on:focus=move |_| handle_focus.run(())
                    on:blur=move |_| handle_blur.run(())
                >
                    {label.clone()}
                </a>
                <button
                    type="button"
                    class="showcase-preview-toggle"
                    aria-label="Pré-visualizar link de demonstração"
                    title="Pré-visualizar"
                    on:click=move |_| handle_touch.run(())
                >
                    "Prévia"
                </button>
            </Show>

            <Show when=move || state.get().is_open()>
                <div
                    class="showcase-popover"
                    role="dialog"
                    aria-label="Pré-visualização do link"
                    on:pointerenter=move |_| handle_preview_enter.run(())
                    on:pointerleave=move |_| handle_preview_leave.run(())
                >
                    <div class="showcase-popover-bridge" aria-hidden="true"></div>
                    {preview_cover
                        .clone()
                        .map(|url| {
                            view! {
                                <img
                                    src=url
                                    alt=preview_title.clone()
                                    loading="lazy"
                                    decoding="async"
                                    class="showcase-popover-image"
                                />
                            }
                            .into_any()
                        })
                        .unwrap_or_else(|| {
                            view! {
                                <div class="showcase-popover-fallback" aria-hidden="true">
                                    <span>"Portfolio Hub"</span>
                                </div>
                            }
                            .into_any()
                        })}
                    <div class="space-y-2 p-3">
                        <p class="font-semibold text-foreground">{preview_title.clone()}</p>
                        <p class="text-xs text-muted-foreground">{preview_summary.clone()}</p>
                        {(!details_trimmed.is_empty()).then(|| {
                            view! {
                                <p class="line-clamp-3 text-xs text-foreground/80">
                                    {details_trimmed.clone()}
                                </p>
                            }
                        })}
                        <div class="flex flex-wrap gap-2 pt-1">
                            {preview_demo.clone().map(|link| {
                                view! {
                                    <a
                                        href=link
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="showcase-popover-action"
                                    >
                                        "Abrir site"
                                    </a>
                                }
                            })}
                            {preview_repo.clone().map(|link| {
                                view! {
                                    <a
                                        href=link
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="showcase-popover-action"
                                    >
                                        "GitHub"
                                    </a>
                                }
                            })}
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}

/// Card imersivo da galeria pública.
#[component]
pub fn ShowcaseCardView(card: ShowcaseCard) -> impl IntoView {
    let idea = card.idea_number;
    let modal_href = format!("/showcase?quadro={idea}");
    let detail_href = format!("/showcase/{idea}");
    let title = card.title.clone();
    let summary = card.summary.clone();
    let cover = card.cover_media_url.clone();
    let cover_alt = format!("Capa de {title}");
    let media_count = card.media_count;
    let release = card.release_enum().label();
    let status = card.status_enum().label();
    let track = card.track_enum().label();
    let status_class = match card.status_enum() {
        crate::features::showcase::domain::ShowcaseStatus::Done => "showcase-status-done",
        crate::features::showcase::domain::ShowcaseStatus::InProgress => "showcase-status-progress",
        crate::features::showcase::domain::ShowcaseStatus::Planned => "showcase-status-planned",
    };
    let preview_card = card;

    view! {
        <article
            class="showcase-card group relative flex h-full flex-col"
            on:pointermove=move |event| apply_tilt(&event, false)
            on:pointerleave=move |event| apply_tilt(&event, true)
        >
            <A href=modal_href attr:class="block">
                <div class="showcase-card-media relative aspect-video overflow-hidden">
                    {cover
                        .map(|url| {
                            view! {
                                <img
                                    src=url
                                    alt=cover_alt.clone()
                                    loading="lazy"
                                    decoding="async"
                                    class="showcase-card-cover"
                                />
                            }
                            .into_any()
                        })
                        .unwrap_or_else(|| {
                            view! {
                                <div class="showcase-card-fallback">
                                    <span>"Portfolio Hub"</span>
                                    <small>"Sem mídia cadastrada"</small>
                                </div>
                            }
                            .into_any()
                        })}
                    <div class="showcase-spotlight" aria-hidden="true"></div>
                    <div class="absolute inset-x-0 top-0 flex items-start justify-between gap-2 p-3">
                        <div class="flex flex-wrap gap-1">
                            <span class="showcase-badge">{release}</span>
                            <span class=format!("showcase-badge {status_class}")>{status}</span>
                            <span class="showcase-badge showcase-badge-track">{track}</span>
                        </div>
                        {(media_count > 1).then(|| {
                            view! {
                                <span class="showcase-badge showcase-badge-count">
                                    {format!("{media_count} mídias")}
                                </span>
                            }
                        })}
                    </div>
                    <span class="sr-only">{format!("Abrir galeria de {title}")}</span>
                </div>
                <div class="space-y-2 p-5 pb-3">
                    <p class="text-xs font-medium uppercase tracking-wide text-primary">
                        {format!("#{idea:02}")}
                    </p>
                    <h2 class="showcase-card-title">{title.clone()}</h2>
                    <p class="showcase-card-summary">{summary}</p>
                </div>
            </A>
            <div class="mt-auto flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-5 py-4">
                <LinkPreviewPopover
                    title=preview_card.title.clone()
                    summary=preview_card.summary.clone()
                    details_md=preview_card.details_md.clone()
                    demo_link=preview_card.demo_link.clone()
                    demo_link_label=preview_card.demo_link_label.clone()
                    repo_link=preview_card.repo_link.clone()
                    cover_url=preview_card.cover_media_url.clone()
                />
                <A href=detail_href attr:class="showcase-detail-link">
                    "Ver detalhes"
                </A>
            </div>
        </article>
    }
}

/// Grade estática de mídias usada no detalhe.
#[component]
pub fn MediaGrid(media: Vec<MediaAsset>) -> impl IntoView {
    view! {
        <div class="showcase-media-grid">
            <For
                each=move || media.clone()
                key=|asset| format!("{}:{}", asset.id, asset.position)
                children=move |asset| {
                    let alt = asset.alt_text.clone();
                    let caption = asset.caption.clone();
                    view! {
                        <figure class="showcase-media-item">
                            {if asset.is_video() {
                                let poster = asset.thumbnail_url.clone().unwrap_or_default();
                                view! {
                                    <video
                                        src=asset.url.clone()
                                        poster=poster
                                        controls=true
                                        muted=true
                                        loop=true
                                        playsinline=true
                                        preload="metadata"
                                        class="showcase-media-element"
                                        aria-label=alt.clone()
                                    ></video>
                                }
                                .into_any()
                            } else {
                                view! {
                                    <img
                                        src=asset.url.clone()
                                        alt=alt.clone()
                                        loading="lazy"
                                        decoding="async"
                                        class="showcase-media-element"
                                    />
                                }
                                .into_any()
                            }}
                            {caption.map(|caption| {
                                view! { <figcaption class="p-2 text-xs text-muted-foreground">{caption}</figcaption> }
                            })}
                        </figure>
                    }
                }
            />
        </div>
    }
}

fn active_media_view(asset: MediaAsset) -> AnyView {
    let alt = asset.alt_text.clone();
    if asset.is_video() {
        let poster = asset.thumbnail_url.clone().unwrap_or_default();
        view! {
            <video
                src=asset.url.clone()
                poster=poster
                autoplay=true
                muted=true
                loop=true
                controls=true
                playsinline=true
                preload="metadata"
                class="showcase-carousel-asset"
                aria-label=alt
            ></video>
        }
        .into_any()
    } else {
        view! {
            <img
                src=asset.url.clone()
                alt=alt
                decoding="async"
                class="showcase-carousel-asset"
            />
        }
        .into_any()
    }
}

/// Carrossel acessível de fotos e vídeos do modal.
#[component]
pub fn MediaCarousel(media: Vec<MediaAsset>) -> impl IntoView {
    let total = media.len();
    let carousel = RwSignal::new(CarouselState::new(total));
    let drag_start = RwSignal::new(None::<f64>);

    let key_listener =
        window_event_listener(ev::keydown, move |event| match event.key().as_str() {
            "ArrowRight" => {
                carousel.update(|state| {
                    let _ = state.advance();
                });
            }
            "ArrowLeft" => {
                carousel.update(|state| {
                    let _ = state.previous();
                });
            }
            _ => {}
        });
    on_cleanup(move || key_listener.remove());

    let media_for_view = media.clone();
    let thumb_items = StoredValue::new(
        media
            .iter()
            .cloned()
            .enumerate()
            .collect::<Vec<(usize, MediaAsset)>>(),
    );
    let dot_indices = StoredValue::new((0..total).collect::<Vec<usize>>());

    view! {
        <div
            class="showcase-carousel"
            role="region"
            aria-roledescription="carrossel"
            aria-label="Mídias da entrada"
            tabindex="0"
        >
            <div
                class="showcase-carousel-stage"
                on:pointerdown=move |event| drag_start.set(pointer_x(&event))
                on:pointerup=move |event| {
                    if let (Some(start), Some(end)) = (drag_start.get_untracked(), pointer_x(&event)) {
                        carousel.update(|state| {
                            let _ = state.handle_drag(end - start);
                        });
                    }
                    drag_start.set(None);
                }
                on:pointercancel=move |_| drag_start.set(None)
            >
                {move || {
                    let index = carousel.get().active().min(media_for_view.len().saturating_sub(1));
                    media_for_view
                        .get(index)
                        .cloned()
                        .map(active_media_view)
                        .unwrap_or_else(|| {
                            view! {
                                <div class="showcase-carousel-fallback">
                                    <span>"Sem mídias cadastradas"</span>
                                </div>
                            }
                            .into_any()
                        })
                }}
                <Show when=move || carousel.get().has_multiple()>
                    <button
                        type="button"
                        class="showcase-carousel-nav showcase-carousel-prev"
                        aria-label="Mídia anterior"
                        on:click=move |_| {
                            carousel.update(|state| {
                let _ = state.previous();
            });
                        }
                    >
                        "‹"
                    </button>
                    <button
                        type="button"
                        class="showcase-carousel-nav showcase-carousel-next"
                        aria-label="Próxima mídia"
                        on:click=move |_| {
                            carousel.update(|state| {
                let _ = state.advance();
            });
                        }
                    >
                        "›"
                    </button>
                </Show>
            </div>
            <Show when=move || carousel.get().has_multiple()>
                <div class="showcase-carousel-dots" role="tablist" aria-label="Selecionar mídia">
                    <For
                        each=move || dot_indices.get_value()
                        key=|index| *index
                        children=move |index| {
                            let active = move || carousel.get().active() == index;
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    class=move || {
                                        if active() {
                                            "showcase-dot showcase-dot-active"
                                        } else {
                                            "showcase-dot"
                                        }
                                    }
                                    aria-selected=move || active().to_string()
                                    aria-label=format!("Mídia {}", index + 1)
                                    on:click=move |_| {
                                        carousel.update(|state| {
                                            let _ = state.go_to(index);
                                        });
                                    }
                                ></button>
                            }
                        }
                    />
                </div>
                <div class="showcase-thumbnails" aria-label="Miniaturas">
                    <For
                        each=move || thumb_items.get_value()
                        key=|(index, asset)| format!("{index}:{}", asset.id)
                        children=move |(index, asset)| {
                            let active = move || carousel.get().active() == index;
                            let thumb = asset
                                .thumbnail_url
                                .clone()
                                .filter(|value| !value.is_empty())
                                .unwrap_or_else(|| asset.url.clone());
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if active() {
                                            "showcase-thumb showcase-thumb-active"
                                        } else {
                                            "showcase-thumb"
                                        }
                                    }
                                    aria-label=format!("Selecionar mídia {}", index + 1)
                                    on:click=move |_| {
                                        carousel.update(|state| {
                                            let _ = state.go_to(index);
                                        });
                                    }
                                >
                                    <img src=thumb alt=asset.alt_text.clone() loading="lazy" />
                                </button>
                            }
                        }
                    />
                </div>
            </Show>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
fn pause_videos(container: &web_sys::HtmlElement) {
    use wasm_bindgen::JsCast;

    if let Ok(videos) = container.query_selector_all("video") {
        for index in 0..videos.length() {
            if let Some(node) = videos.item(index) {
                if let Ok(video) = node.dyn_into::<web_sys::HtmlVideoElement>() {
                    let _ = video.pause();
                }
            }
        }
    }
}

/// Modal imersivo da galeria sincronizado com `?quadro={idea}`.
#[component]
pub fn ShowcaseMediaModal(detail: ShowcaseDetail, on_close: Callback<()>) -> impl IntoView {
    let modal_ref = NodeRef::<leptos::html::Section>::new();
    let title_id = format!("showcase-modal-title-{}", detail.idea_number);
    let idea = detail.idea_number;
    let full_page_href = format!("/showcase/{idea}");
    let edit_href = format!("/showcase/{idea}/edit");
    let title = detail.title.clone();
    let summary = detail.summary.clone();
    let details_md = detail.details_md.clone();
    let readme_md = detail.readme_md.clone();
    let demo_link = detail.demo_link.clone();
    let repo_link = detail.repo_link.clone();
    let repo_link_view = repo_link.clone();
    let demo_label = detail.demo_label();
    let demo_link_for_preview = demo_link.clone();
    let repo_link_for_preview = repo_link.clone();
    let media = detail.media.clone();
    let description = (!details_md.trim().is_empty()).then(|| details_md.clone());
    let readme = (!readme_md.trim().is_empty()).then(|| readme_md.clone());

    #[cfg(target_arch = "wasm32")]
    let previous_focus = {
        use wasm_bindgen::JsCast;

        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element())
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _previous_focus = ();

    Effect::new(move |_| {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(element) = modal_ref.get() {
                let _ = element.focus();
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    let key_listener = window_event_listener(ev::keydown, move |event| {
        use wasm_bindgen::JsCast;

        let key = event.key();
        if key == "Escape" {
            on_close.run(());
            event.prevent_default();
            return;
        }
        if key == "Tab" {
            let Some(container) = modal_ref.get() else {
                return;
            };
            let Ok(nodes) = container.query_selector_all(
                "a[href], button:not([disabled]), video[controls], [tabindex]:not([tabindex='-1'])",
            ) else {
                return;
            };
            let mut focusable = Vec::new();
            for index in 0..nodes.length() {
                if let Some(node) = nodes.item(index) {
                    focusable.push(node);
                }
            }
            if focusable.is_empty() {
                event.prevent_default();
                return;
            }
            let first = focusable.first().cloned();
            let last = focusable.last().cloned();
            let active = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.active_element());
            if event.shift_key() {
                if active.as_ref().map(|node| node.is_same_node(last.as_ref())) == Some(true)
                    || active.is_none()
                {
                    if let Some(first) = first {
                        if let Ok(element) = first.dyn_into::<web_sys::HtmlElement>() {
                            let _ = element.focus();
                        }
                    }
                    event.prevent_default();
                }
            } else if active
                .as_ref()
                .map(|node| node.is_same_node(first.as_ref()))
                == Some(true)
            {
                if let Some(last) = last {
                    if let Ok(element) = last.dyn_into::<web_sys::HtmlElement>() {
                        let _ = element.focus();
                    }
                }
                event.prevent_default();
            }
        }
    });
    on_cleanup(move || {
        #[cfg(target_arch = "wasm32")]
        {
            key_listener.remove();
            if let Some(element) = modal_ref.get() {
                pause_videos(&element);
            }
            if let Some(previous) = previous_focus.clone() {
                let _ = previous.focus();
            }
        }
    });

    view! {
        <div class="showcase-modal-root">
            <button
                type="button"
                class="showcase-modal-backdrop"
                aria-label="Fechar galeria"
                on:click=move |_| on_close.run(())
            ></button>
            <section
                node_ref=modal_ref
                tabindex="-1"
                role="dialog"
                aria-modal="true"
                aria-labelledby=title_id.clone()
                class="showcase-modal-panel"
            >
                <header class="flex items-start justify-between gap-4 border-b border-white/10 p-5">
                    <div class="space-y-1">
                        <p class="text-xs font-medium uppercase tracking-wide text-primary">
                            {format!("#{idea:02}")}
                        </p>
                        <h2 id=title_id.clone() class="text-xl font-bold">{title.clone()}</h2>
                        <p class="text-sm text-muted-foreground">{summary.clone()}</p>
                    </div>
                    <div class="flex items-center gap-2">
                        <A href=edit_href attr:class="showcase-modal-edit">"Editar"</A>
                        <button
                            type="button"
                            class="showcase-modal-close"
                            aria-label="Fechar galeria"
                            on:click=move |_| on_close.run(())
                        >
                            "×"
                        </button>
                    </div>
                </header>
                <div class="showcase-modal-body">
                    <div class="space-y-4">
                        <MediaCarousel media=media.clone() />
                        {description.map(|description| {
                            view! {
                                <section class="space-y-2">
                                    <h3 class="font-semibold">"Sobre este projeto"</h3>
                                    <p class="whitespace-pre-wrap text-sm text-foreground/85">
                                        {description}
                                    </p>
                                </section>
                            }
                        })}
                        {readme.map(|readme| {
                            view! {
                                <section class="space-y-2">
                                    <h3 class="font-semibold">"Por que esta arquitetura?"</h3>
                                    <pre class="showcase-readme">{readme}</pre>
                                </section>
                            }
                        })}
                    </div>
                    <aside class="space-y-4">
                        <div class="space-y-2">
                            <h3 class="text-sm font-semibold uppercase tracking-wide text-muted-foreground">
                                "Links"
                            </h3>
                            <LinkPreviewPopover
                                title=title.clone()
                                summary=summary.clone()
                                details_md=details_md.clone()
                                demo_link=demo_link_for_preview
                                demo_link_label=Some(demo_label.clone())
                                repo_link=repo_link_for_preview
                                cover_url=detail.cover_url()
                            />
                            {repo_link_view.map(|link| {
                                view! {
                                    <a
                                        href=link
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="showcase-side-link"
                                    >
                                        "Repositório (GitHub)"
                                    </a>
                                }
                            })}
                            {demo_link.map(|link| {
                                view! {
                                    <a
                                        href=link
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="showcase-side-link"
                                    >
                                        {demo_label.clone()}
                                    </a>
                                }
                            })}
                        </div>
                        <A href=full_page_href attr:class="showcase-side-link">
                            "Ver página completa"
                        </A>
                    </aside>
                </div>
            </section>
        </div>
    }
}

/// Editor de mídias com adicionar/remover/reordenar e pré-visualização.
#[component]
pub fn MediaEditor(state: RwSignal<MediaEditorState>) -> impl IntoView {
    let add = move |kind: MediaKind| {
        let asset = match kind {
            MediaKind::Photo => MediaAsset {
                kind: MediaKind::Photo,
                ..MediaAsset::default()
            },
            MediaKind::Video => MediaAsset {
                kind: MediaKind::Video,
                ..MediaAsset::default()
            },
        };
        state.update(|editor| {
            let _ = editor.add(asset, MEDIA_MAX_ITEMS);
        });
    };

    view! {
        <div class="space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h2 class="font-semibold">"Mídias da galeria"</h2>
                    <p class="text-xs text-muted-foreground">
                        "Até 8 itens. Vídeos exigem pôster (thumbnail)."
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button
                        type="button"
                        class="showcase-editor-add"
                        disabled=move || !state.get().can_add(MEDIA_MAX_ITEMS)
                        on:click=move |_| add(MediaKind::Photo)
                    >
                        "Adicionar foto"
                    </button>
                    <button
                        type="button"
                        class="showcase-editor-add"
                        disabled=move || !state.get().can_add(MEDIA_MAX_ITEMS)
                        on:click=move |_| add(MediaKind::Video)
                    >
                        "Adicionar vídeo"
                    </button>
                </div>
            </div>
            <p class="text-xs text-muted-foreground">
                {move || format!("{} de {} mídias", state.get().len(), MEDIA_MAX_ITEMS)}
            </p>
            <For
                each=move || {
                    state
                        .get()
                        .items()
                        .iter()
                        .cloned()
                        .enumerate()
                        .collect::<Vec<_>>()
                }
                key=|(index, asset)| (*index, asset.id.clone())
                children=move |(index, _asset)| {
                    let kind_now = move || {
                        state
                            .get()
                            .items()
                            .get(index)
                            .map(|item| item.kind)
                            .unwrap_or(MediaKind::Photo)
                    };
                    let url_preview = move || {
                        state
                            .get()
                            .items()
                            .get(index)
                            .map(|item| item.url.clone())
                            .unwrap_or_default()
                    };
                    let thumbnail_preview = move || {
                        state
                            .get()
                            .items()
                            .get(index)
                            .and_then(|item| item.thumbnail_url.clone())
                            .unwrap_or_default()
                    };
                    view! {
                        <div class="showcase-editor-row">
                            <div class="grid gap-3 md:grid-cols-2">
                                <label class="space-y-1 text-sm">
                                    <span class="block font-medium">"Tipo"</span>
                                    <select
                                        class="showcase-input"
                                        prop:value=move || kind_now().as_str().to_string()
                                        on:change=move |event| {
                                            let value = event_target_value(&event);
                                            let next_kind = MediaKind::parse(&value);
                                            state.update(|editor| {
                                                if let Some(mut item) = editor.items().get(index).cloned() {
                                                    item.kind = next_kind;
                                                    if next_kind == MediaKind::Photo {
                                                        item.thumbnail_url = None;
                                                    }
                                                    let _ = editor.update(index, item);
                                                }
                                            });
                                        }
                                    >
                                        {MediaKind::all().into_iter().map(|option| {
                                            view! {
                                                <option value=option.as_str()>{option.label()}</option>
                                            }
                                        }).collect_view()}
                                    </select>
                                </label>
                                <label class="space-y-1 text-sm">
                                    <span class="block font-medium">"URL (https ou /caminho)"</span>
                                    <input
                                        type="text"
                                        class="showcase-input"
                                        prop:value=move || state.get().items().get(index).map(|item| item.url.clone()).unwrap_or_default()
                                        on:input=move |event| {
                                            let value = event_target_value(&event);
                                            state.update(|editor| {
                                                if let Some(mut item) = editor.items().get(index).cloned() {
                                                    item.url = value;
                                                    let _ = editor.update(index, item);
                                                }
                                            });
                                        }
                                    />
                                </label>
                                <label class="space-y-1 text-sm">
                                    <span class="block font-medium">"Texto alternativo (alt)"</span>
                                    <input
                                        type="text"
                                        class="showcase-input"
                                        prop:value=move || state.get().items().get(index).map(|item| item.alt_text.clone()).unwrap_or_default()
                                        on:input=move |event| {
                                            let value = event_target_value(&event);
                                            state.update(|editor| {
                                                if let Some(mut item) = editor.items().get(index).cloned() {
                                                    item.alt_text = value;
                                                    let _ = editor.update(index, item);
                                                }
                                            });
                                        }
                                    />
                                </label>
                                <label class="space-y-1 text-sm">
                                    <span class="block font-medium">"Legenda (opcional)"</span>
                                    <input
                                        type="text"
                                        class="showcase-input"
                                        prop:value=move || state.get().items().get(index).and_then(|item| item.caption.clone()).unwrap_or_default()
                                        on:input=move |event| {
                                            let value = event_target_value(&event);
                                            state.update(|editor| {
                                                if let Some(mut item) = editor.items().get(index).cloned() {
                                                    item.caption = (!value.trim().is_empty()).then_some(value);
                                                    let _ = editor.update(index, item);
                                                }
                                            });
                                        }
                                    />
                                </label>
                                <Show when=move || kind_now() == MediaKind::Video>
                                    <label class="space-y-1 text-sm md:col-span-2">
                                        <span class="block font-medium">"URL do pôster (obrigatória para vídeo)"</span>
                                        <input
                                            type="text"
                                            class="showcase-input"
                                            prop:value=move || state.get().items().get(index).and_then(|item| item.thumbnail_url.clone()).unwrap_or_default()
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                state.update(|editor| {
                                                    if let Some(mut item) = editor.items().get(index).cloned() {
                                                        item.thumbnail_url = (!value.trim().is_empty()).then_some(value);
                                                        let _ = editor.update(index, item);
                                                    }
                                                });
                                            }
                                        />
                                    </label>
                                </Show>
                            </div>
                            <div class="flex flex-wrap items-center justify-between gap-3">
                                <div class="showcase-editor-preview">
                                    {move || {
                                        let is_video = kind_now() == MediaKind::Video;
                                        let preview = if is_video {
                                            thumbnail_preview()
                                        } else {
                                            url_preview()
                                        };
                                        if preview.is_empty() {
                                            view! {
                                                <span class="text-xs text-muted-foreground">
                                                    "Sem pré-visualização"
                                                </span>
                                            }
                                            .into_any()
                                        } else {
                                            view! {
                                                <img
                                                    src=preview
                                                    alt="Pré-visualização"
                                                    class="h-14 w-24 rounded object-cover"
                                                />
                                            }
                                            .into_any()
                                        }
                                    }}
                                </div>
                                <div class="flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        class="showcase-editor-button"
                                        disabled=index == 0
                                        on:click=move |_| {
                                            state.update(|editor| {
                                                let _ = editor.move_up(index);
                                            });
                                        }
                                    >
                                        "Subir"
                                    </button>
                                    <button
                                        type="button"
                                        class="showcase-editor-button"
                                        on:click=move |_| {
                                            state.update(|editor| {
                                                let _ = editor.move_down(index);
                                            });
                                        }
                                    >
                                        "Descer"
                                    </button>
                                    <button
                                        type="button"
                                        class="showcase-editor-button showcase-editor-remove"
                                        on:click=move |_| {
                                            state.update(|editor| {
                                                let _ = editor.remove(index);
                                            });
                                        }
                                    >
                                        "Remover"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                }
            />
        </div>
    }
}
