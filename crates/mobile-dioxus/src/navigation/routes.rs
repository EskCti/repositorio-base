#![allow(unreachable_code)]

use dioxus::prelude::*;
use dioxus_router::Routable;

use super::guards::{PrivateRoute, PublicOnlyRoute};
use super::shell::AppShell;
use crate::features::catalog::presentation::{
    HomeScreen, ProjectDetailScreen, ProjectFormScreen, ProjectsListScreen,
};
use crate::features::identity::presentation::{LoginScreen, ProfileScreen};
use crate::features::showcase::presentation::{ShowcaseDetailScreen, ShowcaseGalleryScreen};

/// Rotas tipadas do app. `/projects/new` precisa vir antes da rota dinâmica `:id`.
#[derive(Clone, Routable, PartialEq, Debug)]
pub enum Route {
    #[route("/login")]
    Login {},
    #[route("/")]
    Home {},
    #[route("/profile")]
    Profile {},
    #[route("/projects")]
    Projects {},
    #[route("/projects/new")]
    ProjectNew {},
    #[route("/projects/:id")]
    ProjectDetail { id: String },
    #[route("/projects/:id/edit")]
    ProjectEdit { id: String },
    #[route("/showcase")]
    Showcase {},
    #[route("/showcase/:idea")]
    ShowcaseDetail { idea: String },
}

#[component]
pub fn Login() -> Element {
    rsx! {
        PublicOnlyRoute {
            LoginScreen {}
        }
    }
}

#[component]
pub fn Home() -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                HomeScreen {}
            }
        }
    }
}

#[component]
pub fn Profile() -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                ProfileScreen {}
            }
        }
    }
}

#[component]
pub fn Projects() -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                ProjectsListScreen {}
            }
        }
    }
}

#[component]
pub fn ProjectNew() -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                ProjectFormScreen { project_id: None }
            }
        }
    }
}

#[component]
pub fn ProjectDetail(id: String) -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                ProjectDetailScreen { id }
            }
        }
    }
}

#[component]
pub fn ProjectEdit(id: String) -> Element {
    rsx! {
        PrivateRoute {
            AppShell {
                ProjectFormScreen { project_id: Some(id) }
            }
        }
    }
}

#[component]
pub fn Showcase() -> Element {
    rsx! {
        AppShell {
            ShowcaseGalleryScreen {}
        }
    }
}

#[component]
pub fn ShowcaseDetail(idea: String) -> Element {
    rsx! {
        AppShell {
            ShowcaseDetailScreen { idea }
        }
    }
}
