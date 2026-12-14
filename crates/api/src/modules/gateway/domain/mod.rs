//! Domínio do Gateway R1 (modelos internos estáveis + portas).

mod models;

pub mod ports;

pub use models::{Customer, CustomersPage, Order, OrderItem, OrdersPage};
