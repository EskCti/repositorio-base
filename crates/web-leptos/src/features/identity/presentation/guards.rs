//! Guards de autenticação e RBAC no cliente.
//!
//! - Sem `AuthSession` → redireciona para `/login` (apenas no browser).
//! - `/users*` exige `role == Admin`; caso contrário bloqueia **sem chamar a
//!   API** (a autorização definitiva continua no backend).
//!
//! No SSR a sessão é anônima (`ready = false`), então os guards renderizam um
//! placeholder até a hidratação terminar — evitando redirect durante o SSR.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::features::identity::domain::AuthSession;
use crate::features::identity::presentation::session_context::expect_session_context;

/// `true` se há sessão ativa.
pub fn is_authenticated(session: Option<&AuthSession>) -> bool {
    session.is_some()
}

/// `true` se há sessão ativa **e** o papel é `Admin` (RN-006).
pub fn can_access_admin(session: Option<&AuthSession>) -> bool {
    matches!(session, Some(session) if session.role.is_admin())
}

fn is_browser() -> bool {
    cfg!(target_arch = "wasm32")
}

#[component]
fn SessionLoading() -> impl IntoView {
    view! {
        <p class="text-sm text-muted-foreground" role="status">
            "Verificando sessão…"
        </p>
    }
}

#[component]
fn Forbidden() -> impl IntoView {
    view! {
        <div class="space-y-2" role="alert">
            <h2 class="text-xl font-semibold">"Acesso negado"</h2>
            <p class="text-sm text-muted-foreground">
                "Esta área é restrita a administradores."
            </p>
            <a href="/" class="text-sm text-primary underline">
                "Voltar ao dashboard"
            </a>
        </div>
    }
}

/// Exige sessão ativa; caso ausente, redireciona para `/login`.
#[component]
pub fn RequireAuth(children: ChildrenFn) -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if ctx.ready.get() && ctx.session.get().is_none() && is_browser() {
            navigate("/login", NavigateOptions::default());
        }
    });

    let children = StoredValue::new(children);
    view! {
        <Show
            when=move || ctx.ready.get() && ctx.session.get().is_some()
            fallback=|| view! { <SessionLoading/> }
        >
            {move || children.with_value(|render| render())}
        </Show>
    }
}

/// Exige sessão **admin**; bloqueia não-admin sem chamar a API.
#[component]
pub fn RequireAdmin(children: ChildrenFn) -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if ctx.ready.get() && ctx.session.get().is_none() && is_browser() {
            navigate("/login", NavigateOptions::default());
        }
    });

    let children = StoredValue::new(children);
    view! {
        <Show
            when=move || ctx.ready.get() && ctx.session.get().is_some()
            fallback=|| view! { <SessionLoading/> }
        >
            {move || {
                if ctx.is_admin() {
                    children.with_value(|render| render())
                } else {
                    view! { <Forbidden/> }.into_any()
                }
            }}
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::identity::domain::Role;

    fn session(role: Role) -> AuthSession {
        AuthSession::new("jwt", "u-1", "Ana", role)
    }

    #[test]
    fn authentication_guard() {
        assert!(!is_authenticated(None));
        assert!(is_authenticated(Some(&session(Role::Member))));
    }

    #[test]
    fn admin_guard_requires_admin_role() {
        assert!(!can_access_admin(None));
        assert!(!can_access_admin(Some(&session(Role::Member))));
        assert!(can_access_admin(Some(&session(Role::Admin))));
    }
}
