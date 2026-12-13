//! Páginas do Catalog no web admin (Leptos SSR).
//!
//! Orquestram os use cases e renderizam loading/erro/sucesso. Regra de negócio
//! permanece no backend; erros são exibidos por completo (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use shared_kernel::DomainErrors;

use crate::features::catalog::application::{
    ArchiveProjectUseCase, CreateProjectUseCase, CreateTeamUseCase, CreateTechnologyUseCase,
    GetHealthDashboardUseCase, GetTeamUseCase, ICatalogApi, ListProjectsUseCase, ListTeamsUseCase,
    ListTechnologiesUseCase, UpdateProjectUseCase, UpdateTeamUseCase,
};
use crate::features::catalog::domain::{
    HealthDashboard, MemberForm, MemberRole, Project, ProjectEditForm, ProjectFilter, ProjectForm,
    ProjectStatus, Team, TeamForm, TeamSummary, TechCategory, Technology, TechnologyForm,
};
use crate::features::catalog::infrastructure::HttpCatalogApi;
use crate::features::catalog::presentation::components::{
    ErrorItems, ErrorList, SelectField, TextArea, TextField,
};
use crate::features::identity::presentation::guards::RequireAuth;
use crate::features::identity::presentation::session_context::expect_session_context;

fn api() -> Arc<dyn ICatalogApi> {
    Arc::new(HttpCatalogApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

fn empty_to_none(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn status_options(include_all: bool) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = Vec::new();
    if include_all {
        options.push((String::new(), "Todos".into()));
    }
    for status in ProjectStatus::all() {
        options.push((status.as_str().to_string(), status.label().into()));
    }
    options
}

fn status_edit_options() -> Vec<(String, String)> {
    ProjectStatus::all()
        .into_iter()
        .filter(|status| *status != ProjectStatus::Archived)
        .map(|status| (status.as_str().to_string(), status.label().into()))
        .collect()
}

fn member_role_options() -> Vec<(String, String)> {
    MemberRole::all()
        .into_iter()
        .map(|role| (role.as_str().to_string(), role.label().to_string()))
        .collect()
}

fn tech_category_options(include_empty: bool) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = Vec::new();
    if include_empty {
        options.push((String::new(), "Sem categoria".into()));
    }
    for category in TechCategory::all() {
        options.push((category.as_str().to_string(), category.label().to_string()));
    }
    options
}

// ---------------------------------------------------------------------------
// / (dashboard de saúde)
// ---------------------------------------------------------------------------

#[component]
pub fn CatalogDashboardPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <DashboardContent/>
        </RequireAuth>
    }
}

#[component]
fn DashboardContent() -> impl IntoView {
    let ctx = expect_session_context();
    let dashboard = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(HealthDashboard::default());
            }
            GetHealthDashboardUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-6">
            <h1 class="text-2xl font-bold">"Saúde do portfólio"</h1>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match dashboard.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(data)) => view! {
                        <div class="space-y-6">
                            <div class="rounded-lg border border-border p-4">
                                <p class="text-sm text-muted-foreground">"Total de projetos"</p>
                                <p class="text-3xl font-bold">{data.total_projects}</p>
                            </div>
                            <div class="grid gap-4 md:grid-cols-3">
                                <div class="rounded-lg border border-border p-4">
                                    <h2 class="mb-2 font-semibold">"Por status"</h2>
                                    <ul class="space-y-1 text-sm">
                                        <For
                                            each=move || data.by_status.clone()
                                            key=|item| item.status.clone()
                                            children=move |item| {
                                                let label = ProjectStatus::parse(&item.status).label();
                                                view! { <li>{format!("{label}: {}", item.total)}</li> }
                                            }
                                        />
                                    </ul>
                                </div>
                                <div class="rounded-lg border border-border p-4">
                                    <h2 class="mb-2 font-semibold">"Por equipe"</h2>
                                    <ul class="space-y-1 text-sm">
                                        <For
                                            each=move || data.by_team.clone()
                                            key=|item| item.team_id.clone()
                                            children=move |item| view! {
                                                <li>{format!("{}: {}", short_id(&item.team_id), item.total)}</li>
                                            }
                                        />
                                    </ul>
                                </div>
                                <div class="rounded-lg border border-border p-4">
                                    <h2 class="mb-2 font-semibold">"Por tecnologia"</h2>
                                    <ul class="space-y-1 text-sm">
                                        <For
                                            each=move || data.by_technology.clone()
                                            key=|item| item.tech_id.clone()
                                            children=move |item| view! {
                                                <li>{format!("{}: {}", short_id(&item.tech_id), item.total)}</li>
                                            }
                                        />
                                    </ul>
                                </div>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </Transition>
        </div>
    }
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

// ---------------------------------------------------------------------------
// /projects
// ---------------------------------------------------------------------------

#[component]
pub fn ProjectsPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ProjectsContent/>
        </RequireAuth>
    }
}

#[component]
fn ProjectsContent() -> impl IntoView {
    let ctx = expect_session_context();
    let status_filter = RwSignal::new(String::new());
    let team_filter = RwSignal::new(String::new());
    let tech_filter = RwSignal::new(String::new());
    let page = RwSignal::new(1u32);
    let per_page: u32 = 20;
    let errors = RwSignal::new(Vec::<String>::new());

    let teams = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<TeamSummary>::new());
            }
            ListTeamsUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );
    let technologies = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<Technology>::new());
            }
            ListTechnologiesUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );

    let projects = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                status_filter.get(),
                team_filter.get(),
                tech_filter.get(),
                page.get(),
            )
        },
        move |(token, status, team, tech, page)| async move {
            if token.is_empty() {
                return Ok(crate::features::catalog::domain::ProjectPage::default());
            }
            let filter = ProjectFilter {
                status: empty_to_none(status),
                team: empty_to_none(team),
                tech: empty_to_none(tech),
                page,
                per_page,
            };
            ListProjectsUseCase::new(api())
                .execute(&token, filter)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Projetos"</h1>
                <A href="/projects/new" attr:class="rounded-md bg-primary px-4 py-2 text-sm text-white">
                    "Novo projeto"
                </A>
            </div>

            <ErrorList errors=errors/>

            <div class="grid gap-3 md:grid-cols-3">
                <SelectField
                    id="filter-status"
                    label="Status"
                    value=status_filter
                    options=status_options(true)
                    on_change=Callback::new(move |value| {
                        status_filter.set(value);
                        page.set(1);
                    })
                />
                {move || {
                    let mut options = vec![(String::new(), "Todas".to_string())];
                    if let Some(Ok(list)) = teams.get() {
                        options.extend(list.into_iter().map(|team| (team.id, team.name)));
                    }
                    view! {
                        <SelectField
                            id="filter-team"
                            label="Equipe"
                            value=team_filter
                            options=options
                            on_change=Callback::new(move |value| {
                                team_filter.set(value);
                                page.set(1);
                            })
                        />
                    }
                }}
                {move || {
                    let mut options = vec![(String::new(), "Todas".to_string())];
                    if let Some(Ok(list)) = technologies.get() {
                        options.extend(list.into_iter().map(|technology| (technology.id, technology.tag)));
                    }
                    view! {
                        <SelectField
                            id="filter-tech"
                            label="Tecnologia"
                            value=tech_filter
                            options=options
                            on_change=Callback::new(move |value| {
                                tech_filter.set(value);
                                page.set(1);
                            })
                        />
                    }
                }}
            </div>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match projects.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errs)) => view! { <ErrorItems errors=errs/> }.into_any(),
                    Some(Ok(data)) => {
                        let last_page = ((data.total + per_page as i64 - 1) / per_page as i64).max(1) as u32;
                        let items = data.items.clone();
                        let current_page = data.page;
                        view! {
                            <div class="space-y-3">
                                <div class="overflow-x-auto">
                                    <table class="w-full border-collapse text-sm">
                                        <thead>
                                            <tr class="border-b border-border text-left">
                                                <th scope="col" class="p-2">"Nome"</th>
                                                <th scope="col" class="p-2">"Status"</th>
                                                <th scope="col" class="p-2">"Período"</th>
                                                <th scope="col" class="p-2">"Ações"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            <For
                                                each=move || items.clone()
                                                key=|project| project.id.clone()
                                                children=move |project| {
                                                    let archived = project.status_enum() == ProjectStatus::Archived
                                                        || project.archived_at.is_some();
                                                    let edit_href = format!("/projects/{}/edit", project.id);
                                                    let can_archive = project.status_enum().can_archive();
                                                    let project_id = project.id.clone();
                                                    let resource = projects;
                                                    view! {
                                                        <tr class="border-b border-border/50">
                                                            <td class="p-2">{project.name.clone()}</td>
                                                            <td class="p-2">{project.status_enum().label()}</td>
                                                            <td class="p-2">{period_label(&project)}</td>
                                                            <td class="space-x-3 p-2">
                                                                {if archived {
                                                                    ().into_any()
                                                                } else {
                                                                    view! {
                                                                        <A href=edit_href attr:class="text-primary underline">
                                                                            "Editar"
                                                                        </A>
                                                                    }.into_any()
                                                                }}
                                                                {if can_archive {
                                                                    view! {
                                                                        <button
                                                                            type="button"
                                                                            class="text-red-400 underline"
                                                                            on:click=move |_| {
                                                                                let token = ctx.token().unwrap_or_default();
                                                                                let id = project_id.clone();
                                                                                leptos::task::spawn_local(async move {
                                                                                    match ArchiveProjectUseCase::new(api())
                                                                                        .execute(&token, &id)
                                                                                        .await
                                                                                    {
                                                                                        Ok(_) => resource.refetch(),
                                                                                        Err(error) => {
                                                                                            errors.set(errors_to_messages(error));
                                                                                        }
                                                                                    }
                                                                                });
                                                                            }
                                                                        >
                                                                            "Arquivar"
                                                                        </button>
                                                                    }.into_any()
                                                                } else {
                                                                    ().into_any()
                                                                }}
                                                            </td>
                                                        </tr>
                                                    }
                                                }
                                            />
                                        </tbody>
                                    </table>
                                </div>
                                <div class="flex items-center gap-3 text-sm">
                                    <button
                                        type="button"
                                        class="rounded-md border border-border px-3 py-1 disabled:opacity-50"
                                        disabled=move || current_page <= 1
                                        on:click=move |_| page.update(|value| *value = value.saturating_sub(1).max(1))
                                    >
                                        "Anterior"
                                    </button>
                                    <span>{format!("Página {} de {}", current_page, last_page)}</span>
                                    <button
                                        type="button"
                                        class="rounded-md border border-border px-3 py-1 disabled:opacity-50"
                                        disabled=move || current_page >= last_page
                                        on:click=move |_| page.update(|value| *value = (*value + 1).min(last_page))
                                    >
                                        "Próxima"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    }
                }}
            </Transition>
        </div>
    }
}

fn period_label(project: &Project) -> String {
    match (&project.start, &project.end) {
        (Some(start), Some(end)) => format!("{start} → {end}"),
        _ => "—".to_string(),
    }
}

// ---------------------------------------------------------------------------
// /projects/new
// ---------------------------------------------------------------------------

#[component]
pub fn ProjectNewPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ProjectNewContent/>
        </RequireAuth>
    }
}

#[component]
fn ProjectNewContent() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let start = RwSignal::new(String::new());
    let end = RwSignal::new(String::new());
    let selected_teams = RwSignal::new(Vec::<String>::new());
    let selected_techs = RwSignal::new(Vec::<String>::new());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let teams = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<TeamSummary>::new());
            }
            ListTeamsUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );
    let technologies = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<Technology>::new());
            }
            ListTechnologiesUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let owner_id = ctx
            .session
            .get_untracked()
            .map(|session| session.user_id)
            .unwrap_or_default();
        let form = ProjectForm {
            name: name.get_untracked(),
            description: description.get_untracked(),
            start: start.get_untracked(),
            end: end.get_untracked(),
            owner_id,
            team_ids: selected_teams.get_untracked(),
            tech_ids: selected_techs.get_untracked(),
        };
        let token = ctx.token().unwrap_or_default();
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = CreateProjectUseCase::new(api()).execute(&token, form).await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/projects", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-2xl space-y-4">
            <h1 class="text-2xl font-bold">"Novo projeto"</h1>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <TextField id="project-name" label="Nome" value=name on_input=Callback::new(move |v| name.set(v)) autofocus=true/>
                <TextArea id="project-description" label="Descrição" value=description on_input=Callback::new(move |v| description.set(v))/>
                <div class="grid gap-4 md:grid-cols-2">
                    <TextField id="project-start" label="Início (AAAA-MM-DD)" value=start on_input=Callback::new(move |v| start.set(v)) required=false/>
                    <TextField id="project-end" label="Fim (AAAA-MM-DD)" value=end on_input=Callback::new(move |v| end.set(v)) required=false/>
                </div>

                <div class="grid gap-4 md:grid-cols-2">
                    <fieldset class="space-y-1">
                        <legend class="text-sm font-medium">"Equipes"</legend>
                        {move || match teams.get() {
                            None => view! { <p class="text-sm text-muted-foreground">"Carregando…"</p> }.into_any(),
                            Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                            Some(Ok(list)) => list.into_iter().map(|team| {
                                let id = team.id.clone();
                                view! {
                                    <label class="flex items-center gap-2 text-sm">
                                        <input type="checkbox" on:change=move |ev| toggle(&selected_teams, id.clone(), event_target_checked(&ev))/>
                                        {team.name}
                                    </label>
                                }
                            }).collect_view().into_any(),
                        }}
                    </fieldset>
                    <fieldset class="space-y-1">
                        <legend class="text-sm font-medium">"Tecnologias"</legend>
                        {move || match technologies.get() {
                            None => view! { <p class="text-sm text-muted-foreground">"Carregando…"</p> }.into_any(),
                            Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                            Some(Ok(list)) => list.into_iter().map(|technology| {
                                let id = technology.id.clone();
                                view! {
                                    <label class="flex items-center gap-2 text-sm">
                                        <input type="checkbox" on:change=move |ev| toggle(&selected_techs, id.clone(), event_target_checked(&ev))/>
                                        {technology.tag}
                                    </label>
                                }
                            }).collect_view().into_any(),
                        }}
                    </fieldset>
                </div>

                <button type="submit" disabled=move || submitting.get() class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50">
                    {move || if submitting.get() { "Salvando…" } else { "Criar projeto" }}
                </button>
            </form>
        </div>
    }
}

fn toggle(list: &RwSignal<Vec<String>>, id: String, checked: bool) {
    list.update(|ids| {
        if checked {
            if !ids.contains(&id) {
                ids.push(id);
            }
        } else {
            ids.retain(|value| value != &id);
        }
    });
}

// ---------------------------------------------------------------------------
// /projects/:id (detalhe/edição)
// ---------------------------------------------------------------------------

#[component]
pub fn ProjectEditPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ProjectEditContent/>
        </RequireAuth>
    }
}

#[component]
fn ProjectEditContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let project = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
            )
        },
        move |(token, id)| async move {
            if token.is_empty() || id.is_empty() {
                return Err(vec!["projeto não encontrado".to_string()]);
            }
            let page = ListProjectsUseCase::new(api())
                .execute(
                    &token,
                    ProjectFilter {
                        per_page: 100,
                        ..ProjectFilter::default()
                    },
                )
                .await
                .map_err(errors_to_messages)?;
            page.items
                .into_iter()
                .find(|project| project.id == id)
                .ok_or_else(|| vec!["projeto não encontrado".to_string()])
        },
    );

    view! {
        <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
            {move || match project.get() {
                None => view! { <p>"Carregando…"</p> }.into_any(),
                Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                Some(Ok(project)) => view! { <ProjectEditForm project=project/> }.into_any(),
            }}
        </Transition>
    }
}

#[component]
fn ProjectEditForm(project: Project) -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let navigate_submit = navigate.clone();
    let navigate_archive = navigate.clone();
    let id = project.id.clone();
    let name = RwSignal::new(project.name.clone());
    let description = RwSignal::new(project.description.clone());
    let start = RwSignal::new(project.start.clone().unwrap_or_default());
    let end = RwSignal::new(project.end.clone().unwrap_or_default());
    let status = RwSignal::new(project.status_enum().as_str().to_string());
    let can_archive = project.status_enum().can_archive();
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let form = ProjectEditForm {
            name: name.get_untracked(),
            description: description.get_untracked(),
            start: start.get_untracked(),
            end: end.get_untracked(),
            status: status.get_untracked(),
        };
        let token = ctx.token().unwrap_or_default();
        let id = id.clone();
        let navigate = navigate_submit.clone();
        leptos::task::spawn_local(async move {
            let result = UpdateProjectUseCase::new(api())
                .execute(&token, &id, form)
                .await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/projects", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    let archive_id = project.id.clone();

    view! {
        <div class="mx-auto max-w-2xl space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Editar projeto"</h1>
                <A href="/projects" attr:class="text-sm text-primary underline">"Voltar"</A>
            </div>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <TextField id="project-edit-name" label="Nome" value=name on_input=Callback::new(move |v| name.set(v))/>
                <TextArea id="project-edit-description" label="Descrição" value=description on_input=Callback::new(move |v| description.set(v))/>
                <div class="grid gap-4 md:grid-cols-2">
                    <TextField id="project-edit-start" label="Início (AAAA-MM-DD)" value=start on_input=Callback::new(move |v| start.set(v)) required=false/>
                    <TextField id="project-edit-end" label="Fim (AAAA-MM-DD)" value=end on_input=Callback::new(move |v| end.set(v)) required=false/>
                </div>
                <SelectField id="project-edit-status" label="Status" value=status options=status_edit_options() on_change=Callback::new(move |v| status.set(v))/>
                <div class="flex gap-3">
                    <button type="submit" disabled=move || submitting.get() class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50">
                        {move || if submitting.get() { "Salvando…" } else { "Salvar" }}
                    </button>
                    {if can_archive {
                        view! {
                            <button
                                type="button"
                                class="rounded-md border border-red-400 px-4 py-2 text-sm text-red-400"
                                on:click=move |_| {
                                    let token = ctx.token().unwrap_or_default();
                                    let id = archive_id.clone();
                                    let navigate = navigate_archive.clone();
                                    leptos::task::spawn_local(async move {
                                        if ArchiveProjectUseCase::new(api())
                                            .execute(&token, &id)
                                            .await
                                            .is_ok()
                                        {
                                            navigate("/projects", NavigateOptions::default());
                                        }
                                    });
                                }
                            >
                                "Arquivar"
                            </button>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /teams
// ---------------------------------------------------------------------------

#[component]
pub fn TeamsPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <TeamsContent/>
        </RequireAuth>
    }
}

#[component]
fn TeamsContent() -> impl IntoView {
    let ctx = expect_session_context();
    let teams = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<TeamSummary>::new());
            }
            ListTeamsUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <div class="space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Equipes"</h1>
                <A href="/teams/new" attr:class="rounded-md bg-primary px-4 py-2 text-sm text-white">
                    "Nova equipe"
                </A>
            </div>
            <Transition fallback=|| view! { <p>"Carregando…"</p> }>
                {move || match teams.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(list)) => view! {
                        <ul class="divide-y divide-border rounded-md border border-border">
                            <For
                                each=move || list.clone()
                                key=|team| team.id.clone()
                                children=move |team| {
                                    let href = format!("/teams/{}/edit", team.id);
                                    view! {
                                        <li class="flex items-center justify-between p-3">
                                            <span>{format!("{} ({} membros)", team.name, team.member_count)}</span>
                                            <A href=href attr:class="text-sm text-primary underline">"Editar"</A>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    }.into_any(),
                }}
            </Transition>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /teams/new
// ---------------------------------------------------------------------------

#[component]
pub fn TeamNewPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <TeamNewContent/>
        </RequireAuth>
    }
}

#[component]
fn TeamNewContent() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let name = RwSignal::new(String::new());
    let members = RwSignal::new(Vec::<MemberForm>::new());
    let member_name = RwSignal::new(String::new());
    let member_email = RwSignal::new(String::new());
    let member_role = RwSignal::new(MemberRole::Developer.as_str().to_string());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let add_member = move |_| {
        let member = MemberForm {
            name: member_name.get_untracked(),
            email: member_email.get_untracked(),
            role: member_role.get_untracked(),
        };
        if member.name.trim().is_empty() || member.email.trim().is_empty() {
            return;
        }
        members.update(|list| list.push(member));
        member_name.set(String::new());
        member_email.set(String::new());
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let form = TeamForm {
            name: name.get_untracked(),
            members: members.get_untracked(),
        };
        let token = ctx.token().unwrap_or_default();
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = CreateTeamUseCase::new(api()).execute(&token, form).await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/teams", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-2xl space-y-4">
            <h1 class="text-2xl font-bold">"Nova equipe"</h1>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <TextField id="team-name" label="Nome" value=name on_input=Callback::new(move |v| name.set(v)) autofocus=true/>

                <fieldset class="space-y-2 rounded-md border border-border p-3">
                    <legend class="text-sm font-medium">"Membros"</legend>
                    <ul class="space-y-1 text-sm">
                        <For
                            each=move || members.get()
                            key=|member| member.email.clone()
                            children=move |member| {
                                let email = member.email.clone();
                                view! {
                                    <li class="flex items-center justify-between">
                                        <span>{format!("{} <{}> — {}", member.name, member.email, MemberRole::parse(&member.role).label())}</span>
                                        <button type="button" class="text-red-400" on:click=move |_| {
                                            let email = email.clone();
                                            members.update(|list| list.retain(|value| value.email != email));
                                        }>"Remover"</button>
                                    </li>
                                }
                            }
                        />
                    </ul>
                    <div class="grid gap-2 md:grid-cols-3">
                        <TextField id="member-name" label="Nome do membro" value=member_name on_input=Callback::new(move |v| member_name.set(v)) required=false/>
                        <TextField id="member-email" label="E-mail" value=member_email on_input=Callback::new(move |v| member_email.set(v)) input_type="email" required=false/>
                        <SelectField id="member-role" label="Papel" value=member_role options=member_role_options() on_change=Callback::new(move |v| member_role.set(v))/>
                    </div>
                    <button type="button" class="rounded-md border border-border px-3 py-1 text-sm" on:click=add_member>
                        "Adicionar membro"
                    </button>
                </fieldset>

                <button type="submit" disabled=move || submitting.get() class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50">
                    {move || if submitting.get() { "Salvando…" } else { "Criar equipe" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /teams/:id/edit
// ---------------------------------------------------------------------------

#[component]
pub fn TeamEditPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <TeamEditContent/>
        </RequireAuth>
    }
}

#[component]
fn TeamEditContent() -> impl IntoView {
    let ctx = expect_session_context();
    let params = use_params_map();
    let team = Resource::new(
        move || {
            (
                ctx.token().unwrap_or_default(),
                params.read().get("id").unwrap_or_default(),
            )
        },
        move |(token, id)| async move {
            if token.is_empty() || id.is_empty() {
                return Err(vec!["equipe não encontrada".to_string()]);
            }
            GetTeamUseCase::new(api())
                .execute(&token, &id)
                .await
                .map_err(errors_to_messages)
        },
    );

    view! {
        <Transition fallback=|| view! { <p>"Carregando…"</p> }>
            {move || match team.get() {
                None => view! { <p>"Carregando…"</p> }.into_any(),
                Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                Some(Ok(team)) => view! { <TeamEditForm team=team/> }.into_any(),
            }}
        </Transition>
    }
}

#[component]
fn TeamEditForm(team: Team) -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let id = team.id.clone();
    let name = RwSignal::new(team.name.clone());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);
    let members = team.members.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let token = ctx.token().unwrap_or_default();
        let id = id.clone();
        let name = name.get_untracked();
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            let result = UpdateTeamUseCase::new(api())
                .execute(&token, &id, &name)
                .await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/teams", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-2xl space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Editar equipe"</h1>
                <A href="/teams" attr:class="text-sm text-primary underline">"Voltar"</A>
            </div>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <TextField id="team-edit-name" label="Nome" value=name on_input=Callback::new(move |v| name.set(v))/>
                <button type="submit" disabled=move || submitting.get() class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50">
                    {move || if submitting.get() { "Salvando…" } else { "Salvar" }}
                </button>
            </form>

            <div>
                <h2 class="mb-2 text-lg font-semibold">"Membros"</h2>
                <ul class="divide-y divide-border rounded-md border border-border text-sm">
                    <For
                        each=move || members.clone()
                        key=|member| member.id.clone()
                        children=move |member| view! {
                            <li class="flex items-center justify-between p-3">
                                <span>{format!("{} <{}>", member.name, member.email)}</span>
                                <span>{member.role_enum().label()}</span>
                            </li>
                        }
                    />
                </ul>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /technologies
// ---------------------------------------------------------------------------

#[component]
pub fn TechnologiesPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <TechnologiesContent/>
        </RequireAuth>
    }
}

#[component]
fn TechnologiesContent() -> impl IntoView {
    let ctx = expect_session_context();
    let technologies = Resource::new(
        move || ctx.token().unwrap_or_default(),
        move |token| async move {
            if token.is_empty() {
                return Ok(Vec::<Technology>::new());
            }
            ListTechnologiesUseCase::new(api())
                .execute(&token)
                .await
                .map_err(errors_to_messages)
        },
    );
    let tag = RwSignal::new(String::new());
    let category = RwSignal::new(String::new());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());
        let form = TechnologyForm {
            tag: tag.get_untracked(),
            category: category.get_untracked(),
        };
        let token = ctx.token().unwrap_or_default();
        leptos::task::spawn_local(async move {
            let result = CreateTechnologyUseCase::new(api())
                .execute(&token, form)
                .await;
            submitting.set(false);
            match result {
                Ok(_) => {
                    tag.set(String::new());
                    category.set(String::new());
                    technologies.refetch();
                }
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="space-y-4">
            <h1 class="text-2xl font-bold">"Tecnologias"</h1>
            <ErrorList errors=errors/>
            <form class="grid gap-3 md:grid-cols-3 md:items-end" on:submit=on_submit>
                <TextField id="tech-tag" label="Tag" value=tag on_input=Callback::new(move |v| tag.set(v))/>
                <SelectField id="tech-category" label="Categoria" value=category options=tech_category_options(true) on_change=Callback::new(move |v| category.set(v))/>
                <button type="submit" disabled=move || submitting.get() class="rounded-md bg-primary px-4 py-2 text-sm text-white disabled:opacity-50">
                    {move || if submitting.get() { "Salvando…" } else { "Adicionar" }}
                </button>
            </form>

            <Transition fallback=|| view! { <p>"Carregando…"</p> }>
                {move || match technologies.get() {
                    None => view! { <p>"Carregando…"</p> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                    Some(Ok(list)) => view! {
                        <ul class="divide-y divide-border rounded-md border border-border text-sm">
                            <For
                                each=move || list.clone()
                                key=|technology| technology.id.clone()
                                children=move |technology| {
                                    let category_label = technology
                                        .category_enum()
                                        .map(|category| category.label())
                                        .unwrap_or("—");
                                    view! {
                                        <li class="flex items-center justify-between p-3">
                                            <span>{technology.tag}</span>
                                            <span class="text-muted-foreground">{category_label}</span>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    }.into_any(),
                }}
            </Transition>
        </div>
    }
}
