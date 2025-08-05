//! Configuration management for MCP Server
//!
//! This module handles loading and validating configuration from various sources:
//! - Environment variables
//! - Configuration files (YAML/JSON)
//! - Command line arguments
//! - Default values
//!
//! The configuration follows the ADX CORE patterns for service configuration
//! and supports both development and production environments.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use url::Url;

/// Main configuration structure for MCP Server
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MCPConfig {
    /// Server configuration
    pub server: ServerConfig,

    /// Protocol configuration
    pub protocol: ProtocolConfig,

    /// Security configuration
    pub security: SecurityConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Cache configuration
    pub cache: CacheConfig,

    /// Temporal workflow configuration
    pub temporal: TemporalConfig,

    /// Tool execution configuration
    pub tools: ToolsConfig,

    /// Resource management configuration
    pub resources: ResourcesConfig,

    /// Monitoring and observability configuration
    pub monitoring: MonitoringConfig,
}

/// Server HTTP/WebSocket configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    /// Server bind address
    #[serde(default = "default_host")]
    pub host: String,

    /// HTTP API port
    #[serde(default = "default_port")]
    pub port: u16,

    /// WebSocket port
    #[serde(default = "default_websocket_port")]
    pub websocket_port: u16,

    /// Maximum concurrent connections
    #[serde(default = "default_max_connections")]
    pub max_connections: usize,

    /// Connection timeout in milliseconds
    #[serde(default = "default_connection_timeout_ms")]
    pub connection_timeout_ms: u64,

    /// Read timeout in milliseconds
    #[serde(default = "default_read_timeout_ms")]
    pub read_timeout_ms: u64,

    /// Write timeout in milliseconds
    #[serde(default = "default_write_timeout_ms")]
    pub write_timeout_ms: u64,

    /// Enable graceful shutdown
    #[serde(default = "default_true")]
    pub graceful_shutdown: bool,

    /// Graceful shutdown timeout in seconds
    #[serde(default = "default_shutdown_timeout_seconds")]
    pub shutdown_timeout_seconds: u64,
}

/// MCP protocol configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProtocolConfig {
    /// MCP protocol version
    #[serde(default = "default_protocol_version")]
    pub version: String,

    /// Supported protocol versions
    #[serde(default = "default_supported_versions")]
    pub supported_versions: Vec<String>,

    /// Maximum message size
    #[serde(default = "default_max_message_size")]
    pub max_message_size: String,

    /// Heartbeat interval in milliseconds
    #[serde(default = "default_heartbeat_interval_ms")]
    pub heartbeat_interval_ms: u64,

    /// Capability exchange timeout in milliseconds
    #[serde(default = "default_capability_timeout_ms")]
    pub capability_exchange_timeout_ms: u64,

    /// Enable protocol extensions
    #[serde(default = "default_false")]
    pub enable_extensions: bool,
}

/// Security and authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityConfig {
    /// TLS configuration
    pub tls: TlsConfig,

    /// Authentication configuration
    pub auth: AuthConfig,

    /// Rate limiting configuration
    pub rate_limiting: RateLimitingConfig,

    /// CORS configuration
    pub cors: CorsConfig,
}

/// TLS/SSL configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TlsConfig {
    /// Enable TLS
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Certificate file path
    pub cert_file: Option<PathBuf>,

    /// Private key file path
    pub key_file: Option<PathBuf>,

    /// CA certificate file path
    pub ca_file: Option<PathBuf>,

    /// Verify client certificates
    #[serde(default = "default_false")]
    pub verify_client: bool,

    /// Minimum TLS version
    #[serde(default = "default_min_tls_version")]
    pub min_version: String,
}

/// Authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthConfig {
    /// Supported authentication methods
    #[serde(default = "default_auth_methods")]
    pub methods: Vec<String>,

    /// JWT secret key (from environment)
    pub jwt_secret: Option<String>,

    /// API key header name
    #[serde(default = "default_api_key_header")]
    pub api_key_header: String,

    /// Session timeout in milliseconds
    #[serde(default = "default_session_timeout_ms")]
    pub session_timeout_ms: u64,

    /// Enable multi-factor authentication
    #[serde(default = "default_false")]
    pub enable_mfa: bool,

    /// Auth service integration URL
    pub auth_service_url: Option<Url>,
}

/// Rate limiting configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RateLimitingConfig {
    /// Enable rate limiting
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Requests per minute per IP
    #[serde(default = "default_requests_per_minute")]
    pub requests_per_minute: u32,

    /// Requests per minute per user
    #[serde(default = "default_user_requests_per_minute")]
    pub user_requests_per_minute: u32,

    /// Burst allowance
    #[serde(default = "default_burst_allowance")]
    pub burst_allowance: u32,

    /// Rate limit window in seconds
    #[serde(default = "default_rate_window_seconds")]
    pub window_seconds: u64,
}

/// CORS configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CorsConfig {
    /// Enable CORS
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Allowed origins
    #[serde(default = "default_allowed_origins")]
    pub allowed_origins: Vec<String>,

    /// Allowed methods
    #[serde(default = "default_allowed_methods")]
    pub allowed_methods: Vec<String>,

    /// Allowed headers
    #[serde(default = "default_allowed_headers")]
    pub allowed_headers: Vec<String>,

    /// Max age for preflight requests
    #[serde(default = "default_max_age_seconds")]
    pub max_age_seconds: u64,
}

/// Database configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    /// Database connection URL
    pub url: String,

    /// Maximum number of connections
    #[serde(default = "default_max_db_connections")]
    pub max_connections: u32,

    /// Minimum number of connections
    #[serde(default = "default_min_db_connections")]
    pub min_connections: u32,

    /// Connection timeout in milliseconds
    #[serde(default = "default_db_connection_timeout_ms")]
    pub connection_timeout_ms: u64,

    /// Statement timeout in milliseconds
    #[serde(default = "default_statement_timeout_ms")]
    pub statement_timeout_ms: u64,

    /// Migration timeout in milliseconds
    #[serde(default = "default_migration_timeout_ms")]
    pub migration_timeout_ms: u64,

    /// Enable connection pooling
    #[serde(default = "default_true")]
    pub enable_pooling: bool,
}

/// Cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CacheConfig {
    /// Cache type (redis, memory, hybrid)
    #[serde(default = "default_cache_type")]
    pub cache_type: String,

    /// Redis configuration
    pub redis: Option<RedisConfig>,

    /// Memory cache configuration
    pub memory: MemoryCacheConfig,

    /// Compression configuration
    pub compression: CompressionConfig,
}

/// Redis cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RedisConfig {
    /// Redis connection URL
    pub url: String,

    /// Redis database number
    #[serde(default = "default_redis_db")]
    pub db: u8,

    /// Connection pool size
    #[serde(default = "default_redis_pool_size")]
    pub pool_size: u32,

    /// Connection timeout in milliseconds
    #[serde(default = "default_redis_timeout_ms")]
    pub connection_timeout_ms: u64,

    /// Enable Redis cluster mode
    #[serde(default = "default_false")]
    pub cluster_mode: bool,
}

/// Memory cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MemoryCacheConfig {
    /// Maximum cache size
    #[serde(default = "default_memory_cache_size")]
    pub max_size: String,

    /// Default TTL in seconds
    #[serde(default = "default_memory_ttl_seconds")]
    pub ttl_seconds: u64,

    /// Enable LRU eviction
    #[serde(default = "default_true")]
    pub lru_eviction: bool,
}

/// Compression configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CompressionConfig {
    /// Enable compression
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Compression algorithm (gzip, lz4)
    #[serde(default = "default_compression_algorithm")]
    pub algorithm: String,

    /// Minimum size for compression
    #[serde(default = "default_compression_min_size")]
    pub min_size: String,

    /// Compression level (1-9)
    #[serde(default = "default_compression_level")]
    pub level: u8,
}

/// Temporal workflow configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TemporalConfig {
    /// Temporal server host
    pub host: String,

    /// Temporal server port
    #[serde(default = "default_temporal_port")]
    pub port: u16,

    /// Temporal namespace
    #[serde(default = "default_temporal_namespace")]
    pub namespace: String,

    /// Task queue name
    #[serde(default = "default_task_queue")]
    pub task_queue: String,

    /// Maximum concurrent activities
    #[serde(default = "default_max_concurrent_activities")]
    pub max_concurrent_activities: u32,

    /// Activity timeout in milliseconds
    #[serde(default = "default_activity_timeout_ms")]
    pub activity_timeout_ms: u64,

    /// Enable workflow versioning
    #[serde(default = "default_true")]
    pub enable_versioning: bool,
}

/// Tool execution configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolsConfig {
    /// Built-in tools configuration
    pub builtin: BuiltinToolsConfig,

    /// External tools configuration
    pub external: ExternalToolsConfig,

    /// Tool execution limits
    pub limits: ToolLimitsConfig,
}

/// Built-in tools configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BuiltinToolsConfig {
    /// Enable built-in tools
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Enable sandboxed execution
    #[serde(default = "default_true")]
    pub sandbox: bool,

    /// Maximum execution time in milliseconds
    #[serde(default = "default_tool_execution_timeout_ms")]
    pub max_execution_time_ms: u64,

    /// Maximum memory usage in MB
    #[serde(default = "default_tool_memory_limit_mb")]
    pub max_memory_mb: u32,

    /// Maximum concurrent executions
    #[serde(default = "default_max_concurrent_tools")]
    pub max_concurrent: u32,
}

/// External tools configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExternalToolsConfig {
    /// Discovery interval in milliseconds
    #[serde(default = "default_discovery_interval_ms")]
    pub discovery_interval_ms: u64,

    /// Health check interval in milliseconds
    #[serde(default = "default_health_check_interval_ms")]
    pub health_check_interval_ms: u64,

    /// Circuit breaker configuration
    pub circuit_breaker: CircuitBreakerConfig,
}

/// Circuit breaker configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CircuitBreakerConfig {
    /// Failure threshold
    #[serde(default = "default_failure_threshold")]
    pub failure_threshold: u32,

    /// Timeout in milliseconds
    #[serde(default = "default_circuit_timeout_ms")]
    pub timeout_ms: u64,

    /// Recovery timeout in milliseconds
    #[serde(default = "default_recovery_timeout_ms")]
    pub recovery_timeout_ms: u64,
}

/// Tool execution limits
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolLimitsConfig {
    /// Maximum input size in bytes
    #[serde(default = "default_max_input_size")]
    pub max_input_size: usize,

    /// Maximum output size in bytes
    #[serde(default = "default_max_output_size")]
    pub max_output_size: usize,

    /// Maximum execution queue size
    #[serde(default = "default_max_queue_size")]
    pub max_queue_size: usize,
}

/// Resource management configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResourcesConfig {
    /// Resource providers configuration
    pub providers: ResourceProvidersConfig,

    /// Resource caching configuration
    pub caching: ResourceCachingConfig,

    /// Subscription configuration
    pub subscriptions: SubscriptionConfig,
}

/// Resource providers configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResourceProvidersConfig {
    /// File provider configuration
    pub file: FileProviderConfig,

    /// HTTP provider configuration
    pub http: HttpProviderConfig,

    /// Database provider configuration
    pub database: DatabaseProviderConfig,
}

/// File provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FileProviderConfig {
    /// Enable file provider
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Base path for file access
    #[serde(default = "default_file_base_path")]
    pub base_path: PathBuf,

    /// Allowed file extensions
    #[serde(default = "default_allowed_extensions")]
    pub allowed_extensions: Vec<String>,

    /// Maximum file size
    #[serde(default = "default_max_file_size")]
    pub max_file_size: String,
}

/// HTTP provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HttpProviderConfig {
    /// Enable HTTP provider
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Request timeout in milliseconds
    #[serde(default = "default_http_timeout_ms")]
    pub timeout_ms: u64,

    /// Maximum redirects
    #[serde(default = "default_max_redirects")]
    pub max_redirects: u8,

    /// Allowed domains (empty = all allowed)
    #[serde(default)]
    pub allowed_domains: Vec<String>,
}

/// Database provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseProviderConfig {
    /// Enable database provider
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Read-only access
    #[serde(default = "default_true")]
    pub read_only: bool,

    /// Query timeout in milliseconds
    #[serde(default = "default_query_timeout_ms")]
    pub query_timeout_ms: u64,
}

/// Resource caching configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResourceCachingConfig {
    /// Default TTL in seconds
    #[serde(default = "default_resource_ttl_seconds")]
    pub default_ttl_seconds: u64,

    /// Maximum cache size
    #[serde(default = "default_resource_cache_size")]
    pub max_cache_size: String,

    /// Enable streaming for large resources
    #[serde(default = "default_true")]
    pub enable_streaming: bool,
}

/// Subscription configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SubscriptionConfig {
    /// Enable subscriptions
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Maximum subscriptions per connection
    #[serde(default = "default_max_subscriptions")]
    pub max_subscriptions_per_connection: u32,

    /// Subscription timeout in seconds
    #[serde(default = "default_subscription_timeout_seconds")]
    pub timeout_seconds: u64,
}

/// Monitoring and observability configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitoringConfig {
    /// Metrics configuration
    pub metrics: MetricsConfig,

    /// Tracing configuration
    pub tracing: TracingConfig,

    /// Logging configuration
    pub logging: LoggingConfig,

    /// Health check configuration
    pub health: HealthConfig,
}

/// Metrics configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MetricsConfig {
    /// Enable metrics collection
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Metrics endpoint path
    #[serde(default = "default_metrics_endpoint")]
    pub endpoint: String,

    /// Collection interval in milliseconds
    #[serde(default = "default_metrics_interval_ms")]
    pub interval_ms: u64,

    /// Prometheus push gateway URL
    pub push_gateway_url: Option<Url>,
}

/// Tracing configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TracingConfig {
    /// Enable distributed tracing
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Jaeger endpoint URL
    pub endpoint: Option<Url>,

    /// Sampling rate (0.0 - 1.0)
    #[serde(default = "default_trace_sample_rate")]
    pub sample_rate: f64,

    /// Service name for tracing
    #[serde(default = "default_service_name")]
    pub service_name: String,
}

/// Logging configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    /// Log level
    #[serde(default = "default_log_level")]
    pub level: String,

    /// Log format (json, text)
    #[serde(default = "default_log_format")]
    pub format: String,

    /// Enable audit logging
    #[serde(default = "default_true")]
    pub audit: bool,

    /// Log retention in days
    #[serde(default = "default_log_retention_days")]
    pub retention_days: u32,
}

/// Health check configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HealthConfig {
    /// Health check endpoint path
    #[serde(default = "default_health_endpoint")]
    pub endpoint: String,

    /// Readiness check endpoint path
    #[serde(default = "default_readiness_endpoint")]
    pub readiness_endpoint: String,

    /// Health check interval in milliseconds
    #[serde(default = "default_health_interval_ms")]
    pub interval_ms: u64,
}

impl MCPConfig {
    /// Load configuration from various sources
    pub fn load() -> Result<Self> {
        let mut config_builder = config::Config::builder();

        // Add default configuration
        config_builder = config_builder.add_source(
            config::Config::try_from(&MCPConfig::default())
                .context("Failed to load default configuration")?,
        );

        // Add configuration file if specified
        if let Ok(config_file) = std::env::var("MCP_CONFIG_FILE") {
            config_builder =
                config_builder.add_source(config::File::with_name(&config_file).required(false));
        }

        // Add environment variables
        config_builder = config_builder.add_source(
            config::Environment::with_prefix("MCP")
                .prefix_separator("_")
                .separator("__"),
        );

        let config = config_builder
            .build()
            .context("Failed to build configuration")?;

        let mcp_config: MCPConfig = config
            .try_deserialize()
            .context("Failed to deserialize configuration")?;

        mcp_config
            .validate()
            .context("Configuration validation failed")?;

        Ok(mcp_config)
    }

    /// Validate configuration values
    pub fn validate(&self) -> Result<()> {
        // Validate server configuration
        if self.server.port == 0 && std::env::var("MCP_SERVER_PORT").is_err() {
            anyhow::bail!("Server port must be specified");
        }

        if self.server.websocket_port == 0 && std::env::var("MCP_SERVER_WEBSOCKET_PORT").is_err() {
            anyhow::bail!("WebSocket port must be specified");
        }

        // Validate database URL
        if self.database.url.is_empty() {
            anyhow::bail!("Database URL must be specified");
        }

        // Validate Temporal configuration
        if self.temporal.host.is_empty() {
            anyhow::bail!("Temporal host must be specified");
        }

        // Validate TLS configuration
        if self.security.tls.enabled {
            if self.security.tls.cert_file.is_none() {
                anyhow::bail!("TLS certificate file must be specified when TLS is enabled");
            }
            if self.security.tls.key_file.is_none() {
                anyhow::bail!("TLS private key file must be specified when TLS is enabled");
            }
        }

        Ok(())
    }

    /// Get server socket address
    pub fn server_address(&self) -> SocketAddr {
        format!("{}:{}", self.server.host, self.server.port)
            .parse()
            .expect("Invalid server address")
    }

    /// Get WebSocket socket address
    pub fn websocket_address(&self) -> SocketAddr {
        format!("{}:{}", self.server.host, self.server.websocket_port)
            .parse()
            .expect("Invalid WebSocket address")
    }

    /// Get connection timeout as Duration
    pub fn connection_timeout(&self) -> Duration {
        Duration::from_millis(self.server.connection_timeout_ms)
    }

    /// Get read timeout as Duration
    pub fn read_timeout(&self) -> Duration {
        Duration::from_millis(self.server.read_timeout_ms)
    }

    /// Get write timeout as Duration
    pub fn write_timeout(&self) -> Duration {
        Duration::from_millis(self.server.write_timeout_ms)
    }
}

impl Default for MCPConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            protocol: ProtocolConfig::default(),
            security: SecurityConfig::default(),
            database: DatabaseConfig::default(),
            cache: CacheConfig::default(),
            temporal: TemporalConfig::default(),
            tools: ToolsConfig::default(),
            resources: ResourcesConfig::default(),
            monitoring: MonitoringConfig::default(),
        }
    }
}

// Default value functions
fn default_host() -> String {
    "0.0.0.0".to_string()
}
fn default_port() -> u16 {
    8080
}
fn default_websocket_port() -> u16 {
    8081
}
fn default_max_connections() -> usize {
    1000
}
fn default_connection_timeout_ms() -> u64 {
    30000
}
fn default_read_timeout_ms() -> u64 {
    60000
}
fn default_write_timeout_ms() -> u64 {
    60000
}
fn default_shutdown_timeout_seconds() -> u64 {
    30
}

fn default_protocol_version() -> String {
    "1.0".to_string()
}
fn default_supported_versions() -> Vec<String> {
    vec!["1.0".to_string(), "0.9".to_string()]
}
fn default_max_message_size() -> String {
    "10MB".to_string()
}
fn default_heartbeat_interval_ms() -> u64 {
    30000
}
fn default_capability_timeout_ms() -> u64 {
    5000
}

fn default_auth_methods() -> Vec<String> {
    vec!["jwt".to_string(), "api_key".to_string()]
}
fn default_api_key_header() -> String {
    "X-API-Key".to_string()
}
fn default_session_timeout_ms() -> u64 {
    3600000
}

fn default_requests_per_minute() -> u32 {
    1000
}
fn default_user_requests_per_minute() -> u32 {
    100
}
fn default_burst_allowance() -> u32 {
    10
}
fn default_rate_window_seconds() -> u64 {
    60
}

fn default_allowed_origins() -> Vec<String> {
    vec!["*".to_string()]
}
fn default_allowed_methods() -> Vec<String> {
    vec![
        "GET".to_string(),
        "POST".to_string(),
        "PUT".to_string(),
        "DELETE".to_string(),
    ]
}
fn default_allowed_headers() -> Vec<String> {
    vec!["Content-Type".to_string(), "Authorization".to_string()]
}
fn default_max_age_seconds() -> u64 {
    3600
}

fn default_min_tls_version() -> String {
    "1.3".to_string()
}

fn default_max_db_connections() -> u32 {
    20
}
fn default_min_db_connections() -> u32 {
    5
}
fn default_db_connection_timeout_ms() -> u64 {
    30000
}
fn default_statement_timeout_ms() -> u64 {
    60000
}
fn default_migration_timeout_ms() -> u64 {
    300000
}

fn default_cache_type() -> String {
    "redis".to_string()
}
fn default_redis_db() -> u8 {
    0
}
fn default_redis_pool_size() -> u32 {
    20
}
fn default_redis_timeout_ms() -> u64 {
    5000
}

fn default_memory_cache_size() -> String {
    "1GB".to_string()
}
fn default_memory_ttl_seconds() -> u64 {
    3600
}

fn default_compression_algorithm() -> String {
    "gzip".to_string()
}
fn default_compression_min_size() -> String {
    "1KB".to_string()
}
fn default_compression_level() -> u8 {
    6
}

fn default_temporal_port() -> u16 {
    7233
}
fn default_temporal_namespace() -> String {
    "adx-core".to_string()
}
fn default_task_queue() -> String {
    "mcp-server".to_string()
}
fn default_max_concurrent_activities() -> u32 {
    100
}
fn default_activity_timeout_ms() -> u64 {
    300000
}

fn default_tool_execution_timeout_ms() -> u64 {
    30000
}
fn default_tool_memory_limit_mb() -> u32 {
    512
}
fn default_max_concurrent_tools() -> u32 {
    10
}

fn default_discovery_interval_ms() -> u64 {
    60000
}
fn default_health_check_interval_ms() -> u64 {
    30000
}

fn default_failure_threshold() -> u32 {
    5
}
fn default_circuit_timeout_ms() -> u64 {
    60000
}
fn default_recovery_timeout_ms() -> u64 {
    30000
}

fn default_max_input_size() -> usize {
    10 * 1024 * 1024
} // 10MB
fn default_max_output_size() -> usize {
    10 * 1024 * 1024
} // 10MB
fn default_max_queue_size() -> usize {
    1000
}

fn default_file_base_path() -> PathBuf {
    PathBuf::from("/data")
}
fn default_allowed_extensions() -> Vec<String> {
    vec![
        ".txt".to_string(),
        ".json".to_string(),
        ".xml".to_string(),
        ".csv".to_string(),
    ]
}
fn default_max_file_size() -> String {
    "100MB".to_string()
}

fn default_http_timeout_ms() -> u64 {
    30000
}
fn default_max_redirects() -> u8 {
    5
}

fn default_query_timeout_ms() -> u64 {
    30000
}

fn default_resource_ttl_seconds() -> u64 {
    3600
}
fn default_resource_cache_size() -> String {
    "1GB".to_string()
}

fn default_max_subscriptions() -> u32 {
    100
}
fn default_subscription_timeout_seconds() -> u64 {
    3600
}

fn default_metrics_endpoint() -> String {
    "/metrics".to_string()
}
fn default_metrics_interval_ms() -> u64 {
    15000
}

fn default_trace_sample_rate() -> f64 {
    0.1
}
fn default_service_name() -> String {
    "mcp-server".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}
fn default_log_format() -> String {
    "json".to_string()
}
fn default_log_retention_days() -> u32 {
    90
}

fn default_health_endpoint() -> String {
    "/health".to_string()
}
fn default_readiness_endpoint() -> String {
    "/ready".to_string()
}
fn default_health_interval_ms() -> u64 {
    30000
}

fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}

// Default implementations for nested structs
impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            websocket_port: default_websocket_port(),
            max_connections: default_max_connections(),
            connection_timeout_ms: default_connection_timeout_ms(),
            read_timeout_ms: default_read_timeout_ms(),
            write_timeout_ms: default_write_timeout_ms(),
            graceful_shutdown: default_true(),
            shutdown_timeout_seconds: default_shutdown_timeout_seconds(),
        }
    }
}

impl Default for ProtocolConfig {
    fn default() -> Self {
        Self {
            version: default_protocol_version(),
            supported_versions: default_supported_versions(),
            max_message_size: default_max_message_size(),
            heartbeat_interval_ms: default_heartbeat_interval_ms(),
            capability_exchange_timeout_ms: default_capability_timeout_ms(),
            enable_extensions: default_false(),
        }
    }
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            tls: TlsConfig::default(),
            auth: AuthConfig::default(),
            rate_limiting: RateLimitingConfig::default(),
            cors: CorsConfig::default(),
        }
    }
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            cert_file: None,
            key_file: None,
            ca_file: None,
            verify_client: default_false(),
            min_version: default_min_tls_version(),
        }
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            methods: default_auth_methods(),
            jwt_secret: None,
            api_key_header: default_api_key_header(),
            session_timeout_ms: default_session_timeout_ms(),
            enable_mfa: default_false(),
            auth_service_url: None,
        }
    }
}

impl Default for RateLimitingConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            requests_per_minute: default_requests_per_minute(),
            user_requests_per_minute: default_user_requests_per_minute(),
            burst_allowance: default_burst_allowance(),
            window_seconds: default_rate_window_seconds(),
        }
    }
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            allowed_origins: default_allowed_origins(),
            allowed_methods: default_allowed_methods(),
            allowed_headers: default_allowed_headers(),
            max_age_seconds: default_max_age_seconds(),
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: String::new(), // Must be provided
            max_connections: default_max_db_connections(),
            min_connections: default_min_db_connections(),
            connection_timeout_ms: default_db_connection_timeout_ms(),
            statement_timeout_ms: default_statement_timeout_ms(),
            migration_timeout_ms: default_migration_timeout_ms(),
            enable_pooling: default_true(),
        }
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            cache_type: default_cache_type(),
            redis: None,
            memory: MemoryCacheConfig::default(),
            compression: CompressionConfig::default(),
        }
    }
}

impl Default for MemoryCacheConfig {
    fn default() -> Self {
        Self {
            max_size: default_memory_cache_size(),
            ttl_seconds: default_memory_ttl_seconds(),
            lru_eviction: default_true(),
        }
    }
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            algorithm: default_compression_algorithm(),
            min_size: default_compression_min_size(),
            level: default_compression_level(),
        }
    }
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            host: String::new(), // Must be provided
            port: default_temporal_port(),
            namespace: default_temporal_namespace(),
            task_queue: default_task_queue(),
            max_concurrent_activities: default_max_concurrent_activities(),
            activity_timeout_ms: default_activity_timeout_ms(),
            enable_versioning: default_true(),
        }
    }
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            builtin: BuiltinToolsConfig::default(),
            external: ExternalToolsConfig::default(),
            limits: ToolLimitsConfig::default(),
        }
    }
}

impl Default for BuiltinToolsConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            sandbox: default_true(),
            max_execution_time_ms: default_tool_execution_timeout_ms(),
            max_memory_mb: default_tool_memory_limit_mb(),
            max_concurrent: default_max_concurrent_tools(),
        }
    }
}

impl Default for ExternalToolsConfig {
    fn default() -> Self {
        Self {
            discovery_interval_ms: default_discovery_interval_ms(),
            health_check_interval_ms: default_health_check_interval_ms(),
            circuit_breaker: CircuitBreakerConfig::default(),
        }
    }
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: default_failure_threshold(),
            timeout_ms: default_circuit_timeout_ms(),
            recovery_timeout_ms: default_recovery_timeout_ms(),
        }
    }
}

impl Default for ToolLimitsConfig {
    fn default() -> Self {
        Self {
            max_input_size: default_max_input_size(),
            max_output_size: default_max_output_size(),
            max_queue_size: default_max_queue_size(),
        }
    }
}

impl Default for ResourcesConfig {
    fn default() -> Self {
        Self {
            providers: ResourceProvidersConfig::default(),
            caching: ResourceCachingConfig::default(),
            subscriptions: SubscriptionConfig::default(),
        }
    }
}

impl Default for ResourceProvidersConfig {
    fn default() -> Self {
        Self {
            file: FileProviderConfig::default(),
            http: HttpProviderConfig::default(),
            database: DatabaseProviderConfig::default(),
        }
    }
}

impl Default for FileProviderConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            base_path: default_file_base_path(),
            allowed_extensions: default_allowed_extensions(),
            max_file_size: default_max_file_size(),
        }
    }
}

impl Default for HttpProviderConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            timeout_ms: default_http_timeout_ms(),
            max_redirects: default_max_redirects(),
            allowed_domains: Vec::new(),
        }
    }
}

impl Default for DatabaseProviderConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            read_only: default_true(),
            query_timeout_ms: default_query_timeout_ms(),
        }
    }
}

impl Default for ResourceCachingConfig {
    fn default() -> Self {
        Self {
            default_ttl_seconds: default_resource_ttl_seconds(),
            max_cache_size: default_resource_cache_size(),
            enable_streaming: default_true(),
        }
    }
}

impl Default for SubscriptionConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            max_subscriptions_per_connection: default_max_subscriptions(),
            timeout_seconds: default_subscription_timeout_seconds(),
        }
    }
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            metrics: MetricsConfig::default(),
            tracing: TracingConfig::default(),
            logging: LoggingConfig::default(),
            health: HealthConfig::default(),
        }
    }
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            endpoint: default_metrics_endpoint(),
            interval_ms: default_metrics_interval_ms(),
            push_gateway_url: None,
        }
    }
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            endpoint: None,
            sample_rate: default_trace_sample_rate(),
            service_name: default_service_name(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            format: default_log_format(),
            audit: default_true(),
            retention_days: default_log_retention_days(),
        }
    }
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            endpoint: default_health_endpoint(),
            readiness_endpoint: default_readiness_endpoint(),
            interval_ms: default_health_interval_ms(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let config = MCPConfig::default();
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.websocket_port, 8081);
        assert_eq!(config.protocol.version, "1.0");
    }

    #[test]
    fn test_config_validation() {
        let mut config = MCPConfig::default();

        // Valid configuration should pass
        config.database.url = "postgresql://test:test@localhost/test".to_string();
        config.temporal.host = "localhost".to_string();
        config.security.tls.enabled = false; // Disable TLS for test

        assert!(config.validate().is_ok());

        // Invalid configuration should fail
        config.database.url = String::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_socket_addresses() {
        let config = MCPConfig::default();

        let server_addr = config.server_address();
        assert_eq!(server_addr.port(), 8080);

        let ws_addr = config.websocket_address();
        assert_eq!(ws_addr.port(), 8081);
    }

    #[test]
    fn test_timeout_durations() {
        let config = MCPConfig::default();

        assert_eq!(config.connection_timeout(), Duration::from_millis(30000));
        assert_eq!(config.read_timeout(), Duration::from_millis(60000));
        assert_eq!(config.write_timeout(), Duration::from_millis(60000));
    }

    #[test]
    fn test_config_from_file() {
        let temp_dir = tempdir().unwrap();
        let config_file = temp_dir.path().join("config.yaml");

        let config_content = r#"
server:
  host: "127.0.0.1"
  port: 9080
  websocket_port: 9081
protocol:
  version: "1.1"
database:
  url: "postgresql://test:test@localhost/test"
temporal:
  host: "temporal.example.com"
  port: 7233
  namespace: "test"
"#;

        fs::write(&config_file, config_content).unwrap();

        std::env::set_var("MCP_CONFIG_FILE", config_file.to_str().unwrap());

        let config = MCPConfig::load().unwrap();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 9080);
        assert_eq!(config.protocol.version, "1.1");
        assert_eq!(config.temporal.host, "temporal.example.com");

        std::env::remove_var("MCP_CONFIG_FILE");
    }

    #[test]
    fn test_config_from_env() {
        std::env::set_var("MCP_SERVER__PORT", "9090");
        std::env::set_var("MCP_PROTOCOL__VERSION", "2.0");
        std::env::set_var("MCP_DATABASE__URL", "postgresql://env:env@localhost/env");
        std::env::set_var("MCP_TEMPORAL__HOST", "temporal.env.com");

        let config = MCPConfig::load().unwrap();
        assert_eq!(config.server.port, 9090);
        assert_eq!(config.protocol.version, "2.0");
        assert_eq!(config.database.url, "postgresql://env:env@localhost/env");
        assert_eq!(config.temporal.host, "temporal.env.com");

        std::env::remove_var("MCP_SERVER__PORT");
        std::env::remove_var("MCP_PROTOCOL__VERSION");
        std::env::remove_var("MCP_DATABASE__URL");
        std::env::remove_var("MCP_TEMPORAL__HOST");
    }
}
