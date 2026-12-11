//! BC-03 Identity — usuários, roles, hash de senha, JWT e RBAC.

mod events;
mod rbac;
mod user;

pub mod ports;
pub mod value_objects;

pub use events::{RoleChanged, UserRegistered};
pub use rbac::{Action, RbacPolicy};
pub use user::User;
pub use value_objects::{Email, PasswordHash, RawPassword, Role, UserId, UserName, UserStatus};
