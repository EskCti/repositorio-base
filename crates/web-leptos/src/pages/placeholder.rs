use leptos::prelude::*;

/// Página de referência para seções ainda não implementadas.
///
/// Não contém regra de negócio: apenas mantém a navegação do shell coerente
/// até o épico do Bounded Context correspondente.
#[component]
pub fn PlaceholderPage(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <div>
            <h1 class="text-2xl font-bold">{title}</h1>
            <p class="mt-2 text-muted-foreground">
                "Em construcao — este modulo sera entregue em um epico posterior."
            </p>
        </div>
    }
}
