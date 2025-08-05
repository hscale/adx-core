//! Configuration module for ADX CORE Authentication Service
//!
//! This module handles all configuration aspects including:
//! - Environment-based configuration loading
//! - JWT settings
//! - Database configuration
//! - Redis configuration
//! - Temporal configuration
//! - Security settings
//! - Rate limiting configuration
//! - Third-party service configurations

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::time::Duration;

pub mod database;
pub mod jwt;
pub mod security;
pub mod sso;
pub mod temporal;

use database::DatabaseConfig;
use jwt::JwtConfig;
use security::SecurityConfig;
use sso::SsoConfig;
use temporal::TemporalConfig;

/// Main configuration structure for the authentication service
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Service configuration
    pub service: ServiceConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Redis configuration
    pub redis: RedisConfig,

    /// Temporal configuration
    pub temporal: TemporalConfig,

    /// JWT configuration
    pub jwt: JwtConfig,

    /// Security configuration
    pub security: SecurityConfig,

    /// SSO configuration
    pub sso: SsoConfig,

    /// Rate limiting configuration
    pub rate_limiting: RateLimitingConfig,

    /// Email configuration
    pub email: EmailConfig,

    /// SMS configuration
    pub sms: SmsConfig,

    /// Monitoring configuration
    pub monitoring: MonitoringConfig,
}

/// Service-level configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServiceConfig {
    /// Service name
    pub name: String,

    /// Service version
    pub version: String,

    /// Environment (development, staging, production)
    pub environment: String,

    /// Host to bind to
    pub host: String,

    /// Port to bind to
    pub port: u16,

    /// Request timeout
    pub request_timeout: Duration,

    /// Graceful shutdown timeout
    pub shutdown_timeout: Duration,

    /// Maximum request body size in bytes
    pub max_request_size: usize,

    /// Enable CORS
    pub enable_cors: bool,

    /// Allowed origins for CORS
    pub cors_origins: Vec<String>,
}

/// Redis configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RedisConfig {
    /// Redis URL
    pub url: String,

    /// Connection pool size
    pub pool_size: u32,

    /// Connection timeout
    pub connection_timeout: Duration,

    /// Command timeout
    pub command_timeout: Duration,

    /// Maximum number of retries
    pub max_retries: u32,

    /// Retry delay
    pub retry_delay: Duration,

    /// Session key prefix
    pub session_prefix: String,

    /// Token blacklist prefix
    pub token_blacklist_prefix: String,

    /// Rate limit prefix
    pub rate_limit_prefix: String,
}

/// Rate limiting configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RateLimitingConfig {
    /// Login attempts per minute
    pub login_attempts_per_minute: u32,

    /// Password reset attempts per hour
    pub password_reset_per_hour: u32,

    /// Registration attempts per hour
    pub registration_per_hour: u32,

    /// General API requests per minute
    pub api_requests_per_minute: u32,

    /// Burst size for rate limiting
    pub burst_size: u32,

    /// Ban duration for exceeded limits
    pub ban_duration: Duration,

    /// Enable distributed rate limiting
    pub distributed: bool,
}

/// Email configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmailConfig {
    /// SMTP server host
    pub smtp_host: String,

    /// SMTP server port
    pub smtp_port: u16,

    /// SMTP username
    pub smtp_username: String,

    /// SMTP password
    pub smtp_password: String,

    /// Use TLS
    pub use_tls: bool,

    /// From email address
    pub from_email: String,

    /// From name
    pub from_name: String,

    /// Email templates directory
    pub templates_dir: String,

    /// Maximum retries for email sending
    pub max_retries: u32,

    /// Retry delay
    pub retry_delay: Duration,
}

/// SMS configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SmsConfig {
    /// SMS provider (twilio, aws_sns, etc.)
    pub provider: String,

    /// Twilio account SID
    pub twilio_account_sid: Option<String>,

    /// Twilio auth token
    pub twilio_auth_token: Option<String>,

    /// Twilio phone number
    pub twilio_phone_number: Option<String>,

    /// AWS SNS region
    pub aws_sns_region: Option<String>,

    /// AWS access key ID
    pub aws_access_key_id: Option<String>,

    /// AWS secret access key
    pub aws_secret_access_key: Option<String>,

    /// Maximum retries for SMS sending
    pub max_retries: u32,

    /// Retry delay
    pub retry_delay: Duration,
}

/// Monitoring configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitoringConfig {
    /// Enable metrics collection
    pub enable_metrics: bool,

    /// Metrics port
    pub metrics_port: u16,

    /// Enable tracing
    pub enable_tracing: bool,

    /// Tracing endpoint
    pub tracing_endpoint: Option<String>,

    /// Service name for tracing
    pub service_name: String,

    /// Enable health checks
    pub enable_health_checks: bool,

    /// Health check interval
    pub health_check_interval: Duration,
}

impl Config {
    /// Load configuration from environment variables and config files
    pub fn load() -> Result<Self> {
        let environment = env::var("ADX_ENVIRONMENT").unwrap_or_else(|_| "development".to_string());

        // Load base configuration
        let mut settings = config::Config::builder()
            .add_source(config::File::with_name("config/default").required(false))
            .add_source(config::File::with_name(&format!("config/{}", environment)).required(false))
            .add_source(config::Environment::with_prefix("ADX_AUTH"))
            .build()
            .context("Failed to build configuration")?;

        // Override with environment variables
        Self::load_env_overrides(&mut settings)?;

        let config: Config = settings
            .try_deserialize()
            .context("Failed to deserialize configuration")?;

        // Validate configuration
        config.validate()?;

        Ok(config)
    }

    /// Load environment variable overrides
    fn load_env_overrides(settings: &mut config::Config) -> Result<()> {
        // Service configuration
        if let Ok(host) = env::var("ADX_AUTH_HOST") {
            settings.set("service.host", host)?;
        }

        if let Ok(port) = env::var("ADX_AUTH_PORT") {
            settings.set("service.port", port.parse::<u16>()?)?;
        }

        // Database configuration
        if let Ok(database_url) = env::var("DATABASE_URL") {
            settings.set("database.url", database_url)?;
        }

        // Redis configuration
        if let Ok(redis_url) = env::var("REDIS_URL") {
            settings.set("redis.url", redis_url)?;
        }

        // Temporal configuration
        if let Ok(temporal_host) = env::var("TEMPORAL_HOST") {
            settings.set("temporal.host", temporal_host)?;
        }

        // JWT configuration
        if let Ok(jwt_secret) = env::var("JWT_SECRET") {
            settings.set("jwt.secret", jwt_secret)?;
        }

        // Email configuration
        if let Ok(smtp_host) = env::var("SMTP_HOST") {
            settings.set("email.smtp_host", smtp_host)?;
        }

        if let Ok(smtp_username) = env::var("SMTP_USERNAME") {
            settings.set("email.smtp_username", smtp_username)?;
        }

        if let Ok(smtp_password) = env::var("SMTP_PASSWORD") {
            settings.set("email.smtp_password", smtp_password)?;
        }

        Ok(())
    }

    /// Validate configuration values
    fn validate(&self) -> Result<()> {
        // Validate service configuration
        if self.service.port == 0 {
            anyhow::bail!("Service port cannot be 0");
        }

        // Validate database configuration
        if self.database.url.is_empty() {
            anyhow::bail!("Database URL cannot be empty");
        }

        // Validate Redis configuration
        if self.redis.url.is_empty() {
            anyhow::bail!("Redis URL cannot be empty");
        }

        // Validate JWT configuration
        self.jwt.validate()?;

        // Validate security configuration
        self.security.validate()?;

        // Validate email configuration if enabled
        if !self.email.smtp_host.is_empty() {
            if self.email.smtp_username.is_empty() {
                anyhow::bail!("SMTP username cannot be empty when SMTP host is configured");
            }
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            service: ServiceConfig {
                name: "adx-auth-service".to_string(),
                version: "0.1.0".to_string(),
                environment: "development".to_string(),
                host: "0.0.0.0".to_string(),
                port: 8080,
                request_timeout: Duration::from_secs(30),
                shutdown_timeout: Duration::from_secs(30),
                max_request_size: 1024 * 1024, // 1MB
                enable_cors: true,
                cors_origins: vec!["http://localhost:3000".to_string()],
            },
            database: DatabaseConfig::default(),
            redis: RedisConfig {
                url: "redis://localhost:6379".to_string(),
                pool_size: 10,
                connection_timeout: Duration::from_secs(5),
                command_timeout: Duration::from_secs(5),
                max_retries: 3,
                retry_delay: Duration::from_millis(100),
                session_prefix: "auth:session:".to_string(),
                token_blacklist_prefix: "auth:blacklist:".to_string(),
                rate_limit_prefix: "auth:ratelimit:".to_string(),
            },
            temporal: TemporalConfig::default(),
            jwt: JwtConfig::default(),
            security: SecurityConfig::default(),
            sso: SsoConfig::default(),
            rate_limiting: RateLimitingConfig {
                login_attempts_per_minute: 5,
                password_reset_per_hour: 3,
                registration_per_hour: 5,
                api_requests_per_minute: 100,
                burst_size: 10,
                ban_duration: Duration::from_secs(900), // 15 minutes
                distributed: false,
            },
            email: EmailConfig {
                smtp_host: "localhost".to_string(),
                smtp_port: 587,
                smtp_username: "".to_string(),
                smtp_password: "".to_string(),
                use_tls: true,
                from_email: "noreply@adx-core.com".to_string(),
                from_name: "ADX CORE".to_string(),
                templates_dir: "templates/email".to_string(),
                max_retries: 3,
                retry_delay: Duration::from_secs(5),
            },
            sms: SmsConfig {
                provider: "twilio".to_string(),
                twilio_account_sid: None,
                twilio_auth_token: None,
                twilio_phone_number: None,
                aws_sns_region: None,
                aws_access_key_id: None,
                aws_secret_access_key: None,
                max_retries: 3,
                retry_delay: Duration::from_secs(5),
            },
            monitoring: MonitoringConfig {
                enable_metrics: true,
                metrics_port: 9090,
                enable_tracing: true,
                tracing_endpoint: None,
                service_name: "adx-auth-service".to_string(),
                enable_health_checks: true,
                health_check_interval: Duration::from_secs(30),
            },
        }
    }
}

/// Get configuration instance (singleton pattern)
pub fn get_config() -> &'static Config {
    static CONFIG: once_cell::sync::OnceCell<Config> = once_cell::sync::OnceCell::new();
    CONFIG.get_or_init(|| Config::load().expect("Failed to load configuration"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.service.name, "adx-auth-service");
        assert_eq!(config.service.port, 8080);
        assert!(!config.database.url.is_empty());
    }

    #[test]
    fn test_config_validation() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_invalid_config() {
        let mut config = Config::default();
        config.service.port = 0;
        assert!(config.validate().is_err());
    }
}
