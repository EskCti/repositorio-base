use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;

use crate::modules::identity::application::assign_role::AssignRoleUseCase;
use crate::modules::identity::application::change_password::ChangePasswordUseCase;
use crate::modules::identity::application::create_user::CreateUserUseCase;
use crate::modules::identity::application::dto::{
    AssignRoleInDTO, AuthTokenOutDTO, ChangePasswordInDTO, CreateUserInDTO, LoginInDTO,
    RegisterInDTO, UpdateProfileInDTO, UserOutDTO, UserPageOutDTO,
};
use crate::modules::identity::application::login::LoginUseCase;
use crate::modules::identity::application::queries::{
    require_profile, GetProfileQuery, ListUsersQuery,
};
use crate::modules::identity::application::register_user::RegisterUserUseCase;
use crate::modules::identity::application::update_profile::UpdateProfileUseCase;
use crate::modules::identity::domain::ports::{PasswordHasher, TokenIssuer, UserRepository};
use crate::modules::identity::domain::{Action, RbacPolicy};
use crate::modules::identity::infrastructure::{Argon2Hasher, JwtTokenIssuer, UserSqlxRepository};
use crate::AppState;

use super::auth_extractor::AuthUser;
use super::error::{ApiError, ErrorResponse};

fn repository(state: &AppState) -> Arc<dyn UserRepository> {
    Arc::new(UserSqlxRepository::new(state.db.clone()))
}

fn hasher() -> Arc<dyn PasswordHasher> {
    Arc::new(Argon2Hasher)
}

fn token_issuer(state: &AppState) -> Arc<dyn TokenIssuer> {
    Arc::new(JwtTokenIssuer::new(
        state.auth.jwt_secret.clone(),
        state.auth.jwt_ttl_minutes,
    ))
}

#[derive(Debug, Deserialize)]
pub struct ListUsersQueryParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    tag = "identity",
    request_body = RegisterInDTO,
    responses(
        (status = 201, description = "Usuário registrado", body = UserOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterInDTO>,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    let use_case = RegisterUserUseCase::new(repository(&state), hasher());
    let output = use_case.execute(input).await.map_err(ApiError::from)?;
    Ok((StatusCode::CREATED, Json(output)))
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "identity",
    request_body = LoginInDTO,
    responses(
        (status = 200, description = "Token emitido", body = AuthTokenOutDTO),
        (status = 401, description = "Credenciais inválidas", body = ErrorResponse),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInDTO>,
) -> Result<(StatusCode, Json<AuthTokenOutDTO>), ApiError> {
    let use_case = LoginUseCase::new(repository(&state), hasher(), token_issuer(&state));
    match use_case.execute(input).await {
        Ok(token) => Ok((StatusCode::OK, Json(token))),
        Err(_) => Err(ApiError::Unauthorized(vec!["invalid credentials".into()])),
    }
}

#[utoipa::path(
    post,
    path = "/api/auth/logout",
    tag = "identity",
    responses((status = 204, description = "Sessão encerrada (stateless)"))
)]
pub async fn logout() -> StatusCode {
    StatusCode::NO_CONTENT
}

#[utoipa::path(
    get,
    path = "/api/me",
    tag = "identity",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Perfil do usuário", body = UserOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 404, description = "Usuário não encontrado", body = ErrorResponse),
    )
)]
pub async fn get_profile(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    let query = GetProfileQuery::new(repository(&state));
    let profile = query
        .execute(auth.claims.sub)
        .await
        .map_err(ApiError::from)?;
    match require_profile(profile) {
        Ok(output) => Ok((StatusCode::OK, Json(output))),
        Err(errors) => Err(ApiError::NotFound(vec![errors.as_slice()[0]
            .message()
            .to_string()])),
    }
}

#[utoipa::path(
    put,
    path = "/api/me",
    tag = "identity",
    security(("bearer_auth" = [])),
    request_body = UpdateProfileInDTO,
    responses(
        (status = 200, description = "Perfil atualizado", body = UserOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    )
)]
pub async fn update_profile(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(input): Json<UpdateProfileInDTO>,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    let use_case = UpdateProfileUseCase::new(repository(&state));
    let output = use_case
        .execute(auth.claims.sub, auth.claims.role, input)
        .await
        .map_err(ApiError::from)?;
    Ok((StatusCode::OK, Json(output)))
}

#[utoipa::path(
    put,
    path = "/api/me/password",
    tag = "identity",
    security(("bearer_auth" = [])),
    request_body = ChangePasswordInDTO,
    responses(
        (status = 200, description = "Senha alterada", body = UserOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
    )
)]
pub async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(input): Json<ChangePasswordInDTO>,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    let use_case = ChangePasswordUseCase::new(repository(&state), hasher());
    let output = use_case
        .execute(auth.claims.sub, auth.claims.role, input)
        .await
        .map_err(ApiError::from)?;
    Ok((StatusCode::OK, Json(output)))
}

#[utoipa::path(
    get,
    path = "/api/users",
    tag = "identity",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Lista paginada de usuários", body = UserPageOutDTO),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Acesso negado", body = ErrorResponse),
    )
)]
pub async fn list_users(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(params): Query<ListUsersQueryParams>,
) -> Result<(StatusCode, Json<UserPageOutDTO>), ApiError> {
    if !RbacPolicy::can(auth.claims.role, Action::ListUsers) {
        return Err(ApiError::Forbidden(vec!["forbidden".into()]));
    }

    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
    let query = ListUsersQuery::new(repository(&state));
    let result = query
        .execute(auth.claims.role, page, per_page)
        .await
        .map_err(ApiError::from)?;
    Ok((StatusCode::OK, Json(UserPageOutDTO::from_page(result))))
}

#[utoipa::path(
    post,
    path = "/api/users",
    tag = "identity",
    security(("bearer_auth" = [])),
    request_body = CreateUserInDTO,
    responses(
        (status = 201, description = "Usuário criado", body = UserOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Acesso negado", body = ErrorResponse),
    )
)]
pub async fn create_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(input): Json<CreateUserInDTO>,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    if !RbacPolicy::can(auth.claims.role, Action::CreateUser) {
        return Err(ApiError::Forbidden(vec!["forbidden".into()]));
    }

    let use_case = CreateUserUseCase::new(repository(&state), hasher());
    let output = use_case
        .execute(auth.claims.role, input)
        .await
        .map_err(ApiError::from)?;
    Ok((StatusCode::CREATED, Json(output)))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}/role",
    tag = "identity",
    security(("bearer_auth" = [])),
    request_body = AssignRoleInDTO,
    responses(
        (status = 200, description = "Papel atualizado", body = UserOutDTO),
        (status = 400, description = "Erro de validação", body = ErrorResponse),
        (status = 401, description = "Não autenticado", body = ErrorResponse),
        (status = 403, description = "Acesso negado", body = ErrorResponse),
    )
)]
pub async fn assign_role(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AssignRoleInDTO>,
) -> Result<(StatusCode, Json<UserOutDTO>), ApiError> {
    if !RbacPolicy::can(auth.claims.role, Action::AssignRole) {
        return Err(ApiError::Forbidden(vec!["forbidden".into()]));
    }

    let use_case = AssignRoleUseCase::new(repository(&state));
    let output = use_case
        .execute(auth.claims.role, id, input)
        .await
        .map_err(ApiError::from)?;
    Ok((StatusCode::OK, Json(output)))
}
