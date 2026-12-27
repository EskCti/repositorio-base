use dioxus::prelude::*;
use dioxus_router::use_navigator;

use crate::shared::AuthStore;
use crate::widgets::GuardNotice;

use super::routes::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardDecision {
    Allow,
    RedirectToLogin,
    RedirectToHome,
}

pub fn private_route_decision(is_authenticated: bool) -> GuardDecision {
    if is_authenticated {
        GuardDecision::Allow
    } else {
        GuardDecision::RedirectToLogin
    }
}

pub fn public_only_route_decision(is_authenticated: bool) -> GuardDecision {
    if is_authenticated {
        GuardDecision::RedirectToHome
    } else {
        GuardDecision::Allow
    }
}

#[component]
pub fn PrivateRoute(children: Element) -> Element {
    let auth = use_context::<AuthStore>();
    let nav = use_navigator();
    let auth_for_effect = auth.clone();
    let authenticated = auth.is_authenticated();

    use_effect(move || {
        if private_route_decision(auth_for_effect.is_authenticated())
            == GuardDecision::RedirectToLogin
        {
            let _ = nav.push(Route::Login {});
        }
    });

    if authenticated {
        rsx! { {children} }
    } else {
        rsx! { GuardNotice { message: "Faça login para continuar.".to_string() } }
    }
}

#[component]
pub fn PublicOnlyRoute(children: Element) -> Element {
    let auth = use_context::<AuthStore>();
    let nav = use_navigator();
    let auth_for_effect = auth.clone();
    let authenticated = auth.is_authenticated();

    use_effect(move || {
        if public_only_route_decision(auth_for_effect.is_authenticated())
            == GuardDecision::RedirectToHome
        {
            let _ = nav.push(Route::Home {});
        }
    });

    if authenticated {
        rsx! { GuardNotice { message: "Redirecionando para a home...".to_string() } }
    } else {
        rsx! { {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_decisions_cover_both_states() {
        assert_eq!(private_route_decision(true), GuardDecision::Allow);
        assert_eq!(
            private_route_decision(false),
            GuardDecision::RedirectToLogin
        );
        assert_eq!(
            public_only_route_decision(true),
            GuardDecision::RedirectToHome
        );
        assert_eq!(public_only_route_decision(false), GuardDecision::Allow);
    }
}
