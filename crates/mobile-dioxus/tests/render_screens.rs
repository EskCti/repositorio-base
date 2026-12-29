//! Testes de renderização (SSR) das telas/widgets e guards com `dioxus-ssr`.

use std::rc::Rc;
use std::sync::Arc;

use dioxus::prelude::*;
use dioxus_history::{History, MemoryHistory};
use dioxus_router::components::HistoryProvider;
use dioxus_router::{Routable, Router};

use mobile_dioxus::features::catalog::domain::{
    HealthDashboard, Project, ProjectSummary, StatusTotal, TeamTotal, TechTotal,
};
use mobile_dioxus::features::catalog::presentation::home_screen::HomeView;
use mobile_dioxus::features::catalog::presentation::project_detail_screen::ProjectDetailView;
use mobile_dioxus::features::catalog::presentation::project_form_screen::ProjectFormView;
use mobile_dioxus::features::catalog::presentation::projects_list_screen::ProjectsListView;
use mobile_dioxus::features::identity::application::{InMemorySessionStorage, SessionManager};
use mobile_dioxus::features::identity::domain::{AuthSession, CurrentUser};
use mobile_dioxus::features::identity::presentation::login_screen::LoginView;
use mobile_dioxus::features::identity::presentation::profile_screen::ProfileView;
use mobile_dioxus::features::showcase::domain::{ShowcaseCard, ShowcaseEntry};
use mobile_dioxus::features::showcase::presentation::detail_screen::ShowcaseDetailView;
use mobile_dioxus::features::showcase::presentation::gallery_screen::ShowcaseGalleryView;
use mobile_dioxus::navigation::guards::{PrivateRoute, PublicOnlyRoute};
use mobile_dioxus::shared::use_auth_store;
use mobile_dioxus::widgets::{BottomNav, EmptyState, ErrorList, GuardNotice, LoadingState};

#[test]
fn error_list_renders_all_errors_in_order() {
    let html = dioxus_ssr::render_element(rsx! {
        ErrorList { errors: vec!["primeiro".to_string(), "segundo".to_string(), "terceiro".to_string()] }
    });
    assert!(html.contains("primeiro"));
    assert!(html.contains("segundo"));
    assert!(html.contains("terceiro"));
    assert!(html.find("primeiro") < html.find("segundo"));

    let empty = dioxus_ssr::render_element(rsx! { ErrorList { errors: vec![] } });
    assert_eq!(empty, "");
}

#[test]
fn simple_widgets_render_messages() {
    let loading = dioxus_ssr::render_element(
        rsx! { LoadingState { message: "Carregando projetos...".to_string() } },
    );
    assert!(loading.contains("Carregando projetos..."));

    let empty =
        dioxus_ssr::render_element(rsx! { EmptyState { message: "Nenhum projeto.".to_string() } });
    assert!(empty.contains("Nenhum projeto."));

    let guard = dioxus_ssr::render_element(
        rsx! { GuardNotice { message: "Faça login para continuar.".to_string() } },
    );
    assert!(guard.contains("Faça login para continuar."));
}

#[component]
fn BottomNavHarness() -> Element {
    rsx! {
        BottomNav {
            on_portfolio: move |_| {},
            on_showcase: move |_| {},
            on_profile: move |_| {},
        }
    }
}

#[test]
fn bottom_nav_renders_navigation_items() {
    let mut vdom = VirtualDom::new(BottomNavHarness);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Portfólio"));
    assert!(html.contains("Showcase"));
    assert!(html.contains("Perfil"));
}

#[component]
fn LoginHarness(errors: Vec<String>, loading: bool) -> Element {
    rsx! {
        LoginView {
            email: "ana@example.com".to_string(),
            password: "secret".to_string(),
            errors,
            loading,
            on_email: move |_| {},
            on_password: move |_| {},
            on_submit: move |_| {},
            on_showcase: move |_| {},
        }
    }
}

fn render_login(errors: Vec<String>, loading: bool) -> String {
    let mut vdom = VirtualDom::new_with_props(LoginHarness, LoginHarnessProps { errors, loading });
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn login_screen_renders_loading_errors_and_showcase_entry() {
    let loading = render_login(vec![], true);
    assert!(loading.contains("Entrando..."));
    assert!(loading.contains("Ver vitrine pública (Showcase)"));
    assert!(loading.contains("disabled"));

    let html = render_login(
        vec![
            "Informe o e-mail.".into(),
            "Informe a senha.".into(),
            "invalid credentials".into(),
        ],
        false,
    );
    assert!(html.contains("Informe o e-mail."));
    assert!(html.contains("Informe a senha."));
    assert!(html.contains("invalid credentials"));
    assert!(html.contains(">Entrar<"));
}

#[component]
fn ProfileHarness(loading: bool, saving: bool, errors: Vec<String>) -> Element {
    rsx! {
        ProfileView {
            name: "Ana".to_string(),
            email: "ana@example.com".to_string(),
            role: "Member".to_string(),
            status: "Active".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            errors,
            loading,
            saving,
            on_name: move |_| {},
            on_email: move |_| {},
            on_save: move |_| {},
            on_logout: move |_| {},
        }
    }
}

fn render_profile(loading: bool, saving: bool, errors: Vec<String>) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ProfileHarness,
        ProfileHarnessProps {
            loading,
            saving,
            errors,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn profile_screen_renders_loading_profile_and_errors() {
    let loading = render_profile(true, false, vec![]);
    assert!(loading.contains("Carregando perfil..."));
    assert!(loading.contains("Sair"));

    let html = render_profile(false, false, vec![]);
    assert!(html.contains("Ana"));
    assert!(html.contains("ana@example.com"));
    assert!(html.contains("Member"));
    assert!(html.contains("Active"));
    assert!(html.contains("Salvar perfil"));
    assert!(html.contains("Sair"));

    let saving = render_profile(
        false,
        true,
        vec!["Informe o nome.".into(), "E-mail inválido.".into()],
    );
    assert!(saving.contains("Salvando..."));
    assert!(saving.contains("Informe o nome."));
    assert!(saving.contains("E-mail inválido."));
}

fn sample_dashboard() -> HealthDashboard {
    HealthDashboard {
        total_projects: 4,
        by_status: vec![StatusTotal {
            status: "Planned".into(),
            total: 3,
        }],
        by_team: vec![TeamTotal {
            team_id: "team-1".into(),
            total: 2,
        }],
        by_technology: vec![TechTotal {
            tech_id: "tech-1".into(),
            total: 1,
        }],
    }
}

#[component]
fn HomeHarness(dashboard: Option<HealthDashboard>, errors: Vec<String>, loading: bool) -> Element {
    rsx! {
        HomeView {
            dashboard,
            errors,
            loading,
            on_projects: move |_| {},
            on_refresh: move |_| {},
        }
    }
}

fn render_home(dashboard: Option<HealthDashboard>, errors: Vec<String>, loading: bool) -> String {
    let mut vdom = VirtualDom::new_with_props(
        HomeHarness,
        HomeHarnessProps {
            dashboard,
            errors,
            loading,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn home_screen_renders_loading_dashboard_and_errors() {
    let loading = render_home(None, vec![], true);
    assert!(loading.contains("Carregando resumo..."));
    assert!(loading.contains("Ver projetos"));

    let html = render_home(Some(sample_dashboard()), vec![], false);
    assert!(html.contains("Total de projetos"));
    assert!(html.contains("4"));
    assert!(html.contains("Planned"));
    assert!(html.contains("team-1"));
    assert!(html.contains("tech-1"));

    let empty = render_home(
        Some(HealthDashboard::default()),
        vec!["unauthorized".into(), "tente novamente".into()],
        false,
    );
    assert!(empty.contains("Sem dados."));
    assert!(empty.contains("unauthorized"));
    assert!(empty.contains("tente novamente"));
}

fn sample_project_summary() -> ProjectSummary {
    ProjectSummary {
        id: "p1".into(),
        name: "Atlas".into(),
        status: "Planned".into(),
        start: Some("2026-01-01".into()),
        end: Some("2026-02-01".into()),
        owner_id: "u1".into(),
        team_ids: vec![],
        tech_ids: vec![],
    }
}

#[component]
fn ProjectsListHarness(items: Vec<ProjectSummary>, loading: bool, errors: Vec<String>) -> Element {
    rsx! {
        ProjectsListView {
            items,
            page: 1,
            per_page: 20,
            total: 25,
            status_filter: String::new(),
            errors,
            loading,
            on_status: move |_| {},
            on_prev: move |_| {},
            on_next: move |_| {},
            on_open: move |_| {},
            on_new: move |_| {},
        }
    }
}

fn render_projects_list(items: Vec<ProjectSummary>, loading: bool, errors: Vec<String>) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ProjectsListHarness,
        ProjectsListHarnessProps {
            items,
            loading,
            errors,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn projects_list_renders_cards_empty_loading_and_errors() {
    let html = render_projects_list(vec![sample_project_summary()], false, vec![]);
    assert!(html.contains("Atlas"));
    assert!(html.contains("Planned"));
    assert!(html.contains("Novo projeto"));
    assert!(html.contains("Página 1"));
    assert!(html.contains("25 projeto(s)"));

    let empty = render_projects_list(vec![], false, vec![]);
    assert!(empty.contains("Nenhum projeto encontrado."));

    let loading = render_projects_list(vec![], true, vec![]);
    assert!(loading.contains("Carregando projetos..."));

    let errors = render_projects_list(
        vec![sample_project_summary()],
        false,
        vec!["project not found".into(), "erro 2".into()],
    );
    assert!(errors.contains("project not found"));
    assert!(errors.contains("erro 2"));
}

fn sample_project(status: &str) -> Project {
    Project {
        id: "p1".into(),
        name: "Atlas".into(),
        description: "descrição".into(),
        status: status.into(),
        start: Some("2026-01-01".into()),
        end: Some("2026-02-01".into()),
        owner_id: "u1".into(),
        archived_at: None,
        team_ids: vec!["t1".into()],
        tech_ids: vec!["x1".into()],
    }
}

#[component]
fn ProjectDetailHarness(
    project: Option<Project>,
    loading: bool,
    errors: Vec<String>,
    read_only: bool,
) -> Element {
    rsx! {
        ProjectDetailView {
            project,
            errors,
            loading,
            read_only,
            on_edit: move |_| {},
            on_back: move |_| {},
        }
    }
}

fn render_project_detail(
    project: Option<Project>,
    loading: bool,
    errors: Vec<String>,
    read_only: bool,
) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ProjectDetailHarness,
        ProjectDetailHarnessProps {
            project,
            loading,
            errors,
            read_only,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn project_detail_renders_project_archived_loading_and_errors() {
    let html = render_project_detail(Some(sample_project("Planned")), false, vec![], false);
    assert!(html.contains("Atlas"));
    assert!(html.contains("descrição"));
    assert!(html.contains("Planned"));
    assert!(html.contains("t1"));
    assert!(html.contains("x1"));
    assert!(html.contains(">Editar<"));

    let archived = render_project_detail(Some(sample_project("Archived")), false, vec![], true);
    assert!(archived.contains("Projeto arquivado (somente leitura)."));
    assert!(!archived.contains(">Editar<"));

    let loading = render_project_detail(None, true, vec![], false);
    assert!(loading.contains("Carregando projeto..."));

    let errors = render_project_detail(None, false, vec!["project not found".into()], false);
    assert!(errors.contains("project not found"));
    assert!(errors.contains("Voltar"));
}

#[component]
fn ProjectFormHarness(
    is_edit: bool,
    archived: bool,
    loading: bool,
    saving: bool,
    errors: Vec<String>,
) -> Element {
    rsx! {
        ProjectFormView {
            is_edit,
            archived,
            loading,
            saving,
            name: "Atlas".to_string(),
            description: "desc".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-02-01".to_string(),
            owner_id: "u1".to_string(),
            status: "Planned".to_string(),
            errors,
            on_name: move |_| {},
            on_description: move |_| {},
            on_start: move |_| {},
            on_end: move |_| {},
            on_owner: move |_| {},
            on_status: move |_| {},
            on_submit: move |_| {},
            on_back: move |_| {},
        }
    }
}

fn render_project_form(
    is_edit: bool,
    archived: bool,
    loading: bool,
    saving: bool,
    errors: Vec<String>,
) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ProjectFormHarness,
        ProjectFormHarnessProps {
            is_edit,
            archived,
            loading,
            saving,
            errors,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn project_form_renders_create_edit_archived_loading_and_errors() {
    let create = render_project_form(false, false, false, false, vec![]);
    assert!(create.contains("Novo projeto"));
    assert!(create.contains("Salvar projeto"));
    assert!(create.contains("Atlas"));
    assert!(!create.contains("project-status"));

    let edit = render_project_form(true, false, false, false, vec![]);
    assert!(edit.contains("Editar projeto"));
    assert!(edit.contains("project-status"));
    assert!(edit.contains("Completed"));

    let archived = render_project_form(true, true, false, false, vec![]);
    assert!(archived.contains("Projeto arquivado (somente leitura)."));
    assert!(!archived.contains("Salvar projeto"));

    let loading = render_project_form(true, false, true, false, vec![]);
    assert!(loading.contains("Carregando projeto..."));

    let saving = render_project_form(
        true,
        false,
        false,
        true,
        vec!["Informe o nome do projeto.".into(), "erro 2".into()],
    );
    assert!(saving.contains("Salvando..."));
    assert!(saving.contains("Informe o nome do projeto."));
    assert!(saving.contains("erro 2"));
}

fn sample_card() -> ShowcaseCard {
    ShowcaseCard {
        id: "s1".into(),
        idea_number: 1,
        title: "Gateway".into(),
        summary: "resumo".into(),
        status: "Planned".into(),
        release: "Mvp".into(),
        track: Some("Portfolio".into()),
        demo_link: None,
        project_ref: None,
    }
}

#[component]
fn ShowcaseGalleryHarness(items: Vec<ShowcaseCard>, loading: bool, errors: Vec<String>) -> Element {
    rsx! {
        ShowcaseGalleryView {
            items,
            page: 1,
            per_page: 20,
            total: 20,
            release_filter: "Mvp".to_string(),
            status_filter: "Planned".to_string(),
            errors,
            loading,
            on_release: move |_| {},
            on_status: move |_| {},
            on_prev: move |_| {},
            on_next: move |_| {},
            on_open: move |_| {},
            on_refresh: move |_| {},
        }
    }
}

fn render_gallery(items: Vec<ShowcaseCard>, loading: bool, errors: Vec<String>) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ShowcaseGalleryHarness,
        ShowcaseGalleryHarnessProps {
            items,
            loading,
            errors,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn showcase_gallery_renders_cards_empty_loading_and_errors() {
    let html = render_gallery(vec![sample_card()], false, vec![]);
    assert!(html.contains("Showcase"));
    assert!(html.contains("#1 Gateway"));
    assert!(html.contains("Mvp"));
    assert!(html.contains("Planned"));
    assert!(html.contains("Ver detalhe"));
    assert!(html.contains("showcase-release"));

    let empty = render_gallery(vec![], false, vec![]);
    assert!(empty.contains("Nenhuma ideia encontrada."));

    let loading = render_gallery(vec![], true, vec![]);
    assert!(loading.contains("Carregando vitrine..."));

    let errors = render_gallery(
        vec![sample_card()],
        false,
        vec!["invalid release tag".into(), "erro 2".into()],
    );
    assert!(errors.contains("invalid release tag"));
    assert!(errors.contains("erro 2"));
}

fn sample_entry() -> ShowcaseEntry {
    ShowcaseEntry {
        id: "s1".into(),
        idea_number: 1,
        title: "Gateway".into(),
        summary: "resumo".into(),
        status: "Done".into(),
        release: "R1".into(),
        track: Some("Protheus".into()),
        demo_link: Some("https://demo.example.com".into()),
        readme_md: "# Por que esta arquitetura?".into(),
        project_ref: None,
    }
}

#[component]
fn ShowcaseDetailHarness(
    entry: Option<ShowcaseEntry>,
    loading: bool,
    errors: Vec<String>,
) -> Element {
    rsx! {
        ShowcaseDetailView {
            entry,
            errors,
            loading,
            on_back: move |_| {},
        }
    }
}

fn render_showcase_detail(
    entry: Option<ShowcaseEntry>,
    loading: bool,
    errors: Vec<String>,
) -> String {
    let mut vdom = VirtualDom::new_with_props(
        ShowcaseDetailHarness,
        ShowcaseDetailHarnessProps {
            entry,
            loading,
            errors,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn showcase_detail_renders_readme_link_loading_and_invalid_idea() {
    let html = render_showcase_detail(Some(sample_entry()), false, vec![]);
    assert!(html.contains("#1 Gateway"));
    assert!(html.contains("R1 · Done · Protheus"));
    assert!(html.contains("Por que esta arquitetura?"));
    assert!(html.contains("https://demo.example.com"));
    assert!(html.contains("Voltar à galeria"));

    let loading = render_showcase_detail(None, true, vec![]);
    assert!(loading.contains("Carregando ideia..."));

    let errors = render_showcase_detail(
        None,
        false,
        vec!["Número de ideia inválido: use um valor entre 1 e 24.".into()],
    );
    assert!(errors.contains("Número de ideia inválido"));
    assert!(errors.contains("Voltar à galeria"));
}

#[derive(Clone, Routable, PartialEq, Debug)]
enum TestRoute {
    #[route("/")]
    Home {},
    #[route("/login")]
    Login {},
    #[route("/private")]
    Private {},
    #[route("/showcase")]
    Public {},
}

#[component]
fn Home() -> Element {
    rsx! { span { "home content" } }
}

#[component]
fn Login() -> Element {
    rsx! {
        PublicOnlyRoute {
            span { "login form" }
        }
    }
}

#[component]
fn Private() -> Element {
    rsx! {
        PrivateRoute {
            span { "private content" }
        }
    }
}

#[component]
fn Public() -> Element {
    rsx! { span { "showcase public content" } }
}

#[component]
fn GuardTestApp(path: String, authenticated: bool) -> Element {
    let manager = Arc::new(SessionManager::new(Arc::new(InMemorySessionStorage::new())));
    if authenticated {
        manager.set_session(AuthSession::new(
            "token",
            "Bearer",
            3600,
            CurrentUser::new("u1", "Ana", "ana@example.com", "Member"),
        ));
    }
    let auth = use_auth_store(manager);
    use_context_provider(|| auth);
    rsx! {
        HistoryProvider {
            history: move |_| {
                Rc::new(MemoryHistory::with_initial_path(path.clone())) as Rc<dyn History>
            },
            Router::<TestRoute> {}
        }
    }
}

fn render_guard(path: &str, authenticated: bool) -> String {
    let mut vdom = VirtualDom::new_with_props(
        GuardTestApp,
        GuardTestAppProps {
            path: path.to_string(),
            authenticated,
        },
    );
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn guards_block_private_route_and_redirect_public_only() {
    let blocked = render_guard("/private", false);
    assert!(blocked.contains("Faça login para continuar."));
    assert!(!blocked.contains("private content"));

    let allowed = render_guard("/private", true);
    assert!(allowed.contains("private content"));

    let anonymous_login = render_guard("/login", false);
    assert!(anonymous_login.contains("login form"));

    let authenticated_login = render_guard("/login", true);
    assert!(authenticated_login.contains("Redirecionando para a home..."));
    assert!(!authenticated_login.contains("login form"));

    let showcase = render_guard("/showcase", false);
    assert!(showcase.contains("showcase public content"));
}
