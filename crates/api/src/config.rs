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

/// Configuração do módulo Bulk Process (EP-102).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkSettings {
    pub max_file_bytes: usize,
    pub max_rows: usize,
    pub worker_concurrency: usize,
    pub sync_processing: bool,
}

impl Default for BulkSettings {
    fn default() -> Self {
        Self {
            max_file_bytes: 10 * 1024 * 1024,
            max_rows: 100_000,
            worker_concurrency: 2,
            sync_processing: false,
        }
    }
}

impl BulkSettings {
    fn from_env() -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            max_file_bytes: parse_env_positive_usize(
                "BULK_MAX_FILE_BYTES",
                defaults.max_file_bytes,
            )?,
            max_rows: parse_env_positive_usize("BULK_MAX_ROWS", defaults.max_rows)?,
            worker_concurrency: parse_env_positive_usize(
                "BULK_WORKER_CONCURRENCY",
                defaults.worker_concurrency,
            )?,
            sync_processing: parse_env_bool("BULK_SYNC_PROCESSING", defaults.sync_processing)?,
        })
    }
}

/// Configuração do módulo Feature Flags (EP-103).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagsSettings {
    pub cache_ttl_seconds: u64,
}

impl Default for FlagsSettings {
    fn default() -> Self {
        Self {
            cache_ttl_seconds: 30,
        }
    }
}

impl FlagsSettings {
    fn from_env() -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            cache_ttl_seconds: parse_env_u64(
                "FLAGS_CACHE_TTL_SECONDS",
                defaults.cache_ttl_seconds,
            )?,
        })
    }
}

/// Formato dos logs locais (EP-105).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFormat {
    #[default]
    Text,
    Json,
}

/// Configuração transversal de observabilidade (EP-105).
#[derive(Debug, Clone, PartialEq)]
pub struct ObservabilitySettings {
    pub log_format: LogFormat,
    pub latency_buckets: Vec<f64>,
    pub otel_sample_ratio: f64,
    pub otel_endpoint: Option<String>,
    pub service_name: String,
}

impl Default for ObservabilitySettings {
    fn default() -> Self {
        Self {
            log_format: LogFormat::Text,
            latency_buckets: vec![
                0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
            ],
            otel_sample_ratio: 1.0,
            otel_endpoint: None,
            service_name: "portfolio-api".to_string(),
        }
    }
}

impl ObservabilitySettings {
    pub fn from_env() -> Result<Self, String> {
        let defaults = Self::default();

        let log_format = match env::var("LOG_FORMAT") {
            Ok(raw) => match raw.trim().to_ascii_lowercase().as_str() {
                "text" => LogFormat::Text,
                "json" => LogFormat::Json,
                _ => return Err("LOG_FORMAT must be text or json".to_string()),
            },
            Err(_) => defaults.log_format,
        };

        let latency_buckets = match env::var("METRICS_LATENCY_BUCKETS") {
            Ok(raw) => parse_latency_buckets(&raw)?,
            Err(_) => defaults.latency_buckets,
        };

        let otel_sample_ratio = match env::var("OTEL_SAMPLE_RATIO") {
            Ok(raw) => {
                let value = raw
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| "OTEL_SAMPLE_RATIO must be a number".to_string())?;
                if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                    return Err("OTEL_SAMPLE_RATIO must be between 0 and 1".to_string());
                }
                value
            }
            Err(_) => defaults.otel_sample_ratio,
        };

        let otel_endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        let service_name = env::var("OTEL_SERVICE_NAME")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or(defaults.service_name);

        Ok(Self {
            log_format,
            latency_buckets,
            otel_sample_ratio,
            otel_endpoint,
            service_name,
        })
    }
}

fn parse_latency_buckets(raw: &str) -> Result<Vec<f64>, String> {
    let mut buckets = Vec::new();
    for part in raw.split(',') {
        let trimmed = part.trim();
        let value = trimmed.parse::<f64>().map_err(|_| {
            "METRICS_LATENCY_BUCKETS must be a comma-separated list of numbers".to_string()
        })?;
        if !value.is_finite() || value <= 0.0 {
            return Err("METRICS_LATENCY_BUCKETS must contain positive finite numbers".to_string());
        }
        if let Some(previous) = buckets.last() {
            if value <= *previous {
                return Err("METRICS_LATENCY_BUCKETS must be strictly increasing".to_string());
            }
        }
        buckets.push(value);
    }
    if buckets.is_empty() {
        return Err("METRICS_LATENCY_BUCKETS must contain positive finite numbers".to_string());
    }
    Ok(buckets)
}

/// Configuração do BC-04 `ml-pricing` (EP-107).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricingSettings {
    pub import_max_bytes: usize,
    pub import_max_rows: usize,
}

impl Default for PricingSettings {
    fn default() -> Self {
        Self {
            import_max_bytes: 2 * 1024 * 1024,
            import_max_rows: 10_000,
        }
    }
}

impl PricingSettings {
    fn from_env() -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            import_max_bytes: parse_env_positive_usize(
                "PRICING_IMPORT_MAX_BYTES",
                defaults.import_max_bytes,
            )?,
            import_max_rows: parse_env_positive_usize(
                "PRICING_IMPORT_MAX_ROWS",
                defaults.import_max_rows,
            )?,
        })
    }
}

/// Configuração do módulo PDF (EP-104).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfSettings {
    pub max_sections: usize,
    pub max_rows: usize,
    pub chunk_bytes: usize,
}

impl Default for PdfSettings {
    fn default() -> Self {
        Self {
            max_sections: 50,
            max_rows: 1000,
            chunk_bytes: 8192,
        }
    }
}

impl PdfSettings {
    fn from_env() -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            max_sections: parse_env_positive_usize("PDF_MAX_SECTIONS", defaults.max_sections)?,
            max_rows: parse_env_positive_usize("PDF_MAX_ROWS", defaults.max_rows)?,
            chunk_bytes: parse_env_positive_usize("PDF_CHUNK_BYTES", defaults.chunk_bytes)?,
        })
    }
}

/// Configuração do BC-02 Showcase (EP-108).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseSettings {
    pub media_max_items: usize,
    pub media_max_url_len: usize,
}

impl Default for ShowcaseSettings {
    fn default() -> Self {
        Self {
            media_max_items: 8,
            media_max_url_len: 2048,
        }
    }
}

impl ShowcaseSettings {
    fn from_env() -> Result<Self, String> {
        let defaults = Self::default();
        Ok(Self {
            media_max_items: parse_env_positive_usize(
                "SHOWCASE_MEDIA_MAX_ITEMS",
                defaults.media_max_items,
            )?,
            media_max_url_len: parse_env_positive_usize(
                "SHOWCASE_MEDIA_MAX_URL_LEN",
                defaults.media_max_url_len,
            )?,
        })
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
    pub bulk: BulkSettings,
    pub flags: FlagsSettings,
    pub pdf: PdfSettings,
    pub pricing: PricingSettings,
    pub showcase: ShowcaseSettings,
    pub observability: ObservabilitySettings,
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

fn parse_env_positive_usize(key: &str, default: usize) -> Result<usize, String> {
    match env::var(key) {
        Ok(raw) => {
            let value = raw
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("{key} must be an integer"))?;
            if value == 0 {
                return Err(format!("{key} must be greater than zero"));
            }
            Ok(value)
        }
        Err(_) => Ok(default),
    }
}

fn parse_env_bool(key: &str, default: bool) -> Result<bool, String> {
    match env::var(key) {
        Ok(raw) => match raw.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(format!("{key} must be a boolean")),
        },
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

        let bulk = BulkSettings::from_env()?;
        let flags = FlagsSettings::from_env()?;
        let pdf = PdfSettings::from_env()?;
        let pricing = PricingSettings::from_env()?;
        let showcase = ShowcaseSettings::from_env()?;
        let observability = ObservabilitySettings::from_env()?;

        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:4000".into()),
            database_url,
            redis_url,
            jwt_secret,
            jwt_ttl_minutes,
            gateway,
            bulk,
            flags,
            pdf,
            pricing,
            showcase,
            observability,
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
    use std::sync::Mutex;

    use super::*;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn restore(key: &str, value: Option<String>) {
        match value {
            Some(value) => env::set_var(key, value),
            None => env::remove_var(key),
        }
    }

    #[test]
    fn from_env_reads_required_values_and_defaults() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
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
            "BULK_MAX_FILE_BYTES",
            "BULK_MAX_ROWS",
            "BULK_WORKER_CONCURRENCY",
            "BULK_SYNC_PROCESSING",
            "FLAGS_CACHE_TTL_SECONDS",
            "PDF_MAX_SECTIONS",
            "PDF_MAX_ROWS",
            "PDF_CHUNK_BYTES",
            "SHOWCASE_MEDIA_MAX_ITEMS",
            "SHOWCASE_MEDIA_MAX_URL_LEN",
            "LOG_FORMAT",
            "METRICS_LATENCY_BUCKETS",
            "OTEL_SAMPLE_RATIO",
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "OTEL_SERVICE_NAME",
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
        assert_eq!(settings.bulk, BulkSettings::default());
        assert_eq!(settings.flags, FlagsSettings::default());
        assert_eq!(settings.pdf, PdfSettings::default());
        assert_eq!(settings.showcase, ShowcaseSettings::default());
        assert_eq!(settings.observability, ObservabilitySettings::default());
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

        env::set_var("BULK_MAX_FILE_BYTES", "2048");
        env::set_var("BULK_MAX_ROWS", "500");
        env::set_var("BULK_WORKER_CONCURRENCY", "4");
        env::set_var("BULK_SYNC_PROCESSING", "true");
        let settings = Settings::from_env().expect("settings with bulk envs");
        assert_eq!(settings.bulk.max_file_bytes, 2048);
        assert_eq!(settings.bulk.max_rows, 500);
        assert_eq!(settings.bulk.worker_concurrency, 4);
        assert!(settings.bulk.sync_processing);

        env::set_var("BULK_SYNC_PROCESSING", "0");
        assert!(!Settings::from_env().unwrap().bulk.sync_processing);
        env::set_var("BULK_SYNC_PROCESSING", "maybe");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "BULK_SYNC_PROCESSING must be a boolean"
        );
        env::set_var("BULK_SYNC_PROCESSING", "false");
        env::set_var("BULK_MAX_FILE_BYTES", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "BULK_MAX_FILE_BYTES must be an integer"
        );
        env::set_var("BULK_MAX_FILE_BYTES", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "BULK_MAX_FILE_BYTES must be greater than zero"
        );
        env::set_var("BULK_MAX_FILE_BYTES", "2048");
        env::set_var("BULK_MAX_ROWS", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "BULK_MAX_ROWS must be greater than zero"
        );
        env::set_var("BULK_MAX_ROWS", "500");
        env::set_var("BULK_WORKER_CONCURRENCY", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "BULK_WORKER_CONCURRENCY must be greater than zero"
        );
        env::set_var("BULK_WORKER_CONCURRENCY", "4");
        env::set_var("BULK_MAX_ROWS", "bad");
        env::set_var("BULK_WORKER_CONCURRENCY", "bad");
        env::set_var("BULK_MAX_FILE_BYTES", "2048");
        env::set_var("BULK_MAX_ROWS", "500");
        env::set_var("BULK_WORKER_CONCURRENCY", "4");

        env::set_var("FLAGS_CACHE_TTL_SECONDS", "0");
        assert_eq!(Settings::from_env().unwrap().flags.cache_ttl_seconds, 0);
        env::set_var("FLAGS_CACHE_TTL_SECONDS", "45");
        assert_eq!(Settings::from_env().unwrap().flags.cache_ttl_seconds, 45);
        env::set_var("FLAGS_CACHE_TTL_SECONDS", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "FLAGS_CACHE_TTL_SECONDS must be an integer"
        );
        env::set_var("FLAGS_CACHE_TTL_SECONDS", "45");

        env::set_var("PDF_MAX_SECTIONS", "10");
        env::set_var("PDF_MAX_ROWS", "100");
        env::set_var("PDF_CHUNK_BYTES", "4096");
        let settings = Settings::from_env().expect("settings with pdf envs");
        assert_eq!(settings.pdf.max_sections, 10);
        assert_eq!(settings.pdf.max_rows, 100);
        assert_eq!(settings.pdf.chunk_bytes, 4096);
        env::set_var("PDF_MAX_SECTIONS", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "PDF_MAX_SECTIONS must be greater than zero"
        );
        env::set_var("PDF_MAX_SECTIONS", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "PDF_MAX_SECTIONS must be an integer"
        );
        env::set_var("PDF_MAX_SECTIONS", "10");
        env::set_var("PDF_MAX_ROWS", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "PDF_MAX_ROWS must be greater than zero"
        );
        env::set_var("PDF_MAX_ROWS", "100");
        env::set_var("PDF_CHUNK_BYTES", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "PDF_CHUNK_BYTES must be greater than zero"
        );
        env::set_var("PDF_CHUNK_BYTES", "4096");

        env::set_var("SHOWCASE_MEDIA_MAX_ITEMS", "12");
        env::set_var("SHOWCASE_MEDIA_MAX_URL_LEN", "4096");
        let settings = Settings::from_env().expect("settings with showcase envs");
        assert_eq!(settings.showcase.media_max_items, 12);
        assert_eq!(settings.showcase.media_max_url_len, 4096);
        env::set_var("SHOWCASE_MEDIA_MAX_ITEMS", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "SHOWCASE_MEDIA_MAX_ITEMS must be greater than zero"
        );
        env::set_var("SHOWCASE_MEDIA_MAX_ITEMS", "bad");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "SHOWCASE_MEDIA_MAX_ITEMS must be an integer"
        );
        env::set_var("SHOWCASE_MEDIA_MAX_ITEMS", "12");
        env::set_var("SHOWCASE_MEDIA_MAX_URL_LEN", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "SHOWCASE_MEDIA_MAX_URL_LEN must be greater than zero"
        );
        env::set_var("SHOWCASE_MEDIA_MAX_URL_LEN", "4096");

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

    #[test]
    fn observability_settings_defaults_and_custom_values() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let keys = [
            "DATABASE_URL",
            "JWT_SECRET",
            "LOG_FORMAT",
            "METRICS_LATENCY_BUCKETS",
            "OTEL_SAMPLE_RATIO",
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "OTEL_SERVICE_NAME",
        ];
        let previous: Vec<(&str, Option<String>)> =
            keys.iter().map(|key| (*key, env::var(key).ok())).collect();
        env::set_var("DATABASE_URL", "postgres://u:p@localhost/db");
        env::set_var("JWT_SECRET", "top-secret");
        for key in &keys[2..] {
            env::remove_var(key);
        }

        let defaults = ObservabilitySettings::from_env().expect("defaults");
        assert_eq!(defaults, ObservabilitySettings::default());
        assert_eq!(defaults.log_format, LogFormat::Text);
        assert_eq!(defaults.latency_buckets.len(), 11);
        assert_eq!(defaults.otel_sample_ratio, 1.0);
        assert!(defaults.otel_endpoint.is_none());
        assert_eq!(defaults.service_name, "portfolio-api");

        env::set_var("LOG_FORMAT", " JSON ");
        env::set_var("METRICS_LATENCY_BUCKETS", "0.05, 0.2, 1.5");
        env::set_var("OTEL_SAMPLE_RATIO", "0.25");
        env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "  http://collector:4318  ");
        env::set_var("OTEL_SERVICE_NAME", " portfolio-api-homolog ");
        let custom = ObservabilitySettings::from_env().expect("custom");
        assert_eq!(custom.log_format, LogFormat::Json);
        assert_eq!(custom.latency_buckets, vec![0.05, 0.2, 1.5]);
        assert_eq!(custom.otel_sample_ratio, 0.25);
        assert_eq!(
            custom.otel_endpoint.as_deref(),
            Some("http://collector:4318")
        );
        assert_eq!(custom.service_name, "portfolio-api-homolog");

        env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "   ");
        env::set_var("OTEL_SERVICE_NAME", "   ");
        let blank = ObservabilitySettings::from_env().expect("blank optional");
        assert!(blank.otel_endpoint.is_none());
        assert_eq!(blank.service_name, "portfolio-api");

        env::set_var("LOG_FORMAT", "xml");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "LOG_FORMAT must be text or json"
        );
        env::set_var("LOG_FORMAT", "text");

        env::set_var("METRICS_LATENCY_BUCKETS", "0.1,abc");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must be a comma-separated list of numbers"
        );
        env::set_var("METRICS_LATENCY_BUCKETS", "0.1,0");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must contain positive finite numbers"
        );
        env::set_var("METRICS_LATENCY_BUCKETS", "0.1,-1");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must contain positive finite numbers"
        );
        env::set_var("METRICS_LATENCY_BUCKETS", "0.5,0.1");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must be strictly increasing"
        );
        env::set_var("METRICS_LATENCY_BUCKETS", "0.1,0.1");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must be strictly increasing"
        );
        env::set_var("METRICS_LATENCY_BUCKETS", "");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "METRICS_LATENCY_BUCKETS must be a comma-separated list of numbers"
        );
        env::remove_var("METRICS_LATENCY_BUCKETS");

        env::set_var("OTEL_SAMPLE_RATIO", "abc");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "OTEL_SAMPLE_RATIO must be a number"
        );
        env::set_var("OTEL_SAMPLE_RATIO", "1.1");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "OTEL_SAMPLE_RATIO must be between 0 and 1"
        );
        env::set_var("OTEL_SAMPLE_RATIO", "-0.1");
        assert_eq!(
            ObservabilitySettings::from_env().unwrap_err(),
            "OTEL_SAMPLE_RATIO must be between 0 and 1"
        );
        env::set_var("OTEL_SAMPLE_RATIO", "0");
        assert_eq!(
            ObservabilitySettings::from_env()
                .expect("zero ratio")
                .otel_sample_ratio,
            0.0
        );

        for (key, value) in previous {
            restore(key, value);
        }
    }
    #[test]
    fn showcase_settings_defaults_and_validation() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
        let keys = [
            "DATABASE_URL",
            "JWT_SECRET",
            "SHOWCASE_MEDIA_MAX_ITEMS",
            "SHOWCASE_MEDIA_MAX_URL_LEN",
        ];
        let previous: Vec<(&str, Option<String>)> =
            keys.iter().map(|key| (*key, env::var(key).ok())).collect();
        env::set_var("DATABASE_URL", "postgres://u:p@localhost/db");
        env::set_var("JWT_SECRET", "top-secret");
        env::remove_var("SHOWCASE_MEDIA_MAX_ITEMS");
        env::remove_var("SHOWCASE_MEDIA_MAX_URL_LEN");

        let settings = Settings::from_env().unwrap();
        assert_eq!(settings.showcase.media_max_items, 8);
        assert_eq!(settings.showcase.media_max_url_len, 2048);

        env::set_var("SHOWCASE_MEDIA_MAX_ITEMS", "3");
        env::set_var("SHOWCASE_MEDIA_MAX_URL_LEN", "512");
        let settings = Settings::from_env().unwrap();
        assert_eq!(settings.showcase.media_max_items, 3);
        assert_eq!(settings.showcase.media_max_url_len, 512);

        env::set_var("SHOWCASE_MEDIA_MAX_URL_LEN", "0");
        assert_eq!(
            Settings::from_env().unwrap_err(),
            "SHOWCASE_MEDIA_MAX_URL_LEN must be greater than zero"
        );

        for (key, value) in previous {
            restore(key, value);
        }
    }
}
