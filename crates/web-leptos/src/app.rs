use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::features::bulk::presentation::pages::{BulkJobDetailPage, BulkJobsPage};
use crate::features::catalog::presentation::pages::{
    CatalogDashboardPage, ProjectEditPage, ProjectNewPage, ProjectsPage, TeamEditPage, TeamNewPage,
    TeamsPage, TechnologiesPage,
};
use crate::features::flags::presentation::pages::{FlagEditPage, FlagsPage};
use crate::features::identity::presentation::pages::{
    AssignRolePage, ChangePasswordPage, LoginPage, LogoutPage, ProfilePage, UserNewPage, UsersPage,
};
#[cfg(target_arch = "wasm32")]
use crate::features::identity::presentation::session_context::load_stored_session;
use crate::features::identity::presentation::session_context::SessionContext;
use crate::features::ml_pricing::presentation::pages::{
    OfferDetailPage, OfferNewPage, PricingDivergencesPage, PricingImportPage, PricingPage,
};
use crate::features::observability::presentation::pages::ObservabilityPage;
use crate::features::pdf::presentation::pages::PdfPage;
use crate::features::protheus::presentation::pages::ProtheusTrackPage;
use crate::features::showcase::presentation::pages::{
    ShowcaseDetailPage, ShowcaseEditPage, ShowcaseGalleryPage,
};
use crate::layouts::admin_shell::AdminShell;
use crate::pages::examples::ExamplesPage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    // Sessão global do Identity (token + role) + reidratação do `localStorage`.
    let session = SessionContext::provide();
    Effect::new(move |_| {
        // Apenas no browser: o SSR renderiza estado anônimo (`ready = false`)
        // para que SSR e primeiro render do cliente coincidam na hidratação.
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(stored) = load_stored_session() {
                session.session.set(Some(stored));
            }
            session.ready.set(true);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = session;
        }
    });

    view! {
        <Stylesheet id="leptos" href="/pkg/web-leptos.css"/>
        <Title text="Portfolio Hub"/>
        <Router>
            <AdminShell>
                <Routes fallback=|| view! { <p class="p-8">"Página não encontrada"</p> }>
                    <Route path=path!("/") view=CatalogDashboardPage/>
                    <Route path=path!("/examples") view=ExamplesPage/>
                    <Route path=path!("/projects") view=ProjectsPage/>
                    <Route path=path!("/projects/new") view=ProjectNewPage/>
                    <Route path=path!("/projects/:id") view=ProjectEditPage/>
                    <Route path=path!("/projects/:id/edit") view=ProjectEditPage/>
                    <Route path=path!("/teams") view=TeamsPage/>
                    <Route path=path!("/teams/new") view=TeamNewPage/>
                    <Route path=path!("/teams/:id/edit") view=TeamEditPage/>
                    <Route path=path!("/technologies") view=TechnologiesPage/>
                    <Route path=path!("/showcase") view=ShowcaseGalleryPage/>
                    <Route path=path!("/showcase/:idea") view=ShowcaseDetailPage/>
                    <Route path=path!("/showcase/:idea/edit") view=ShowcaseEditPage/>
                    <Route path=path!("/protheus") view=ProtheusTrackPage/>
                    <Route path=path!("/bulk") view=BulkJobsPage/>
                    <Route path=path!("/bulk/:id") view=BulkJobDetailPage/>
                    <Route path=path!("/flags") view=FlagsPage/>
                    <Route path=path!("/flags/:id") view=FlagEditPage/>
                    <Route path=path!("/pdf") view=PdfPage/>
                    <Route path=path!("/observability") view=ObservabilityPage/>
                    <Route path=path!("/pricing") view=PricingPage/>
                    <Route path=path!("/pricing/offers/new") view=OfferNewPage/>
                    <Route path=path!("/pricing/offers/:id") view=OfferDetailPage/>
                    <Route path=path!("/pricing/import") view=PricingImportPage/>
                    <Route path=path!("/pricing/divergences") view=PricingDivergencesPage/>

                    // US-014 — Identity web admin
                    <Route path=path!("/login") view=LoginPage/>
                    <Route path=path!("/logout") view=LogoutPage/>
                    <Route path=path!("/users") view=UsersPage/>
                    <Route path=path!("/users/new") view=UserNewPage/>
                    <Route path=path!("/users/:id/role") view=AssignRolePage/>
                    <Route path=path!("/profile") view=ProfilePage/>
                    <Route path=path!("/profile/password") view=ChangePasswordPage/>
                </Routes>
            </AdminShell>
        </Router>
    }
}
