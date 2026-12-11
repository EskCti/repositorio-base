//! Camada de aplicação do Identity no cliente.
//!
//! Use cases puros (sem `leptos::*`) que orquestram as portas HTTP e retornam
//! `shared_kernel::DomainResult<T>` — o mesmo contrato do backend (RN-008).

pub mod ports;
pub mod use_cases;

pub use ports::{IAuthApi, IProfileApi, IUserApi};
pub use use_cases::{
    AssignRoleUseCase, ChangePasswordUseCase, CreateUserUseCase, ListUsersUseCase,
    LoadProfileUseCase, LoginUseCase, LogoutUseCase, UpdateProfileUseCase,
};
