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

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_ttl_minutes: i64,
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

        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:4000".into()),
            database_url,
            jwt_secret,
            jwt_ttl_minutes,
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
        let prev_db = env::var("DATABASE_URL").ok();
        let prev_secret = env::var("JWT_SECRET").ok();
        let prev_ttl = env::var("JWT_TTL_MINUTES").ok();
        let prev_bind = env::var("BIND_ADDR").ok();

        env::set_var("DATABASE_URL", "postgres://u:p@localhost/db");
        env::set_var("JWT_SECRET", "top-secret");
        env::remove_var("JWT_TTL_MINUTES");
        env::remove_var("BIND_ADDR");

        let settings = Settings::from_env().expect("settings from env");
        assert_eq!(settings.bind_addr, "0.0.0.0:4000");
        assert_eq!(settings.database_url, "postgres://u:p@localhost/db");
        assert_eq!(settings.jwt_ttl_minutes, 60);
        assert_eq!(settings.auth_config().jwt_secret, "top-secret");
        assert_eq!(settings.auth_config().jwt_ttl_minutes, 60);

        env::set_var("JWT_TTL_MINUTES", "15");
        let settings = Settings::from_env().expect("settings with ttl");
        assert_eq!(settings.jwt_ttl_minutes, 15);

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

        restore("DATABASE_URL", prev_db);
        restore("JWT_SECRET", prev_secret);
        restore("JWT_TTL_MINUTES", prev_ttl);
        restore("BIND_ADDR", prev_bind);
    }
}
