//! Formulários espelho (DTO) usados pela UI.
//!
//! São apenas contêineres de valores digitados; nenhuma validação é feita aqui
//! — o backend é a fonte de verdade e devolve `{ "errors": [...] }` (RN-008).

/// `POST /api/auth/login`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

/// `POST /api/users` (admin cria com papel explícito).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserForm {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: String,
}

/// `PUT /api/me`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileForm {
    pub name: String,
    pub email: String,
}

/// `PUT /api/me/password`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangePasswordForm {
    pub current_password: String,
    pub new_password: String,
}
