//! Configuration management for the ADX CORE Workflow Service
//!
//! This module handles all configuration loading, validation, and management
//! for the workflow service including database, Temporal, Redis, and server settings.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{env, time::Duration};

/// Main configuration structure for the workflow service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration
    pub server: ServerConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Temporal configuration
    pub temporal: TemporalConfig,

    /// Redis configuration (optional)
    pub redis_url: Option<String>,

    /// Logging configuration
    pub logging: LoggingConfig,

    /// Metrics and monitoring configuration
    pub monitoring: MonitoringConfig,

    /// Workflow engine configuration
    pub workflow: WorkflowConfig,

    /// Security configuration
    pub security: SecurityConfig,
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server port
    pub port: u16,

    /// Server host
    pub host: String,

    /// Request timeout in seconds
    pub request_timeout: u64,

    /// Maximum request size in bytes
    pub max_request_size: usize,

    /// Enable CORS
    pub enable_cors: bool,

    /// Allowed origins for CORS
    pub cors_origins: Vec<String>,
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database URL
    pub url: String,

    /// Maximum number of connections in the pool
    pub max_connections: u32,

    /// Minimum number of connections in the pool
    pub min_connections: u32,

    /// Connection timeout in seconds
    pub connect_timeout: u64,

    /// Idle timeout in seconds
    pub idle_timeout: u64,

    /// Enable connection logging
    pub log_statements: bool,

    /// Enable slow query logging
    pub log_slow_queries: bool,

    /// Slow query threshold in milliseconds
    pub slow_query_threshold: u64,
}

/// Temporal configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalConfig {
    /// Temporal server host
    pub host: String,

    /// Temporal server port
    pub port: u16,

    /// Temporal namespace
    pub namespace: String,

    /// Task queue name
    pub task_queue: String,

    /// Worker identity
    pub worker_identity: String,

    /// Maximum concurrent activities
    pub max_concurrent_activities: usize,

    /// Maximum concurrent workflows
    pub max_concurrent_workflows: usize,

    /// Activity timeout in seconds
    pub activity_timeout: u64,

    /// Workflow timeout in seconds
    pub workflow_timeout: u64,

    /// Retry policy configuration
    pub retry_policy: RetryPolicyConfig,

    /// Enable TLS
    pub enable_tls: bool,

    /// TLS certificate path
    pub tls_cert_path: Option<String>,

    /// TLS key path
    pub tls_key_path: Option<String>,
}

/// Retry policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicyConfig {
    /// Maximum number of retry attempts
    pub max_attempts: u32,

    /// Initial retry interval in seconds
    pub initial_interval: u64,

    /// Backoff coefficient
    pub backoff_coefficient: f64,

    /// Maximum retry interval in seconds
    pub maximum_interval: u64,

    /// Non-retryable error types
    pub non_retryable_error_types: Vec<String>,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level
    pub level: String,

    /// Log format (json, text)
    pub format: String,

    /// Enable console output
    pub console: bool,

    /// Log file path
    pub file_path: Option<String>,

    /// Enable request logging
    pub log_requests: bool,

    /// Enable SQL logging
    pub log_sql: bool,

    /// Enable Temporal events logging
    pub log_temporal_events: bool,
}

/// Monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// Enable Prometheus metrics
    pub enable_prometheus: bool,

    /// Prometheus metrics port
    pub prometheus_port: u16,

    /// Metrics collection interval in seconds
    pub metrics_interval: u64,

    /// Enable health checks
    pub enable_health_checks: bool,

    /// Health check interval in seconds
    pub health_check_interval: u64,

    /// Enable tracing
    pub enable_tracing: bool,

    /// Jaeger endpoint
    pub jaeger_endpoint: Option<String>,

    /// Sampling rate for tracing (0.0 to 1.0)
    pub tracing_sample_rate: f64,
}

/// Workflow engine configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowConfig {
    /// Default workflow timeout in seconds
    pub default_timeout: u64,

    /// Maximum workflow execution time in seconds
    pub max_execution_time: u64,

    /// Enable workflow versioning
    pub enable_versioning: bool,

    /// Maximum number of workflow versions to keep
    pub max_versions: u32,

    /// Enable workflow caching
    pub enable_caching: bool,

    /// Workflow cache TTL in seconds
    pub cache_ttl: u64,

    /// Enable async execution
    pub enable_async_execution: bool,

    /// Maximum concurrent workflow executions per tenant
    pub max_concurrent_executions_per_tenant: u32,

    /// Enable workflow scheduling
    pub enable_scheduling: bool,

    /// Scheduler check interval in seconds
    pub scheduler_interval: u64,
}

/// Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// JWT secret key
    pub jwt_secret: String,

    /// JWT token expiration in seconds
    pub jwt_expiration: u64,

    /// Enable authentication
    pub enable_auth: bool,

    /// Enable authorization
    pub enable_authz: bool,

    /// Enable rate limiting
    pub enable_rate_limiting: bool,

    /// Rate limit requests per minute
    pub rate_limit_rpm: u32,

    /// Rate limit burst size
    pub rate_limit_burst: u32,

    /// Enable HTTPS only
    pub https_only: bool,

    /// Enable CSRF protection
    pub enable_csrf: bool,

    /// Allowed API keys for service-to-service communication
    pub api_keys: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            temporal: TemporalConfig::default(),
            redis_url: None,
            logging: LoggingConfig::default(),
            monitoring: MonitoringConfig::default(),
            workflow: WorkflowConfig::default(),
            security: SecurityConfig::default(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 8081,
            host: "0.0.0.0".to_string(),
            request_timeout: 30,
            max_request_size: 16 * 1024 * 1024, // 16MB
            enable_cors: true,
            cors_origins: vec!["*".to_string()],
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgresql://adx:password@localhost:5432/adx_core".to_string(),
            max_connections: 20,
            min_connections: 5,
            connect_timeout: 10,
            idle_timeout: 600,
            log_statements: false,
            log_slow_queries: true,
            slow_query_threshold: 1000, // 1 second
        }
    }
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 7233,
            namespace: "default".to_string(),
            task_queue: "adx-workflow-queue".to_string(),
            worker_identity: "adx-workflow-worker".to_string(),
            max_concurrent_activities: 100,
            max_concurrent_workflows: 50,
            activity_timeout: 300,  // 5 minutes
            workflow_timeout: 3600, // 1 hour
            retry_policy: RetryPolicyConfig::default(),
            enable_tls: false,
            tls_cert_path: None,
            tls_key_path: None,
        }
    }
}

impl Default for RetryPolicyConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_interval: 1,
            backoff_coefficient: 2.0,
            maximum_interval: 100,
            non_retryable_error_types: vec![
                "InvalidArgument".to_string(),
                "PermissionDenied".to_string(),
                "Unauthenticated".to_string(),
            ],
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "json".to_string(),
            console: true,
            file_path: None,
            log_requests: true,
            log_sql: false,
            log_temporal_events: true,
        }
    }
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            enable_prometheus: true,
            prometheus_port: 9090,
            metrics_interval: 30,
            enable_health_checks: true,
            health_check_interval: 10,
            enable_tracing: true,
            jaeger_endpoint: Some("http://localhost:14268".to_string()),
            tracing_sample_rate: 0.1,
        }
    }
}

impl Default for WorkflowConfig {
    fn default() -> Self {
        Self {
            default_timeout: 3600,     // 1 hour
            max_execution_time: 86400, // 24 hours
            enable_versioning: true,
            max_versions: 10,
            enable_caching: true,
            cache_ttl: 300, // 5 minutes
            enable_async_execution: true,
            max_concurrent_executions_per_tenant: 100,
            enable_scheduling: true,
            scheduler_interval: 60, // 1 minute
        }
    }
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "default-jwt-secret-change-in-production".to_string(),
            jwt_expiration: 3600, // 1 hour
            enable_auth: true,
            enable_authz: true,
            enable_rate_limiting: true,
            rate_limit_rpm: 1000,
            rate_limit_burst: 100,
            https_only: false,
            enable_csrf: true,
            api_keys: vec![],
        }
    }
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();

        // Server configuration
        if let Ok(port) = env::var("ADX_WORKFLOW_PORT") {
            config.server.port = port.parse().context("Invalid port number")?;
        }
        if let Ok(host) = env::var("ADX_WORKFLOW_HOST") {
            config.server.host = host;
        }
        if let Ok(timeout) = env::var("ADX_WORKFLOW_REQUEST_TIMEOUT") {
            config.server.request_timeout = timeout.parse().context("Invalid request timeout")?;
        }

        // Database configuration
        if let Ok(url) = env::var("DATABASE_URL") {
            config.database.url = url;
        }
        if let Ok(max_conn) = env::var("ADX_DB_MAX_CONNECTIONS") {
            config.database.max_connections =
                max_conn.parse().context("Invalid max connections")?;
        }
        if let Ok(min_conn) = env::var("ADX_DB_MIN_CONNECTIONS") {
            config.database.min_connections =
                min_conn.parse().context("Invalid min connections")?;
        }

        // Temporal configuration
        if let Ok(host) = env::var("TEMPORAL_HOST") {
            config.temporal.host = host;
        }
        if let Ok(port) = env::var("TEMPORAL_PORT") {
            config.temporal.port = port.parse().context("Invalid Temporal port")?;
        }
        if let Ok(namespace) = env::var("TEMPORAL_NAMESPACE") {
            config.temporal.namespace = namespace;
        }
        if let Ok(task_queue) = env::var("TEMPORAL_TASK_QUEUE") {
            config.temporal.task_queue = task_queue;
        }

        // Redis configuration
        if let Ok(redis_url) = env::var("REDIS_URL") {
            config.redis_url = Some(redis_url);
        }

        // Logging configuration
        if let Ok(level) = env::var("LOG_LEVEL") {
            config.logging.level = level;
        }
        if let Ok(format) = env::var("LOG_FORMAT") {
            config.logging.format = format;
        }

        // Security configuration
        if let Ok(jwt_secret) = env::var("JWT_SECRET") {
            config.security.jwt_secret = jwt_secret;
        }
        if let Ok(api_keys) = env::var("ADX_API_KEYS") {
            config.security.api_keys = api_keys.split(',').map(|s| s.trim().to_string()).collect();
        }

        // Monitoring configuration
        if let Ok(jaeger_endpoint) = env::var("JAEGER_ENDPOINT") {
            config.monitoring.jaeger_endpoint = Some(jaeger_endpoint);
        }

        config.validate()?;
        Ok(config)
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        // Validate server configuration
        if self.server.port == 0 {
            anyhow::bail!("Server port cannot be 0");
        }
        if self.server.host.is_empty() {
            anyhow::bail!("Server host cannot be empty");
        }

        // Validate database configuration
        if self.database.url.is_empty() {
            anyhow::bail!("Database URL cannot be empty");
        }
        if self.database.max_connections == 0 {
            anyhow::bail!("Database max connections cannot be 0");
        }
        if self.database.min_connections > self.database.max_connections {
            anyhow::bail!("Database min connections cannot be greater than max connections");
        }

        // Validate Temporal configuration
        if self.temporal.host.is_empty() {
            anyhow::bail!("Temporal host cannot be empty");
        }
        if self.temporal.port == 0 {
            anyhow::bail!("Temporal port cannot be 0");
        }
        if self.temporal.namespace.is_empty() {
            anyhow::bail!("Temporal namespace cannot be empty");
        }
        if self.temporal.task_queue.is_empty() {
            anyhow::bail!("Temporal task queue cannot be empty");
        }

        // Validate security configuration
        if self.security.enable_auth && self.security.jwt_secret.is_empty() {
            anyhow::bail!("JWT secret cannot be empty when authentication is enabled");
        }
        if self.security.jwt_secret == "default-jwt-secret-change-in-production" {
            tracing::warn!("Using default JWT secret, change in production!");
        }

        // Validate workflow configuration
        if self.workflow.default_timeout == 0 {
            anyhow::bail!("Default workflow timeout cannot be 0");
        }
        if self.workflow.max_execution_time < self.workflow.default_timeout {
            anyhow::bail!("Max execution time cannot be less than default timeout");
        }

        Ok(())
    }

    /// Get server address as SocketAddr
    pub fn server_addr(&self) -> Result<std::net::SocketAddr> {
        format!("{}:{}", self.server.host, self.server.port)
            .parse()
            .context("Invalid server address")
    }

    /// Get Temporal server address
    pub fn temporal_addr(&self) -> String {
        format!("{}:{}", self.temporal.host, self.temporal.port)
    }

    /// Get database connection options for SQLx
    pub fn database_options(&self) -> sqlx::postgres::PgConnectOptions {
        self.database.url.parse().unwrap_or_else(|_| {
            sqlx::postgres::PgConnectOptions::new()
                .host("localhost")
                .port(5432)
                .username("adx")
                .password("password")
                .database("adx_core")
        })
    }

    /// Check if running in development mode
    pub fn is_development(&self) -> bool {
        env::var("RUST_ENV").unwrap_or_else(|_| "development".to_string()) == "development"
    }

    /// Check if running in production mode
    pub fn is_production(&self) -> bool {
        env::var("RUST_ENV").unwrap_or_else(|_| "development".to_string()) == "production"
    }

    /// Get request timeout as Duration
    pub fn request_timeout(&self) -> Duration {
        Duration::from_secs(self.server.request_timeout)
    }

    /// Get activity timeout as Duration
    pub fn activity_timeout(&self) -> Duration {
        Duration::from_secs(self.temporal.activity_timeout)
    }

    /// Get workflow timeout as Duration
    pub fn workflow_timeout(&self) -> Duration {
        Duration::from_secs(self.temporal.workflow_timeout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.server.port, 8081);
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.temporal.host, "localhost");
        assert_eq!(config.temporal.port, 7233);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_from_env() {
        env::set_var("ADX_WORKFLOW_PORT", "9000");
        env::set_var("TEMPORAL_HOST", "temporal.example.com");
        env::set_var("DATABASE_URL", "postgresql://user:pass@localhost/test");

        let config = Config::from_env().unwrap();
        assert_eq!(config.server.port, 9000);
        assert_eq!(config.temporal.host, "temporal.example.com");
        assert_eq!(config.database.url, "postgresql://user:pass@localhost/test");

        // Clean up
        env::remove_var("ADX_WORKFLOW_PORT");
        env::remove_var("TEMPORAL_HOST");
        env::remove_var("DATABASE_URL");
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config::default();

        // Test invalid port
        config.server.port = 0;
        assert!(config.validate().is_err());

        // Reset and test empty database URL
        config = Config::default();
        config.database.url = String::new();
        assert!(config.validate().is_err());

        // Reset and test invalid connection pool settings
        config = Config::default();
        config.database.min_connections = 10;
        config.database.max_connections = 5;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_helper_methods() {
        let config = Config::default();

        assert!(config.server_addr().is_ok());
        assert_eq!(config.temporal_addr(), "localhost:7233");
        assert_eq!(config.request_timeout(), Duration::from_secs(30));
        assert_eq!(config.activity_timeout(), Duration::from_secs(300));
        assert_eq!(config.workflow_timeout(), Duration::from_secs(3600));
    }
}
