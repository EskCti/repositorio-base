//! Camada de domínio do BC-03 Identity no **cliente** (Leptos).
//!
//! Estes tipos são **DTO espelho** da API: espelham o contrato de apresentação
//! sem carregar a regra de negócio pesada (RN-001..RN-009 permanecem no backend).
//! Por isso não há validações/invariantes aqui — apenas normalização leve de
//! strings enums do contrato (`Role`, `UserStatus`) para uso de guards e UI.

pub mod api_error;
pub mod forms;
pub mod session;
pub mod user;

pub use api_error::ApiError;
pub use forms::{ChangePasswordForm, LoginForm, ProfileForm, UserForm};
pub use session::AuthSession;
pub use user::{Role, UserPage, UserStatus, UserSummary};
