use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::layouts::admin_shell::AdminShell;
use crate::pages::{
    dashboard::DashboardPage, examples::ExamplesPage, placeholder::PlaceholderPage,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/web-leptos.css"/>
        <Title text="Portfolio Hub"/>
        <Router>
            <AdminShell>
                <Routes fallback=|| view! { <p class="p-8">"Página não encontrada"</p> }>
                    <Route path=path!("/") view=DashboardPage/>
                    <Route path=path!("/examples") view=ExamplesPage/>
                    <Route path=path!("/projects") view=|| view! { <PlaceholderPage title="Projetos"/> }/>
                    <Route path=path!("/teams") view=|| view! { <PlaceholderPage title="Equipes"/> }/>
                    <Route path=path!("/technologies") view=|| view! { <PlaceholderPage title="Tecnologias"/> }/>
                    <Route path=path!("/showcase") view=|| view! { <PlaceholderPage title="Showcase"/> }/>
                </Routes>
            </AdminShell>
        </Router>
    }
}
