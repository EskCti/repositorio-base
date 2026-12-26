//! Página `/observability` do web admin (Leptos SSR + hydrate).
//!
//! Protegida por `RequireAuth`: consulta `/health` e `/metrics` da API e exibe
//! saúde, latência (média/p95), requisições em voo, rotas e contadores de
//! negócio. Erros da API são exibidos por completo (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use shared_kernel::DomainErrors;

use crate::features::catalog::presentation::components::ErrorItems;
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::observability::application::{
    GetObservabilityOverviewUseCase, IObservabilityApi,
};
use crate::features::observability::domain::{
    ObservabilityOverview, ObservabilitySummary, RouteMetricRow,
};
use crate::features::observability::infrastructure::HttpObservabilityApi;

fn api() -> Arc<dyn IObservabilityApi> {
    Arc::new(HttpObservabilityApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn neutral_overview() -> ObservabilityOverview {
    ObservabilityOverview {
        health_status: "—".to_string(),
        summary: ObservabilitySummary::default(),
    }
}

fn format_percent(rate: f64) -> String {
    format!("{:.2}%", rate * 100.0)
}

fn format_ms(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value:.2} ms"),
        _ => "—".to_string(),
    }
}

fn format_value(value: f64) -> String {
    if !value.is_finite() {
        "—".to_string()
    } else if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

fn format_labels(labels: &str) -> String {
    if labels.trim().is_empty() {
        "—".to_string()
    } else {
        labels.to_string()
    }
}

#[component]
pub fn ObservabilityPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ObservabilityContent/>
        </RequireAuth>
    }
}

#[component]
fn ObservabilityContent() -> impl IntoView {
    let reload = RwSignal::new(0_u32);
    let overview = Resource::new(
        move || reload.get(),
        move |_| async move {
            GetObservabilityOverviewUseCase::new(api())
                .execute()
                .await
                .map_err(errors_to_messages)
        },
    );
    let on_refresh = move |_| {
        reload.update(|value| *value += 1);
    };

    view! {
        <div class="space-y-6">
            <header class="flex flex-wrap items-start justify-between gap-4">
                <div class="space-y-1">
                    <h1 class="text-2xl font-bold">"Observabilidade"</h1>
                    <p class="text-sm text-muted-foreground">
                        "Saúde, latência e contadores operacionais derivados de /health e /metrics."
                    </p>
                </div>
                <button
                    type="button"
                    on:click=on_refresh
                    class="rounded-md border border-border px-4 py-2 text-sm hover:bg-muted/30"
                >
                    "Atualizar"
                </button>
            </header>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match overview.get() {
                    Some(Ok(data)) => view! { <OverviewView overview=data/> }.into_any(),
                    Some(Err(errors)) => view! {
                        <div class="space-y-4">
                            <ErrorItems errors=errors/>
                            <OverviewView overview=neutral_overview()/>
                        </div>
                    }
                    .into_any(),
                    None => view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any(),
                }}
            </Transition>
        </div>
    }
}

#[component]
fn OverviewView(overview: ObservabilityOverview) -> impl IntoView {
    let health = overview.health_status;
    let summary = overview.summary;
    let total_requests = summary.total_requests;
    let error_requests = summary.error_requests;
    let error_rate = format_percent(summary.error_rate);
    let avg_latency = format_ms(summary.avg_latency_ms);
    let p95_latency = format_ms(summary.p95_latency_ms);
    let in_flight = summary.in_flight;
    let routes = summary.routes;
    let business_metrics = summary.business_metrics;
    let has_routes = !routes.is_empty();
    let has_business = !business_metrics.is_empty();

    view! {
        <div class="space-y-6">
            <section class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                <MetricCard
                    label="Status do health"
                    value=health
                    detail="GET /health"
                />
                <MetricCard
                    label="Requisições totais"
                    value=format_value(total_requests as f64)
                    detail="http_requests_total"
                />
                <MetricCard
                    label="Taxa de erro (5xx)"
                    value=error_rate
                    detail=format!("{error_requests} erro(s) 5xx")
                />
                <MetricCard
                    label="Latência média"
                    value=avg_latency
                    detail="http_request_duration_seconds"
                />
                <MetricCard
                    label="Latência p95"
                    value=p95_latency
                    detail="derivada do histograma"
                />
                <MetricCard
                    label="Requisições em voo"
                    value=format_value(in_flight as f64)
                    detail="http_requests_in_flight"
                />
            </section>

            <section class="space-y-3 rounded-lg border border-border p-4">
                <h2 class="font-semibold">"Requisições por rota"</h2>
                <Show
                    when=move || has_routes
                    fallback=|| view! {
                        <p class="text-sm text-muted-foreground">"Sem requisições registradas."</p>
                    }
                >
                    <RoutesTable routes=routes.clone()/>
                </Show>
            </section>

            <section class="space-y-3 rounded-lg border border-border p-4">
                <h2 class="font-semibold">"Contadores de negócio"</h2>
                <Show
                    when=move || has_business
                    fallback=|| view! {
                        <p class="text-sm text-muted-foreground">"Sem métricas de negócio disponíveis."</p>
                    }
                >
                    <BusinessTable rows=business_metrics.clone()/>
                </Show>
            </section>
        </div>
    }
}

#[component]
fn MetricCard(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    #[prop(into)] detail: String,
) -> impl IntoView {
    let has_detail = !detail.trim().is_empty();
    view! {
        <div class="rounded-lg border border-border bg-muted/10 p-4">
            <p class="text-xs uppercase tracking-wide text-muted-foreground">{label}</p>
            <p class="mt-1 text-2xl font-semibold">{value}</p>
            <Show when=move || has_detail>
                <p class="mt-1 text-xs text-muted-foreground">{detail.clone()}</p>
            </Show>
        </div>
    }
}

#[component]
fn RoutesTable(routes: Vec<RouteMetricRow>) -> impl IntoView {
    view! {
        <div class="overflow-x-auto rounded-lg border border-border">
            <table class="w-full text-left text-sm">
                <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                    <tr>
                        <th class="px-3 py-2">"Método"</th>
                        <th class="px-3 py-2">"Rota"</th>
                        <th class="px-3 py-2">"Status"</th>
                        <th class="px-3 py-2">"Requisições"</th>
                        <th class="px-3 py-2">"Latência média"</th>
                    </tr>
                </thead>
                <tbody>
                    <For
                        each=move || routes.clone()
                        key=|row| format!("{}:{}:{}", row.method, row.route, row.status)
                        children=move |row| {
                            let avg = format_ms(row.avg_latency_ms);
                            view! {
                                <tr class="border-t border-border">
                                    <td class="px-3 py-2 font-mono text-xs">{row.method.clone()}</td>
                                    <td class="px-3 py-2 font-mono text-xs">{row.route.clone()}</td>
                                    <td class="px-3 py-2">{row.status}</td>
                                    <td class="px-3 py-2">{row.requests}</td>
                                    <td class="px-3 py-2 text-xs text-muted-foreground">{avg}</td>
                                </tr>
                            }
                        }
                    />
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn BusinessTable(
    rows: Vec<crate::features::observability::domain::BusinessMetricRow>,
) -> impl IntoView {
    view! {
        <div class="overflow-x-auto rounded-lg border border-border">
            <table class="w-full text-left text-sm">
                <thead class="bg-muted/30 text-xs uppercase text-muted-foreground">
                    <tr>
                        <th class="px-3 py-2">"Métrica"</th>
                        <th class="px-3 py-2">"Labels"</th>
                        <th class="px-3 py-2">"Valor"</th>
                    </tr>
                </thead>
                <tbody>
                    <For
                        each=move || rows.clone()
                        key=|row| format!("{}:{}", row.name, row.labels)
                        children=move |row| {
                            let labels = format_labels(&row.labels);
                            let value = format_value(row.value);
                            view! {
                                <tr class="border-t border-border">
                                    <td class="px-3 py-2 font-mono text-xs">{row.name.clone()}</td>
                                    <td class="px-3 py-2 font-mono text-xs text-muted-foreground">
                                        {labels}
                                    </td>
                                    <td class="px-3 py-2">{value}</td>
                                </tr>
                            }
                        }
                    />
                </tbody>
            </table>
        </div>
    }
}
