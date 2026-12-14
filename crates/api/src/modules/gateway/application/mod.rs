//! Camada de aplicação do Gateway (DTOs, políticas e use cases).

pub mod dto;
pub mod policy;
pub mod use_cases;

pub use dto::{
    CustomerOutDTO, CustomersPageOutDTO, OrderItemOutDTO, OrderOutDTO, OrdersPageOutDTO,
};
pub use policy::{cache_key, current_unix_seconds, rate_limit_key, retry_after_seconds};
pub use use_cases::{
    is_rate_limit_exceeded, is_rate_limiter_unavailable, is_upstream_unavailable, message_list,
    GetProtheusCustomersUseCase, GetProtheusOrdersUseCase, QueryOutcome,
};
