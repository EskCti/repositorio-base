use std::env;

/// Configuração de autenticação derivada do ambiente.
///
/// O `JWT_SECRET` é **obrigatório** (sem default silencioso — RNF-006) e o
/// `JWT_TTL_MINUTES` tem default de 60 minutos.
#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_ttl_minutes: i64,
}

/// Configuração do módulo Gateway (EP-101).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewaySettings {
    pub mock_protheus_url: String,
    pub rate_limit_max: u32,
    pub rate_limit_window_seconds: u64,
    pub cache_ttl_seconds: u64,
}

impl Default for GatewaySettings {
    fn default() -> Self {
        Self {
            mock_protheus_url: "http://localhost:4001".to_string(),
            rate_limit_max: 60,
            rate_limit_window_seconds: 60,
            cache_ttl_seconds: 30,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,
    pub redis_url: Option<String>,
    pub jwt_secret: String,
    pub jwt_ttl_minutes: i64,
    pub gateway: GatewaySettings,
}

fn parse_env_u32(key: &str, default: u32) -> Result<u32, String> {
    match env::var(key) {
        Ok(raw) => raw
            .parse::<u32>()
            .map_err(|_| format!("{key} must be an integer")),
        Err(_) => Ok(default),
    }
}

fn parse_env_u64(key: &str, default: u64) -> Result<u64, String> {
    match env::var(key) {
        Ok(raw) => raw
            .parse::<u64>()
            .map_err(|_| format!("{key} must be an integer")),
        Err(_) => Ok(default),
    }
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required".to_string())?;

        let jwt_secret =
            env::var("JWT_SECRET").map_err(|_| "JWT_SECRET is required".to_string())?;
        if jwt_secret.trim().is_empty() {
            return Err("JWT_SECRET is required".to_string());
        }

        let jwt_ttl_minutes = match env::var("JWT_TTL_MINUTES") {
            Ok(raw) => raw
                .parse::<i64>()
                .map_err(|_| "JWT_TTL_MINUTES must be an integer".to_string())?,
            Err(_) => 60,
        };

        let mock_protheus_url = env::var("MOCK_PROTHEUS_URL")
            .ok()
            .map(|value| value.trim().trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| GatewaySettings::default().mock_protheus_url);
        let redis_url = env::var("REDIS_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let gateway = GatewaySettings {
            mock_protheus_url,
            rate_limit_max: parse_env_u32("GATEWAY_RATE_LIMIT_MAX", 60)?,
            rate_limit_window_seconds: parse_env_u64("GATEWAY_RATE_LIMIT_WINDOW_SECONDS", 60)?,
            cache_ttl_seconds: parse_env_u64("GATEWAY_CACHE_TTL_SECONDS", 30)?,
        };

        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:4000".into()),
            database_url,
            redis_url,
            jwt_secret,
            jwt_ttl_minutes,
            gateway,
        })
    }

    pub fn auth_config(&self) -> AuthConfig {
        AuthConfig {
            jwt_secret: self.jwt_secret.clone(),
            jwt_ttl_minutes: self.jwt_ttl_minutes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn restore(key: &str, value: Option<String>) {
        match value {
            Some(value) => env::set_var(key, value),
            None => env::remove_var(key),
        }
    }

    #[test]
    fn from_env_reads_required_values_and_defaults() {
        let keys = [
            "DATABASE_URL",
            "JWT_SECRET",
            "JWT_TTL_MINUTES",
            "BIND_ADDR",
            "REDIS_URL",
            "MOCK_PROTHEUS_URL",
            "GATEWAY_RATE_LIMIT_MAX",
            "GATEWAY_RATE_LIMIT_WINDOW_SECONDS",
            "GATEWAY_CACHE_TTL_SECONDS",
        ];
        let previous: Vec<(&str, Option<String>)> =
            keys.iter().map(|key| (*key, env::var(key).ok())).collect();

        env::set_var("DATABASE_URL", "postgres://u:p@localhost/db");
        env::set_var("JWT_SECRET", "top-secret");
        for key in &keys[2..] {
            env::remove_var(key);
        }

        let settings = Settings::from_env().expect("settings from env");
        assert_eq!(settings.bind_addr, "0.0.0.0:4000");
        assert_eq!(settings.database_url, "postgres://u:p@localhost/db");
        assert_eq!(settings.jwt_ttl_minutes, 60);
        assert!(settings.redis_url.is_none());
        assert_eq!(settings.gateway, GatewaySettings::default());
        assert_eq!(settings.auth_config().jwt_secret, "top-secret");
        assert_eq!(settings.auth_config().jwt_ttl_minutes, 60);

        env::set_var("JWT_TTL_MINUTES", "15");
        env::set_var("REDIS_URL", "redis://localhost:6379");
        env::set_var("MOCK_PROTHEUS_URL", "http://mock:4001/");
        env::set_var("GATEWAY_RATE_LIMIT_MAX", "10");
        env::set_var("GATEWAY_RATE_LIMIT_WINDOW_SECONDS", "30");
        env::set_var("GATEWAY_CACHE_TTL_SECONDS", "5");
        let settings = Settings::from_env().expect("settings with gateway envs");
        assert_eq!(settings.jwt_ttl_minutes, 15);
        assert_eq!(
            settings.redis_url.as_deref(),
            Some("redis://localhost:6379")
        );
        assert_eq!(settings.gateway.mock_protheus_url, "http://mock:4001");
        assert_eq!(settings.gateway.rate_limit_max, 10);
        assert_eq!(settings.gateway.rate_limit_window_seconds, 30);
        assert_eq!(settings.gateway.cache_ttl_seconds, 5);

        env::set_var("GATEWAY_RATE_LIMIT_MAX", "not-a-number");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "GATEWAY_RATE_LIMIT_MAX must be an integer"
        );
        env::set_var("GATEWAY_RATE_LIMIT_MAX", "10");
        env::set_var("GATEWAY_RATE_LIMIT_WINDOW_SECONDS", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "GATEWAY_RATE_LIMIT_WINDOW_SECONDS must be an integer"
        );
        env::set_var("GATEWAY_RATE_LIMIT_WINDOW_SECONDS", "30");
        env::set_var("GATEWAY_CACHE_TTL_SECONDS", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "GATEWAY_CACHE_TTL_SECONDS must be an integer"
        );
        env::set_var("GATEWAY_CACHE_TTL_SECONDS", "5");

        env::set_var("JWT_TTL_MINUTES", "not-a-number");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "JWT_TTL_MINUTES must be an integer"
        );

        env::remove_var("DATABASE_URL");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "DATABASE_URL is required"
        );

        env::set_var("DATABASE_URL", "postgres://u:p@localhost/db");
        env::set_var("JWT_SECRET", "   ");
        assert_eq!(Settings::from_env().unwrap_err(), "JWT_SECRET is required");

        env::remove_var("JWT_SECRET");
        assert_eq!(Settings::from_env().unwrap_err(), "JWT_SECRET is required");

        for (key, value) in previous {
            restore(key, value);
        }
    }
}
