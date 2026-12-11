//! Páginas de autenticação/perfil/usuários do web admin (Leptos SSR).
//!
//! As páginas apenas orquestram os use cases e renderizam estados de
//! loading/erro/sucesso. A regra de negócio (RN-001..RN-009) permanece no
//! backend; aqui preserve-se sempre a lista completa de erros (RN-008).

use std::sync::Arc;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;
use shared_kernel::DomainErrors;

use crate::features::identity::application::{
    AssignRoleUseCase, ChangePasswordUseCase, CreateUserUseCase, IAuthApi, IProfileApi, IUserApi,
    ListUsersUseCase, LoadProfileUseCase, LoginUseCase, LogoutUseCase, UpdateProfileUseCase,
};
use crate::features::identity::domain::{
    AuthSession, ChangePasswordForm, LoginForm, ProfileForm, Role, UserForm, UserPage, UserSummary,
};
use crate::features::identity::infrastructure::{HttpAuthApi, HttpProfileApi, HttpUserApi};
use crate::features::identity::presentation::components::{
    ErrorItems, ErrorList, SuccessNotice, TextField, UserTable,
};
use crate::features::identity::presentation::guards::{RequireAdmin, RequireAuth};
use crate::features::identity::presentation::session_context::expect_session_context;

fn auth_api() -> Arc<dyn IAuthApi> {
    Arc::new(HttpAuthApi::new())
}

fn user_api() -> Arc<dyn IUserApi> {
    Arc::new(HttpUserApi::new())
}

fn profile_api() -> Arc<dyn IProfileApi> {
    Arc::new(HttpProfileApi::new())
}

fn errors_to_messages(errors: DomainErrors) -> Vec<String> {
    errors
        .into_iter()
        .map(|error| error.message().to_string())
        .collect()
}

// ---------------------------------------------------------------------------
// /login
// ---------------------------------------------------------------------------

#[component]
pub fn LoginPage() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        submitting.set(true);
        errors.set(Vec::new());

        let form = LoginForm {
            email: email.get_untracked(),
            password: password.get_untracked(),
        };
        let use_case = LoginUseCase::new(auth_api());
        let navigate = navigate.clone();

        leptos::task::spawn_local(async move {
            let result = use_case.execute(form).await;
            submitting.set(false);
            match result {
                Ok(session) => {
                    let target = if session.role.is_admin() {
                        "/users"
                    } else {
                        "/"
                    };
                    ctx.set_session(session);
                    navigate(target, NavigateOptions::default());
                }
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-md space-y-4">
            <h1 class="text-2xl font-bold">"Entrar"</h1>

            <Show when=move || ctx.session.get().is_some()>
                <p class="rounded-md bg-muted/40 px-3 py-2 text-sm text-muted-foreground">
                    "Você já está autenticado. "
                    <a href="/profile" class="text-primary underline">"Ir para o perfil"</a>
                </p>
            </Show>

            <ErrorList errors=errors/>

            <form class="space-y-4" on:submit=on_submit>
                <TextField
                    id="login-email"
                    label="Email"
                    input_type="email"
                    autocomplete="username"
                    autofocus=true
                    value=email
                    on_input=Callback::new(move |value| email.set(value))
                />
                <TextField
                    id="login-password"
                    label="Senha"
                    input_type="password"
                    autocomplete="current-password"
                    value=password
                    on_input=Callback::new(move |value| password.set(value))
                />
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="w-full rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Entrando…" } else { "Entrar" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /logout
// ---------------------------------------------------------------------------

#[component]
pub fn LogoutPage() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();

    Effect::new(move |_| {
        let token = ctx.session.get_untracked().map(|session| session.token);
        let navigate = navigate.clone();
        leptos::task::spawn_local(async move {
            if let Some(token) = token {
                let use_case = LogoutUseCase::new(auth_api());
                let _ = use_case.execute(&token).await;
            }
            ctx.clear();
            navigate("/login", NavigateOptions::default());
        });
    });

    view! {
        <p class="text-muted-foreground" role="status">"Encerrando sessão…"</p>
    }
}

// ---------------------------------------------------------------------------
// /users
// ---------------------------------------------------------------------------

#[component]
pub fn UsersPage() -> impl IntoView {
    view! {
        <RequireAdmin>
            <UsersContent/>
        </RequireAdmin>
    }
}

#[component]
fn UsersContent() -> impl IntoView {
    let ctx = expect_session_context();
    let users = Resource::new(
        move || {
            ctx.session
                .get()
                .map(|session| session.token)
                .unwrap_or_default()
        },
        move |token| async move {
            if token.is_empty() {
                return Ok(UserPage {
                    items: Vec::new(),
                    page: 1,
                    per_page: 100,
                    total: 0,
                });
            }
            match ListUsersUseCase::new(user_api())
                .execute(&token, 1, 100)
                .await
            {
                Ok(page) => Ok(page),
                Err(error) => Err(errors_to_messages(error)),
            }
        },
    );

    view! {
        <div class="space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Usuários"</h1>
                <A
                    href="/users/new"
                    attr:class="rounded-md bg-primary px-4 py-2 text-sm text-white"
                >
                    "Novo usuário"
                </A>
            </div>

            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match users.get() {
                    None => {
                        view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any()
                    }
                    Some(Ok(page)) if page.items.is_empty() => {
                        view! {
                            <p class="text-muted-foreground">"Nenhum usuário encontrado."</p>
                        }
                        .into_any()
                    }
                    Some(Ok(page)) => view! { <UserTable users=page.items/> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                }}
            </Transition>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /users/new
// ---------------------------------------------------------------------------

#[component]
pub fn UserNewPage() -> impl IntoView {
    view! {
        <RequireAdmin>
            <UserNewContent/>
        </RequireAdmin>
    }
}

#[component]
fn UserNewContent() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let role = RwSignal::new(Role::Member.as_str().to_string());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let token = ctx.token().unwrap_or_default();
        submitting.set(true);
        errors.set(Vec::new());

        let form = UserForm {
            name: name.get_untracked(),
            email: email.get_untracked(),
            password: password.get_untracked(),
            role: role.get_untracked(),
        };
        let use_case = CreateUserUseCase::new(user_api());
        let navigate = navigate.clone();

        leptos::task::spawn_local(async move {
            let result = use_case.execute(&token, form).await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/users", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-lg space-y-4">
            <h1 class="text-2xl font-bold">"Novo usuário"</h1>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <TextField
                    id="user-name"
                    label="Nome"
                    autocomplete="name"
                    value=name
                    on_input=Callback::new(move |value| name.set(value))
                />
                <TextField
                    id="user-email"
                    label="Email"
                    input_type="email"
                    autocomplete="email"
                    value=email
                    on_input=Callback::new(move |value| email.set(value))
                />
                <TextField
                    id="user-password"
                    label="Senha"
                    input_type="password"
                    autocomplete="new-password"
                    value=password
                    on_input=Callback::new(move |value| password.set(value))
                />
                <div class="space-y-1">
                    <label for="user-role" class="block text-sm font-medium">"Papel"</label>
                    <select
                        id="user-role"
                        class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                        prop:value=move || role.get()
                        on:change=move |ev| role.set(event_target_value(&ev))
                    >
                        <option value="Member">"Membro"</option>
                        <option value="Admin">"Administrador"</option>
                    </select>
                </div>
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Criando…" } else { "Criar usuário" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /users/:id/role
// ---------------------------------------------------------------------------

#[component]
pub fn AssignRolePage() -> impl IntoView {
    view! {
        <RequireAdmin>
            <AssignRoleContent/>
        </RequireAdmin>
    }
}

#[component]
fn AssignRoleContent() -> impl IntoView {
    let ctx = expect_session_context();
    let navigate = use_navigate();
    let params = use_params_map();
    let user_id = move || params.with(|params| params.get("id")).unwrap_or_default();
    let role = RwSignal::new(Role::Member.as_str().to_string());
    let errors = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let token = ctx.token().unwrap_or_default();
        let target_id = user_id();
        submitting.set(true);
        errors.set(Vec::new());

        let parsed_role = Role::parse(&role.get_untracked());
        let use_case = AssignRoleUseCase::new(user_api());
        let navigate = navigate.clone();

        leptos::task::spawn_local(async move {
            let result = use_case.execute(&token, &target_id, parsed_role).await;
            submitting.set(false);
            match result {
                Ok(_) => navigate("/users", NavigateOptions::default()),
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-lg space-y-4">
            <h1 class="text-2xl font-bold">"Alterar papel"</h1>
            <p class="text-sm text-muted-foreground">
                "Usuário: " <code class="text-primary">{move || user_id()}</code>
            </p>
            <ErrorList errors=errors/>
            <form class="space-y-4" on:submit=on_submit>
                <div class="space-y-1">
                    <label for="assign-role" class="block text-sm font-medium">"Novo papel"</label>
                    <select
                        id="assign-role"
                        class="w-full rounded-md border border-border bg-muted/20 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
                        prop:value=move || role.get()
                        on:change=move |ev| role.set(event_target_value(&ev))
                    >
                        <option value="Member">"Membro"</option>
                        <option value="Admin">"Administrador"</option>
                    </select>
                </div>
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Salvando…" } else { "Salvar papel" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /profile
// ---------------------------------------------------------------------------

#[component]
pub fn ProfilePage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ProfileContent/>
        </RequireAuth>
    }
}

#[component]
fn ProfileContent() -> impl IntoView {
    let ctx = expect_session_context();
    let profile = Resource::new(
        move || {
            ctx.session
                .get()
                .map(|session| session.token)
                .unwrap_or_default()
        },
        move |token| async move {
            if token.is_empty() {
                return Err(vec!["Sessão expirada. Entre novamente.".to_string()]);
            }
            match LoadProfileUseCase::new(profile_api()).execute(&token).await {
                Ok(user) => Ok(user),
                Err(error) => Err(errors_to_messages(error)),
            }
        },
    );

    view! {
        <div class="mx-auto max-w-lg space-y-4">
            <div class="flex items-center justify-between">
                <h1 class="text-2xl font-bold">"Meu perfil"</h1>
                <A
                    href="/profile/password"
                    attr:class="rounded-md border border-border px-4 py-2 text-sm"
                >
                    "Trocar senha"
                </A>
            </div>
            <Transition fallback=|| view! { <p class="text-muted-foreground">"Carregando…"</p> }>
                {move || match profile.get() {
                    None => {
                        view! { <p class="text-muted-foreground">"Carregando…"</p> }.into_any()
                    }
                    Some(Ok(user)) => view! { <ProfileFormSection initial=user/> }.into_any(),
                    Some(Err(errors)) => view! { <ErrorItems errors=errors/> }.into_any(),
                }}
            </Transition>
        </div>
    }
}

#[component]
fn ProfileFormSection(initial: UserSummary) -> impl IntoView {
    let ctx = expect_session_context();
    let name = RwSignal::new(initial.name.clone());
    let email = RwSignal::new(initial.email.clone());
    let errors = RwSignal::new(Vec::<String>::new());
    let success = RwSignal::new(false);
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let token = ctx.token().unwrap_or_default();
        submitting.set(true);
        errors.set(Vec::new());
        success.set(false);

        let form = ProfileForm {
            name: name.get_untracked(),
            email: email.get_untracked(),
        };
        let use_case = UpdateProfileUseCase::new(profile_api());

        leptos::task::spawn_local(async move {
            let result = use_case.execute(&token, form).await;
            submitting.set(false);
            match result {
                Ok(updated) => {
                    ctx.set_session(AuthSession::new(
                        token,
                        updated.id,
                        updated.name,
                        updated.role,
                    ));
                    success.set(true);
                }
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="space-y-4">
            <ErrorList errors=errors/>
            <Show when=move || success.get()>
                <SuccessNotice message="Perfil atualizado com sucesso."/>
            </Show>
            <form class="space-y-4" on:submit=on_submit>
                <TextField
                    id="profile-name"
                    label="Nome"
                    autocomplete="name"
                    value=name
                    on_input=Callback::new(move |value| name.set(value))
                />
                <TextField
                    id="profile-email"
                    label="Email"
                    input_type="email"
                    autocomplete="email"
                    value=email
                    on_input=Callback::new(move |value| email.set(value))
                />
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Salvando…" } else { "Salvar" }}
                </button>
            </form>
        </div>
    }
}

// ---------------------------------------------------------------------------
// /profile/password
// ---------------------------------------------------------------------------

#[component]
pub fn ChangePasswordPage() -> impl IntoView {
    view! {
        <RequireAuth>
            <ChangePasswordContent/>
        </RequireAuth>
    }
}

#[component]
fn ChangePasswordContent() -> impl IntoView {
    let ctx = expect_session_context();
    let current = RwSignal::new(String::new());
    let new_password = RwSignal::new(String::new());
    let errors = RwSignal::new(Vec::<String>::new());
    let success = RwSignal::new(false);
    let submitting = RwSignal::new(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let token = ctx.token().unwrap_or_default();
        submitting.set(true);
        errors.set(Vec::new());
        success.set(false);

        let form = ChangePasswordForm {
            current_password: current.get_untracked(),
            new_password: new_password.get_untracked(),
        };
        let use_case = ChangePasswordUseCase::new(profile_api());

        leptos::task::spawn_local(async move {
            let result = use_case.execute(&token, form).await;
            submitting.set(false);
            match result {
                Ok(()) => {
                    current.set(String::new());
                    new_password.set(String::new());
                    success.set(true);
                }
                Err(error) => errors.set(errors_to_messages(error)),
            }
        });
    };

    view! {
        <div class="mx-auto max-w-lg space-y-4">
            <h1 class="text-2xl font-bold">"Trocar senha"</h1>
            <ErrorList errors=errors/>
            <Show when=move || success.get()>
                <SuccessNotice message="Senha alterada com sucesso."/>
            </Show>
            <form class="space-y-4" on:submit=on_submit>
                <TextField
                    id="current-password"
                    label="Senha atual"
                    input_type="password"
                    autocomplete="current-password"
                    value=current
                    on_input=Callback::new(move |value| current.set(value))
                />
                <TextField
                    id="new-password"
                    label="Nova senha"
                    input_type="password"
                    autocomplete="new-password"
                    value=new_password
                    on_input=Callback::new(move |value| new_password.set(value))
                />
                <button
                    type="submit"
                    disabled=move || submitting.get()
                    class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {move || if submitting.get() { "Salvando…" } else { "Salvar nova senha" }}
                </button>
            </form>
        </div>
    }
}
