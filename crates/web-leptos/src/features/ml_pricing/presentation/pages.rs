//! Páginas do precificador no web admin (Leptos SSR + hydrate).
//!
//! Todas as rotas exigem sessão (`RequireAuth`), consomem a API via server fns
//! (DEC-015) e exibem a lista completa de erros `{ "errors": [...] }` (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::{
    ErrorItems, ErrorList, SelectField, SuccessNotice, TextArea, TextField,
};
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;
use crate::features::ml_pricing::application::{
    DeleteOfferUseCase, GetOfferUseCase, IPricingApi, ImportOffersUseCase, ListDivergencesUseCase,
    ListOffersUseCase, SaveOfferUseCase, SimulatePricingUseCase,
};
use crate::features::ml_pricing::domain::{
    format_bps, format_cents, optional_filter, DivergenceFilter, DivergenceKind, DivergenceReport,
    DivergenceSeverity, ImportForm, ImportReport, OfferDetail, OfferFilter, OfferForm, OfferPage,
    OfferStatus, OfferSummary, PricingSimulationOut,
};
use crate::features::ml_pricing::infrastructure::HttpPricingApi;

fn api() -> Arc<dyn IPricingApi> {
    Arc::new(HttpPricingApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn status_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for status in OfferStatus::all() {
        options.push((status.as_str().to_string(), status.label().to_string()));
    }
    options
}

fn status_form_options() -> Vec<(String, String)> {
    OfferStatus::all()
        .into_iter()
        .map(|status| (status.as_str().to_string(), status.label().to_string()))
        .collect()
}

fn severity_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todas".to_string())];
    for severity in DivergenceSeverity::all() {
        options.push((severity.as_str().to_string(), severity.label().to_string()));
    }
    options
}

fn kind_filter_options() -> Vec<(String, String)> {
    let mut options = vec![(String::new(), "Todos".to_string())];
    for kind in DivergenceKind::all() {
        options.push((kind.as_str().to_string(), kind.label().to_string()));
    }
    options
}

#[derive(Clone, Copy)]
struct OfferFormSignals {
    code: RwSignal<String>,
    title: RwSignal<String>,
    supplier_cost: RwSignal<String>,
    fee_percent: RwSignal<String>,
    fee_fixed: RwSignal<String>,
    shipping_cost: RwSignal<String>,
    current_price: RwSignal<String>,
    target_margin: RwSignal<String>,
    ncm: RwSignal<String>,
    ean: RwSignal<String>,
    csosn: RwSignal<String>,
    status: RwSignal<String>,
}

impl OfferFormSignals {
    fn new() -> Self {
        Self {
            code: RwSignal::new(String::new()),
            title: RwSignal::new(String::new()),
            supplier_cost: RwSignal::new(String::new()),
            fee_percent: RwSignal::new(String::new()),
            fee_fixed: RwSignal::new(String::new()),
            shipping_cost: RwSignal::new(String::new()),
            current_price: RwSignal::new(String::new()),
            target_margin: RwSignal::new(String::new()),
            ncm: RwSignal::new(String::new()),
            ean: RwSignal::new(String::new()),
            csosn: RwSignal::new(String::new()),
            status: RwSignal::new("Active".to_string()),
        }
    }

    fn set_from_detail(self, detail: &OfferDetail) {
        let form = OfferForm::from_detail(detail);
        self.code.set(form.code);
        self.title.set(form.title);
        self.supplier_cost.set(form.supplier_cost);
        self.fee_percent.set(form.fee_percent);
        self.fee_fixed.set(form.fee_fixed);
        self.shipping_cost.set(form.shipping_cost);
        self.current_price.set(form.current_price);
        self.target_margin.set(form.target_margin);
        self.ncm.set(form.ncm);
        self.ean.set(form.ean);
        self.csosn.set(form.csosn);
        self.status.set(form.status);
    }

    fn to_form(self) -> OfferForm {
        OfferForm {
            code: self.code.get_untracked(),
            title: self.title.get_untracked(),
            supplier_cost: self.supplier_cost.get_untracked(),
            fee_percent: self.fee_percent.get_untracked(),
            fee_fixed: self.fee_fixed.get_untracked(),
            shipping_cost: self.shipping_cost.get_untracked(),
            current_price: self.current_price.get_untracked(),
            target_margin: self.target_margin.get_untracked(),
            ncm: self.ncm.get_untracked(),
            ean: self.ean.get_untracked(),
            csosn: self.csosn.get_untracked(),
            status: self.status.get_untracked(),
        }
    }
}

#[component]
fn OfferFormFields(form: OfferFormSignals) -> impl IntoView {
    let status = form.status;
    let options = status_form_options();
    view! {
        <div class="grid gap-4 md:grid-cols-2">
            <TextField
                id="offer-code"
                label="Código/SKU"
                value=form.code
                on_input=Callback::new(move |value| form.code.set(value))
            />
            <TextField
                id="offer-title"
                label="Título"
                value=form.title
                on_input=Callback::new(move |value| form.title.set(value))
            />
            <TextField
                id="offer-supplier-cost"
                label="Custo do fornecedor (R$)"
                value=form.supplier_cost
                on_input=Callback::new(move |value| form.supplier_cost.set(value))
            />
            <TextField
                id="offer-fee-percent"
                label="Tarifa do marketplace (%)"
                value=form.fee_percent
                on_input=Callback::new(move |value| form.fee_percent.set(value))
            />
            <TextField
                id="offer-fee-fixed"
                label="Tarifa fixa (R$)"
                value=form.fee_fixed
                on_input=Callback::new(move |value| form.fee_fixed.set(value))
            />
            <TextField
                id="offer-shipping-cost"
                label="Frete (R$)"
                value=form.shipping_cost
                on_input=Callback::new(move |value| form.shipping_cost.set(value))
            />
            <TextField
                id="offer-current-price"
                label="Preço atual (R$)"
                value=form.current_price
                on_input=Callback::new(move |value| form.current_price.set(value))
            />
            <TextField
                id="offer-target-margin"
                label="Margem alvo (%)"
                value=form.target_margin
                on_input=Callback::new(move |value| form.target_margin.set(value))
            />
            <TextField
                id="offer-ncm"
                label="NCM (opcional, 8 dígitos)"
                value=form.ncm
                required=false
                on_input=Callback::new(move |value| form.ncm.set(value))
            />
            <TextField
                id="offer-ean"
                label="EAN (opcional)"
                value=form.ean
                required=false
                on_input=Callback::new(move |value| form.ean.set(value))
            />
            <TextField
                id="offer-csosn"
                label="CSOSN (opcional, 3 dígitos)"
                value=form.csosn
                required=false
                on_input=Callback::new(move |value| form.csosn.set(value))
            />
            <SelectField
                id="offer-status"
                label="Status"
                value=form.status
                options=options
                on_change=Callback::new(move |value| status.set(value))
            />
        </div>
    }
}

// ---------------------------------------------------------------------------
// /pricing — painel de margens
// ---------------------------------------------------------------------------

#[component]
pub fn PricingPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <PricingContent/>
        </RequireAuth>
    }
}

#[component]
fn PricingContent() -> impl IntoView {
    let ctx = expect_session_context();
    let code_filter = RwSignal::new(String::new());
    let title_filter = RwSignal::new(String::new());
    let status_filter = RwSignal::new(String::new());
    let severity_filter = RwSignal::new(String::new());
    let page = RwSignal::new(1_u32);

    let offers = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                code_filter.get(),
                title_filter.get(),
                status_filter.get(),
                severity_filter.get(),
                page.get(),
            )
        },
        move |(token, code, title, status, severity, page_number)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            let filter = OfferFilter::new(
                optional_filter(&code),
                optional_filter(&title),
                optional_filter(&status),
                optional_filter(&severity),
                page_number,
                20,
            );
            ListOffersUseCase::new(api())
                .execute(&token, filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <h1 class="text-2xl font-bold">"Precificador"</h1>
                    <p class="text-sm text-muted-foreground">
                        "Painel de margens, preço sugerido e divergências dos anúncios."
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <A href="/pricing/offers/new" attr:class="rounded-md bg-primary px-3 py-2 text-sm text-white">
                        "Nova oferta"
                    </A>
                    <A href="/pricing/import" attr:class="rounded-md border border-border px-3 py-2 text-sm">
                        "Importar"
                    </A>
                    <A href="/pricing/divergences" attr:class="rounded-md border border-border px-3 py-2 text-sm">
                        "Divergências"
                    </A>
                </div>
            </div>

            <section class="space-y-3">
                <div class="flex flex-wrap items-end gap-4">
                    <div class="w-48">
                        <TextField
                            id="pricing-filter-code"
                            label="Código/SKU"
                            value=code_filter
                            required=false
                            on_input=Callback::new(move |value| {
                                code_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-56">
                        <TextField
                            id="pricing-filter-title"
                            label="Título"
                            value=title_filter
                            required=false
                            on_input=Callback::new(move |value| {
                                title_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-44">
                        <SelectField
                            id="pricing-filter-status"
                            label="Status"
                            value=status_filter
                            options=status_filter_options()
                            on_change=Callback::new(move |value| {
                                status_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-44">
                        <SelectField
                            id="pricing-filter-severity"
                            label="Severidade"
                            value=severity_filter
                            options=severity_filter_options()
                            on_change=Callback::new(move |value| {
                                severity_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                </div>

                <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                    {move || match offers.get() {
                        None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                        Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                        Some(Ok(page_data)) if page_data.items.is_empty() => view! {
                            <div class="space-y-2 rounded-lg border border-border p-6">
                                <p class="text-muted-foreground">
                                    "Nenhuma oferta cadastrada. Importe uma planilha CSV ou crie a primeira oferta."
                                </p>
                                <div class="flex gap-2">
                                    <A href="/pricing/import" attr:class="rounded-md border border-border px-3 py-1 text-sm">
                                        "Importar CSV"
                                    </A>
                                    <A href="/pricing/offers/new" attr:class="rounded-md bg-primary px-3 py-1 text-sm text-white">
                                        "Criar oferta"
                                    </A>
                                </div>
                            </div>
                        }.into_any(),
                        Some(Ok(page_data)) => view! {
                            <OffersTable page=page_data page_signal=page/>
                        }.into_any(),
                    }}
                </Transition>
            </section>
        </div>
    }
}

#[component]
fn OffersTable(page: OfferPage, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = page.page;
    let total_pages = page.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-3">
            <p class="text-sm text-muted-foreground">
                {format!("{} oferta(s) — página {} de {}", page.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Código"</th>
                            <th class="px-3 py-2">"Título"</th>
                            <th class="px-3 py-2">"Preço atual"</th>
                            <th class="px-3 py-2">"Margem atual"</th>
                            <th class="px-3 py-2">"Margem alvo"</th>
                            <th class="px-3 py-2">"Preço sugerido"</th>
                            <th class="px-3 py-2">"Divergências"</th>
                            <th class="px-3 py-2">"Status"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || page.items.clone()
                            key=|offer| offer.id.clone()
                            children=move |offer: OfferSummary| {
                                let href = format!("/pricing/offers/{}", offer.id);
                                let current_price = format_cents(offer.current_price_cents);
                                let margin = format_bps(offer.margin_bps);
                                let target = format_bps(offer.target_margin_bps);
                                let suggested = format_cents(offer.suggested_price_cents);
                                let divergences = format!(
                                    "{} ({})",
                                    offer.divergence_count,
                                    offer.max_severity_label()
                                );
                                let status = offer.status_label();
                                view! {
                                    <tr class="border-t border-border">
                                        <td class="px-3 py-2 font-mono text-xs">
                                            <A href=href>{offer.code.clone()}</A>
                                        </td>
                                        <td class="px-3 py-2">{offer.title.clone()}</td>
                                        <td class="px-3 py-2">{current_price}</td>
                                        <td class="px-3 py-2">{margin}</td>
                                        <td class="px-3 py-2">{target}</td>
                                        <td class="px-3 py-2">{suggested}</td>
                                        <td class="px-3 py-2">{divergences}</td>
                                        <td class="px-3 py-2">{status}</td>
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
// /pricing/offers/new — nova oferta
// ---------------------------------------------------------------------------

#[component]
pub fn OfferNewPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <OfferNewContent/>
        </RequireAuth>
    }
}

#[component]
fn OfferNewContent() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let form = OfferFormSignals::new();
    let errors = RwSignal::new(Vec::<String>::new());
    let saving = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if saving.get_untracked() {
            return;
        }
        errors.set(Vec::new());
        let payload = match form.to_form().to_payload() {
            Ok(payload) => payload,
            Err(messages) => {
                errors.set(messages);
                return;
            }
        };
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        saving.set(true);
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = SaveOfferUseCase::new(api())
                .execute(&token, None, payload)
                .await;
            saving.set(false);
            match result {
                Ok(detail) => navigate(
                    &format!("/pricing/offers/{}", detail.id),
                    NavigateOptions::default(),
                ),
                Err(found) => errors.set(errors_to_messages(found)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-3xl space-y-4">
            <div class="flex items-center justify-between gap-4">
                <h1 class="text-2xl font-bold">"Nova oferta"</h1>
                <A href="/pricing" attr:class="text-sm text-primary underline">
                    "Voltar ao painel"
                </A>
            </div>
            <p class="text-sm text-muted-foreground">
                "Informe custo, tarifa, frete, preço e margem alvo. Valores em R$ e percentual; dados fiscais são opcionais."
            </p>
            <ErrorList errors=errors/>
            <form class="space-y-4 rounded-lg border border-border p-4" on:submit=on_submit>
                <OfferFormFields form=form/>
                <button
                    type="submit"
                    disabled=move || saving.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                >
                    {move || if saving.get() { "Salvando…" } else { "Salvar oferta" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /pricing/offers/:id — detalhe/edição, cálculo, simulação e divergências
// ---------------------------------------------------------------------------

#[component]
pub fn OfferDetailPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <OfferDetailContent/>
        </RequireAuth>
    }
}

#[component]
fn OfferDetailContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let navigate = use_navigate();
    let form = OfferFormSignals::new();
    let reload = RwSignal::new(0_u32);
    let errors = RwSignal::new(Vec::<String>::new());
    let notice = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let simulation = RwSignal::new(Option::<PricingSimulationOut>::None);

    let offer = Resource::new(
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
                return Err(vec!["oferta inválida".to_string()]);
            }
            GetOfferUseCase::new(api())
                .execute(&token, &id)
                .await
                .map_err(errors_to_messages)
        },
    );

    Effect::new(move |_| {
        if let Some(Ok(detail)) = offer.get() {
            form.set_from_detail(&detail);
        }
    });

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        errors.set(Vec::new());
        notice.set(String::new());
        let id = params.read().get("id").unwrap_or_default();
        let payload = match form.to_form().to_payload() {
            Ok(payload) => payload,
            Err(messages) => {
                errors.set(messages);
                return;
            }
        };
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = SaveOfferUseCase::new(api())
                .execute(&token, Some(&id), payload)
                .await;
            busy.set(false);
            match result {
                Ok(updated) => {
                    notice.set(format!("Oferta '{}' atualizada.", updated.code));
                    reload.update(|value| *value += 1);
                }
                Err(found) => errors.set(errors_to_messages(found)),
            }
        });
    };

    let on_simulate = move |_| {
        if busy.get_untracked() {
            return;
        }
        errors.set(Vec::new());
        notice.set(String::new());
        simulation.set(None);
        let payload = match form.to_form().to_simulation_payload() {
            Ok(payload) => payload,
            Err(messages) => {
                errors.set(messages);
                return;
            }
        };
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = SimulatePricingUseCase::new(api())
                .execute(&token, payload)
                .await;
            busy.set(false);
            match result {
                Ok(output) => simulation.set(Some(output)),
                Err(found) => errors.set(errors_to_messages(found)),
            }
        });
    };

    let on_delete = move |_| {
        if busy.get_untracked() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let proceed = web_sys::window()
                .and_then(|window| window.confirm_with_message("Excluir esta oferta?").ok())
                .unwrap_or(false);
            if !proceed {
                return;
            }
        }
        errors.set(Vec::new());
        notice.set(String::new());
        let id = params.read().get("id").unwrap_or_default();
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        busy.set(true);
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = DeleteOfferUseCase::new(api()).execute(&token, &id).await;
            busy.set(false);
            match result {
                Ok(()) => navigate("/pricing", NavigateOptions::default()),
                Err(found) => errors.set(errors_to_messages(found)),
            }
        });
    };

    view! {
        <div class="space-y-6">
            <div class="flex items-center justify-between gap-4">
                <div>
                    <h1 class="text-2xl font-bold">"Detalhe da oferta"</h1>
                    <p class="text-sm text-muted-foreground">
                        "Edite os dados, simule o preço e acompanhe as divergências."
                    </p>
                </div>
                <A href="/pricing" attr:class="text-sm text-primary underline">
                    "Voltar ao painel"
                </A>
            </div>

            <ErrorList errors=errors/>
            <Show when=move || !notice.get().is_empty()>
                <SuccessNotice message=notice.get()/>
            </Show>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match offer.get() {
                    None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                    Some(Err(found)) => view! { <ErrorItems errors=found/> }.into_any(),
                    Some(Ok(detail)) => {
                        let divergences = detail.divergences.clone();
                        view! {
                            <div class="space-y-6">
                                <section class="grid gap-4 rounded-lg border border-border p-4 md:grid-cols-3">
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Você recebe"</p>
                                        <p class="text-lg font-semibold">
                                            {format_cents(detail.pricing.you_receive_cents)}
                                        </p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Lucro"</p>
                                        <p class="text-lg font-semibold">
                                            {format_cents(detail.pricing.profit_cents)}
                                        </p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Margem atual"</p>
                                        <p class="text-lg font-semibold">
                                            {format_bps(detail.pricing.margin_bps)}
                                        </p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Margem alvo"</p>
                                        <p class="text-lg font-semibold">
                                            {format_bps(detail.target_margin_bps)}
                                        </p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Preço sugerido"</p>
                                        <p class="text-lg font-semibold">
                                            {format_cents(detail.pricing.suggested_price_cents)}
                                        </p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Status"</p>
                                        <p class="text-lg font-semibold">{detail.status_label()}</p>
                                    </div>
                                </section>

                                <section class="space-y-2 rounded-lg border border-border p-4">
                                    <h2 class="font-semibold">"Divergências"</h2>
                                    {if divergences.is_empty() {
                                        view! { <p class="text-sm text-muted-foreground">"Sem divergências."</p> }.into_any()
                                    } else {
                                        view! {
                                            <ul class="space-y-2">
                                                <For
                                                    each=move || divergences.clone()
                                                    key=|item| format!("{}-{}", item.kind, item.message)
                                                    children=move |item| {
                                                        let kind = item.kind_label();
                                                        let severity = item.severity_label();
                                                        let message = item.message.clone();
                                                        view! {
                                                            <li class="rounded-md border border-border px-3 py-2 text-sm">
                                                                <span class="font-semibold">{kind}</span>
                                                                {format!(" — {severity} — {message}")}
                                                            </li>
                                                        }
                                                    }
                                                />
                                            </ul>
                                        }.into_any()
                                    }}
                                </section>
                            </div>
                        }.into_any()
                    }
                }}
            </Transition>

            <Show when=move || simulation.get().is_some()>
                <section class="space-y-3 rounded-lg border border-border p-4">
                    <h2 class="font-semibold">"Resultado da simulação"</h2>
                    {move || simulation.get().map(|output| {
                        let divergences = output.divergences.clone();
                        let divergences_view = if divergences.is_empty() {
                            view! { <p class="text-sm text-muted-foreground">"Sem divergências na simulação."</p> }.into_any()
                        } else {
                            view! {
                                <ul class="space-y-1 text-sm">
                                    <For
                                        each=move || divergences.clone()
                                        key=|item| format!("{}-{}", item.kind, item.message)
                                        children=move |item| {
                                            let kind = item.kind_label();
                                            let severity = item.severity_label();
                                            let message = item.message.clone();
                                            view! {
                                                <li>
                                                    <span class="font-semibold">{kind}</span>
                                                    {format!(" — {severity} — {message}")}
                                                </li>
                                            }
                                        }
                                    />
                                </ul>
                            }.into_any()
                        };
                        view! {
                            <div class="space-y-3">
                                <div class="grid gap-4 md:grid-cols-4">
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Você recebe"</p>
                                        <p class="font-semibold">{format_cents(output.you_receive_cents)}</p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Lucro"</p>
                                        <p class="font-semibold">{format_cents(output.profit_cents)}</p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Margem"</p>
                                        <p class="font-semibold">{format_bps(output.margin_bps)}</p>
                                    </div>
                                    <div>
                                        <p class="text-xs uppercase text-muted-foreground">"Preço sugerido"</p>
                                        <p class="font-semibold">{format_cents(output.suggested_price_cents)}</p>
                                    </div>
                                </div>
                                {divergences_view}
                            </div>
                        }
                    })}
                </section>
            </Show>

            <section class="space-y-3 rounded-lg border border-border p-4">
                <h2 class="font-semibold">"Dados da oferta"</h2>
                <form class="space-y-4" on:submit=on_save>
                    <OfferFormFields form=form/>
                    <div class="flex flex-wrap gap-2">
                        <button
                            type="submit"
                            disabled=move || busy.get()
                            class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                        >
                            {move || if busy.get() { "Salvando…" } else { "Salvar" }}
                        </button>
                        <button
                            type="button"
                            disabled=move || busy.get()
                            on:click=on_simulate
                            class="rounded-md border border-border px-4 py-2 text-sm disabled:opacity-50"
                        >
                            "Simular"
                        </button>
                        <button
                            type="button"
                            disabled=move || busy.get()
                            on:click=on_delete
                            class="rounded-md border border-red-500 px-4 py-2 text-sm text-red-400 disabled:opacity-50"
                        >
                            "Excluir"
                        </button>
                    </div>
                </form>
            </section>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /pricing/import — importação assistida CSV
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
        return;
    };
    selected_name.set(file.name());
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

#[component]
pub fn PricingImportPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <PricingImportContent/>
        </RequireAuth>
    }
}

#[component]
fn PricingImportContent() -> impl IntoView {
    let ctx = expect_session_context();
    let selected_name = RwSignal::new(String::new());
    let content_text = RwSignal::new(String::new());
    let errors = RwSignal::new(Vec::<String>::new());
    let notice = RwSignal::new(String::new());
    let uploading = RwSignal::new(false);
    let report = RwSignal::new(Option::<ImportReport>::None);

    let on_file_change = move |ev: leptos::ev::Event| {
        #[cfg(target_arch = "wasm32")]
        {
            let input = event_target::<web_sys::HtmlInputElement>(&ev);
            read_selected_file(&input, selected_name, content_text, errors);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&ev, selected_name, content_text, errors);
        }
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if uploading.get_untracked() {
            return;
        }
        errors.set(Vec::new());
        notice.set(String::new());
        report.set(None);
        let content = content_text.get_untracked();
        if content.trim().is_empty() {
            errors.set(vec![
                "Selecione um arquivo CSV ou cole o conteúdo.".to_string()
            ]);
            return;
        }
        let token = ctx.token().unwrap_or_default();
        if token.is_empty() {
            errors.set(vec!["sessão expirada".to_string()]);
            return;
        }
        let file_name = {
            let name = selected_name.get_untracked();
            if name.trim().is_empty() {
                "colado.csv".to_string()
            } else {
                name
            }
        };
        uploading.set(true);
        leptos::task::spawn_local(async move {
            let result = ImportOffersUseCase::new(api())
                .execute(&token, ImportForm { file_name, content })
                .await;
            uploading.set(false);
            match result {
                Ok(output) => {
                    notice.set(format!(
                        "Importação concluída: {} aceita(s), {} rejeitada(s).",
                        output.accepted_rows, output.rejected_rows
                    ));
                    report.set(Some(output));
                }
                Err(found) => errors.set(errors_to_messages(found)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-3xl space-y-4">
            <div class="flex items-center justify-between gap-4">
                <h1 class="text-2xl font-bold">"Importar ofertas"</h1>
                <A href="/pricing" attr:class="text-sm text-primary underline">
                    "Voltar ao painel"
                </A>
            </div>
            <p class="text-sm text-muted-foreground">
                "Envie um CSV com o cabeçalho canônico de 11 colunas ou cole o conteúdo abaixo. Linhas inválidas não são persistidas."
            </p>
            <p class="rounded-md bg-muted/20 px-3 py-2 font-mono text-xs">
                "code,title,supplier_cost,marketplace_fee_percent,marketplace_fee_fixed,shipping_cost,current_price,target_margin,ncm,ean,csosn"
            </p>
            <ErrorList errors=errors/>
            <Show when=move || !notice.get().is_empty()>
                <SuccessNotice message=notice.get()/>
            </Show>
            <form class="space-y-4 rounded-lg border border-border p-4" on:submit=on_submit>
                <div class="space-y-1">
                    <label for="pricing-import-file" class="block text-sm font-medium">
                        "Arquivo CSV"
                    </label>
                    <input
                        id="pricing-import-file"
                        type="file"
                        accept=".csv,text/csv"
                        class="block w-full text-sm text-muted-foreground"
                        on:change=on_file_change
                    />
                    <Show when=move || !selected_name.get().is_empty()>
                        <p class="text-xs text-muted-foreground">
                            {move || format!("Selecionado: {}", selected_name.get())}
                        </p>
                    </Show>
                </div>
                <TextArea
                    id="pricing-import-content"
                    label="Ou cole o conteúdo CSV"
                    value=content_text
                    on_input=Callback::new(move |value| content_text.set(value))
                />
                <button
                    type="submit"
                    disabled=move || uploading.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50"
                >
                    {move || if uploading.get() { "Importando…" } else { "Importar" }}
                </button>
            </form>

            <Show when=move || report.get().is_some()>
                <section class="space-y-3 rounded-lg border border-border p-4">
                    <h2 class="font-semibold">"Relatório de importação"</h2>
                    {move || report.get().map(|output| view! {
                        <div class="space-y-3">
                            <p class="text-sm">
                                {format!(
                                    "Total: {} — aceitas: {} — rejeitadas: {}",
                                    output.total_rows, output.accepted_rows, output.rejected_rows
                                )}
                            </p>
                            {if output.errors.is_empty() {
                                view! { <p class="text-sm text-muted-foreground">"Nenhuma linha rejeitada."</p> }.into_any()
                            } else {
                                let errors = output.errors.clone();
                                view! {
                                    <div class="overflow-x-auto rounded-lg border border-border">
                                        <table class="w-full text-left text-sm">
                                            <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                                                <tr>
                                                    <th class="px-3 py-2">"Linha"</th>
                                                    <th class="px-3 py-2">"Campo"</th>
                                                    <th class="px-3 py-2">"Mensagem"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                <For
                                                    each=move || errors.clone()
                                                    key=|error| format!("{}-{}-{}", error.line, error.field, error.message)
                                                    children=move |error| view! {
                                                        <tr class="border-t border-border">
                                                            <td class="px-3 py-2">{error.line}</td>
                                                            <td class="px-3 py-2 font-mono text-xs">{error.field}</td>
                                                            <td class="px-3 py-2">{error.message}</td>
                                                        </tr>
                                                    }
                                                />
                                            </tbody>
                                        </table>
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    })}
                </section>
            </Show>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /pricing/divergences — relatório de divergências
// ---------------------------------------------------------------------------

#[component]
pub fn PricingDivergencesPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <PricingDivergencesContent/>
        </RequireAuth>
    }
}

#[component]
fn PricingDivergencesContent() -> impl IntoView {
    let ctx = expect_session_context();
    let severity_filter = RwSignal::new(String::new());
    let kind_filter = RwSignal::new(String::new());
    let page = RwSignal::new(1_u32);

    let divergences = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                severity_filter.get(),
                kind_filter.get(),
                page.get(),
            )
        },
        move |(token, severity, kind, page_number)| async move {
            if token.is_empty() {
                return Err(vec!["sessão expirada".to_string()]);
            }
            let filter = DivergenceFilter::new(
                optional_filter(&severity),
                optional_filter(&kind),
                page_number,
                20,
            );
            ListDivergencesUseCase::new(api())
                .execute(&token, filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-6">
            <div class="flex items-center justify-between gap-4">
                <div>
                    <h1 class="text-2xl font-bold">"Divergências"</h1>
                    <p class="text-sm text-muted-foreground">
                        "Anúncios com prejuízo, margem abaixo do alvo, custo ou dado fiscal ausente."
                    </p>
                </div>
                <A href="/pricing" attr:class="text-sm text-primary underline">
                    "Voltar ao painel"
                </A>
            </div>

            <section class="space-y-3">
                <div class="flex flex-wrap items-end gap-4">
                    <div class="w-48">
                        <SelectField
                            id="pricing-divergence-severity"
                            label="Severidade"
                            value=severity_filter
                            options=severity_filter_options()
                            on_change=Callback::new(move |value| {
                                severity_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                    <div class="w-64">
                        <SelectField
                            id="pricing-divergence-kind"
                            label="Tipo"
                            value=kind_filter
                            options=kind_filter_options()
                            on_change=Callback::new(move |value| {
                                kind_filter.set(value);
                                page.set(1);
                            })
                        />
                    </div>
                </div>

                <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                    {move || match divergences.get() {
                        None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                        Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                        Some(Ok(report)) if report.items.is_empty() => view! {
                            <p class="text-muted-foreground">
                                "Nenhuma divergência encontrada com os filtros atuais."
                            </p>
                        }.into_any(),
                        Some(Ok(report)) => view! {
                            <DivergencesTable report=report page_signal=page/>
                        }.into_any(),
                    }}
                </Transition>
            </section>
        </div>
    }
}

#[component]
fn DivergencesTable(report: DivergenceReport, page_signal: RwSignal<u32>) -> impl IntoView {
    let current_page = report.page;
    let total_pages = report.total_pages();
    let has_previous = current_page > 1;
    let has_next = current_page < total_pages;
    view! {
        <div class="space-y-3">
            <p class="text-sm text-muted-foreground">
                {format!("{} divergência(s) — página {} de {}", report.total, current_page, total_pages)}
            </p>
            <div class="overflow-x-auto rounded-lg border border-border">
                <table class="w-full text-left text-sm">
                    <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                        <tr>
                            <th class="px-3 py-2">"Oferta"</th>
                            <th class="px-3 py-2">"Tipo"</th>
                            <th class="px-3 py-2">"Severidade"</th>
                            <th class="px-3 py-2">"Mensagem"</th>
                            <th class="px-3 py-2">"Preço atual"</th>
                            <th class="px-3 py-2">"Preço sugerido"</th>
                            <th class="px-3 py-2">"Margem atual"</th>
                            <th class="px-3 py-2">"Margem alvo"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || report.items.clone()
                            key=|item| format!("{}-{}-{}", item.offer_id, item.kind, item.message)
                            children=move |item| {
                                let href = format!("/pricing/offers/{}", item.offer_id);
                                let offer_label = format!("{} — {}", item.code, item.title);
                                let kind = item.kind_label();
                                let severity = item.severity_label();
                                let message = item.message.clone();
                                let current_price = format_cents(item.current_price_cents);
                                let suggested = format_cents(item.suggested_price_cents);
                                let current_margin = format_bps(item.current_margin_bps);
                                let target_margin = format_bps(item.target_margin_bps);
                                view! {
                                    <tr class="border-t border-border">
                                        <td class="px-3 py-2">
                                            <A href=href>{offer_label}</A>
                                        </td>
                                        <td class="px-3 py-2">{kind}</td>
                                        <td class="px-3 py-2">{severity}</td>
                                        <td class="px-3 py-2">{message}</td>
                                        <td class="px-3 py-2">{current_price}</td>
                                        <td class="px-3 py-2">{suggested}</td>
                                        <td class="px-3 py-2">{current_margin}</td>
                                        <td class="px-3 py-2">{target_margin}</td>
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
    use shared_kernel::DomainError;

    #[test]
    fn errors_to_messages_preserves_full_list() {
        let errors = DomainErrors::from(vec![
            DomainError::validation("primeiro erro"),
            DomainError::validation("segundo erro"),
        ]);
        assert_eq!(
            errors_to_messages(errors),
            vec!["primeiro erro", "segundo erro"]
        );
    }

    #[test]
    fn filter_and_form_options_cover_all_enum_values() {
        let status_filters = status_filter_options();
        assert_eq!(status_filters.len(), 3);
        assert_eq!(status_filters[0].0, "");
        assert_eq!(status_filter_options_count(), 3);

        let status_form = status_form_options();
        assert_eq!(status_form.len(), 2);
        assert!(status_form.iter().any(|(value, _)| value == "Active"));
        assert!(status_form.iter().any(|(value, _)| value == "Inactive"));

        let severities = severity_filter_options();
        assert_eq!(severities.len(), 5);
        assert!(severities.iter().any(|(value, _)| value == "Critical"));
        assert_eq!(severity_filter_options().len(), 5);

        let kinds = kind_filter_options();
        assert_eq!(kinds.len(), 6);
        assert!(kinds.iter().any(|(value, _)| value == "MarginBelowTarget"));
        assert_eq!(kind_filter_options().len(), 6);
    }

    fn status_filter_options_count() -> usize {
        status_filter_options().len()
    }
}
