use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::identity::presentation::session_context::expect_session_context;
use crate::shared::shell_navigation::main_nav_items;

const LINK_CLASS: &str = "rounded-md px-3 py-2 text-sm hover:bg-muted focus:outline-none focus:ring-2 focus:ring-primary";

#[component]
pub fn SidebarMenu(open: RwSignal<bool>) -> impl IntoView {
    let items = main_nav_items();
    let ctx = expect_session_context();
    let session_label = move || {
        ctx.session
            .get()
            .map(|session| format!("Sessão: {}", session.name))
            .unwrap_or_default()
    };

    view! {
        <aside
            class=move || format!(
                "fixed inset-y-0 left-0 z-40 w-64 border-r border-border bg-muted/30 transition-transform md:static md:translate-x-0 {}",
                if open.get() { "translate-x-0" } else { "-translate-x-full" }
            )
        >
            <nav class="flex flex-col gap-1 p-4" aria-label="Navegação principal">
                <For
                    each=move || items.clone()
                    key=|item| item.href
                    children=move |item| view! {
                        <A href=item.href attr:class=LINK_CLASS>
                            {item.label}
                        </A>
                    }
                />

                <div class="my-2 border-t border-border" role="presentation"></div>

                // "Usuários" só para Admin (RN-006); guard real também bloqueia `/users*`.
                <Show when=move || ctx.ready.get() && ctx.is_admin()>
                    <A href="/users" attr:class=LINK_CLASS>
                        "Usuários"
                    </A>
                </Show>

                // "Perfil"/"Sair" para sessão ativa.
                <Show when=move || ctx.ready.get() && ctx.session.get().is_some()>
                    <p class="px-3 pt-1 text-xs text-muted-foreground">{session_label}</p>
                    <A href="/profile" attr:class=LINK_CLASS>
                        "Perfil"
                    </A>
                    <A href="/logout" attr:class=LINK_CLASS>
                        "Sair"
                    </A>
                </Show>

                // "Entrar" quando anônimo.
                <Show when=move || ctx.ready.get() && ctx.session.get().is_none()>
                    <A href="/login" attr:class=LINK_CLASS>
                        "Entrar"
                    </A>
                </Show>
            </nav>
        </aside>
        <Show when=move || open.get()>
            <div
                class="fixed inset-0 z-30 bg-black/50 md:hidden"
                role="presentation"
                on:click=move |_| open.set(false)
            ></div>
        </Show>
    }
}
