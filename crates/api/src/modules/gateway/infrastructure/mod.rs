//! Infraestrutura do Gateway (ACL HTTP + stores Redis/in-memory).

pub mod http_protheus_adapter;
pub mod in_memory_store;
pub mod redis_store;

pub use http_protheus_adapter::HttpProtheusAdapter;
pub use in_memory_store::InMemoryGatewayStore;
pub use redis_store::RedisGatewayStore;
