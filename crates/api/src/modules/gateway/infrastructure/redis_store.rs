use async_trait::async_trait;
use redis::AsyncCommands;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::gateway::domain::ports::{GatewayCachePort, GatewayRateLimitPort};

/// Adapter Redis para cache (GET/SETEX) e rate limit (INCR/EXPIRE).
#[derive(Clone)]
pub struct RedisGatewayStore {
    client: redis::Client,
}

impl RedisGatewayStore {
    pub fn new(url: &str) -> Result<Self, redis::RedisError> {
        Ok(Self {
            client: redis::Client::open(url)?,
        })
    }

    async fn connection(&self) -> Result<redis::aio::MultiplexedConnection, redis::RedisError> {
        self.client.get_multiplexed_async_connection().await
    }
}

fn redis_error(error: redis::RedisError) -> DomainErrors {
    tracing::error!(%error, "gateway redis error");
    DomainErrors::single("redis error")
}

#[async_trait]
impl GatewayCachePort for RedisGatewayStore {
    async fn get(&self, key: &str) -> DomainResult<Option<String>> {
        let mut conn = self.connection().await.map_err(redis_error)?;
        redis::cmd("GET")
            .arg(key)
            .query_async::<Option<String>>(&mut conn)
            .await
            .map_err(redis_error)
    }

    async fn set(&self, key: &str, value: &str, ttl_seconds: u64) -> DomainResult<()> {
        let mut conn = self.connection().await.map_err(redis_error)?;
        redis::cmd("SETEX")
            .arg(key)
            .arg(ttl_seconds)
            .arg(value)
            .query_async::<()>(&mut conn)
            .await
            .map_err(redis_error)
    }
}

#[async_trait]
impl GatewayRateLimitPort for RedisGatewayStore {
    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32> {
        let mut conn = self.connection().await.map_err(redis_error)?;
        let count: u32 = conn.incr(key, 1).await.map_err(redis_error)?;
        if count == 1 {
            let _: bool = conn
                .expire(key, window_seconds as i64)
                .await
                .map_err(redis_error)?;
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_invalid_url() {
        assert!(RedisGatewayStore::new("not-a-redis-url").is_err());
    }
}
