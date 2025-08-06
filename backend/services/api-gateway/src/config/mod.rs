//! ADX CORE - API Gateway Configuration
//!
//! Configuration management for the API Gateway including routing,
//! rate limiting, load balancing, and service discovery settings.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::time::Duration;

pub mod routing;
pub mod security;
pub mod services;

pub use routing::RoutingConfig;
pub use security::SecurityConfig;
pub use services::ServicesConfig;

/// Main configuration structure for the API Gateway
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration
    pub server: ServerConfig,
    /// Routing configuration
    pub routing: RoutingConfig,
    /// Security configuration
    pub security: SecurityConfig,
    /// Services configuration
    pub services: ServicesConfig,
    /// Rate limiting configuration
    pub rate_limiting: RateLimitingConfig,
    /// Load balancing configuration
    pub load_balancing: LoadBalancingConfig,
    /// Circuit breaker configuration
    pub circuit_breaker: CircuitBreakerConfig,
    /// Proxy configuration
    pub proxy: ProxyConfig,
    /// Monitoring configuration
    pub monitoring: MonitoringConfig,
    /// Logging configuration
    pub logging: LoggingConfig,
    /// Caching configuration
    pub caching: CachingConfig,
    /// SSL/TLS configuration
    pub ssl: SslConfig,
    /// Feature flags
    pub features: FeatureFlags,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        Ok(Config {
            server: ServerConfig::from_env()?,
            routing: RoutingConfig::from_env()?,
            security: SecurityConfig::from_env()?,
            services: ServicesConfig::from_env()?,
            rate_limiting: RateLimitingConfig::from_env()?,
            load_balancing: LoadBalancingConfig::from_env()?,
            circuit_breaker: CircuitBreakerConfig::from_env()?,
            proxy: ProxyConfig::from_env()?,
            monitoring: MonitoringConfig::from_env()?,
            logging: LoggingConfig::from_env()?,
            caching: CachingConfig::from_env()?,
            ssl: SslConfig::from_env()?,
            features: FeatureFlags::from_env()?,
        })
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<()> {
        self.server.validate()?;
        self.routing.validate()?;
        self.security.validate()?;
        self.services.validate()?;
        self.rate_limiting.validate()?;
        self.load_balancing.validate()?;
        self.circuit_breaker.validate()?;
        self.proxy.validate()?;
        self.ssl.validate()?;
        Ok(())
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server port
    pub port: u16,
    /// Bind address
    pub host: String,
    /// Maximum concurrent connections
    pub max_connections: usize,
    /// Keep-alive timeout in seconds
    pub keep_alive_timeout: u64,
    /// Request timeout in seconds
    pub request_timeout: u64,
    /// Whether to enable HTTP/2
    pub enable_http2: bool,
    /// Whether to enable WebSocket support
    pub enable_websockets: bool,
    /// Maximum request body size in bytes
    pub max_request_body_size: usize,
    /// Server name for SNI
    pub server_name: Option<String>,
}

impl ServerConfig {
    pub fn from_env() -> Result<Self> {
        Ok(ServerConfig {
            port: env::var("GATEWAY_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()?,
            host: env::var("GATEWAY_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            max_connections: env::var("MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()?,
            keep_alive_timeout: env::var("KEEP_ALIVE_TIMEOUT")
                .unwrap_or_else(|_| "75".to_string())
                .parse()?,
            request_timeout: env::var("REQUEST_TIMEOUT")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
            enable_http2: env::var("ENABLE_HTTP2")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_websockets: env::var("ENABLE_WEBSOCKETS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            max_request_body_size: env::var("MAX_REQUEST_BODY_SIZE")
                .unwrap_or_else(|_| "10485760".to_string()) // 10MB
                .parse()?,
            server_name: env::var("SERVER_NAME").ok(),
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.port == 0 {
            anyhow::bail!("Server port cannot be 0");
        }
        if self.max_connections == 0 {
            anyhow::bail!("Max connections must be greater than 0");
        }
        if self.max_request_body_size == 0 {
            anyhow::bail!("Max request body size must be greater than 0");
        }
        Ok(())
    }
}

/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitingConfig {
    /// Whether rate limiting is enabled
    pub enabled: bool,
    /// Global rate limit (requests per second)
    pub global_rate_limit: u32,
    /// Per-IP rate limit (requests per second)
    pub per_ip_rate_limit: u32,
    /// Per-user rate limit (requests per second)
    pub per_user_rate_limit: u32,
    /// Per-service rate limit (requests per second)
    pub per_service_rate_limit: u32,
    /// Rate limit window duration in seconds
    pub window_duration: u64,
    /// Burst allowance
    pub burst_size: u32,
    /// Rate limiting algorithm (token_bucket, sliding_window, fixed_window)
    pub algorithm: String,
    /// Redis URL for distributed rate limiting
    pub redis_url: Option<String>,
    /// Rate limit storage type (memory, redis)
    pub storage_type: String,
    /// Custom rate limits per path pattern
    pub custom_limits: HashMap<String, u32>,
}

impl RateLimitingConfig {
    pub fn from_env() -> Result<Self> {
        let custom_limits_str = env::var("CUSTOM_RATE_LIMITS").unwrap_or_default();
        let custom_limits = if custom_limits_str.is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&custom_limits_str).unwrap_or_default()
        };

        Ok(RateLimitingConfig {
            enabled: env::var("RATE_LIMITING_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            global_rate_limit: env::var("GLOBAL_RATE_LIMIT")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()?,
            per_ip_rate_limit: env::var("PER_IP_RATE_LIMIT")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            per_user_rate_limit: env::var("PER_USER_RATE_LIMIT")
                .unwrap_or_else(|_| "200".to_string())
                .parse()?,
            per_service_rate_limit: env::var("PER_SERVICE_RATE_LIMIT")
                .unwrap_or_else(|_| "500".to_string())
                .parse()?,
            window_duration: env::var("RATE_LIMIT_WINDOW")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            burst_size: env::var("RATE_LIMIT_BURST")
                .unwrap_or_else(|_| "20".to_string())
                .parse()?,
            algorithm: env::var("RATE_LIMIT_ALGORITHM")
                .unwrap_or_else(|_| "token_bucket".to_string()),
            redis_url: env::var("REDIS_URL").ok(),
            storage_type: env::var("RATE_LIMIT_STORAGE").unwrap_or_else(|_| "memory".to_string()),
            custom_limits,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.enabled {
            match self.algorithm.as_str() {
                "token_bucket" | "sliding_window" | "fixed_window" => {}
                _ => anyhow::bail!("Invalid rate limiting algorithm: {}", self.algorithm),
            }

            match self.storage_type.as_str() {
                "memory" | "redis" => {}
                _ => anyhow::bail!("Invalid rate limit storage type: {}", self.storage_type),
            }

            if self.storage_type == "redis" && self.redis_url.is_none() {
                anyhow::bail!("Redis URL required when using Redis storage for rate limiting");
            }
        }
        Ok(())
    }
}

/// Load balancing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadBalancingConfig {
    /// Load balancing algorithm (round_robin, least_connections, weighted_round_robin, ip_hash)
    pub algorithm: String,
    /// Health check interval in seconds
    pub health_check_interval: u64,
    /// Health check timeout in seconds
    pub health_check_timeout: u64,
    /// Health check path
    pub health_check_path: String,
    /// Number of consecutive failures before marking unhealthy
    pub unhealthy_threshold: u32,
    /// Number of consecutive successes before marking healthy
    pub healthy_threshold: u32,
    /// Whether to enable passive health checks
    pub passive_health_checks: bool,
    /// Maximum retries for failed requests
    pub max_retries: u32,
    /// Retry delay in milliseconds
    pub retry_delay_ms: u64,
    /// Connection pooling settings
    pub connection_pool_size: usize,
    /// Idle connection timeout in seconds
    pub idle_connection_timeout: u64,
}

impl LoadBalancingConfig {
    pub fn from_env() -> Result<Self> {
        Ok(LoadBalancingConfig {
            algorithm: env::var("LOAD_BALANCING_ALGORITHM")
                .unwrap_or_else(|_| "round_robin".to_string()),
            health_check_interval: env::var("HEALTH_CHECK_INTERVAL")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
            health_check_timeout: env::var("HEALTH_CHECK_TIMEOUT")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            health_check_path: env::var("HEALTH_CHECK_PATH")
                .unwrap_or_else(|_| "/health".to_string()),
            unhealthy_threshold: env::var("UNHEALTHY_THRESHOLD")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            healthy_threshold: env::var("HEALTHY_THRESHOLD")
                .unwrap_or_else(|_| "2".to_string())
                .parse()?,
            passive_health_checks: env::var("PASSIVE_HEALTH_CHECKS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            max_retries: env::var("MAX_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            retry_delay_ms: env::var("RETRY_DELAY_MS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            connection_pool_size: env::var("CONNECTION_POOL_SIZE")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            idle_connection_timeout: env::var("IDLE_CONNECTION_TIMEOUT")
                .unwrap_or_else(|_| "300".to_string())
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        match self.algorithm.as_str() {
            "round_robin" | "least_connections" | "weighted_round_robin" | "ip_hash" => {}
            _ => anyhow::bail!("Invalid load balancing algorithm: {}", self.algorithm),
        }

        if self.unhealthy_threshold == 0 {
            anyhow::bail!("Unhealthy threshold must be greater than 0");
        }

        if self.healthy_threshold == 0 {
            anyhow::bail!("Healthy threshold must be greater than 0");
        }

        Ok(())
    }
}

/// Circuit breaker configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircuitBreakerConfig {
    /// Whether circuit breaker is enabled
    pub enabled: bool,
    /// Failure threshold percentage (0-100)
    pub failure_threshold: f64,
    /// Minimum number of requests before circuit breaker can trip
    pub minimum_requests: u32,
    /// Duration in seconds to wait before attempting to close circuit
    pub recovery_timeout: u64,
    /// Duration in seconds for the evaluation window
    pub evaluation_window: u64,
    /// Whether to enable half-open state
    pub half_open_enabled: bool,
    /// Maximum requests allowed in half-open state
    pub half_open_max_requests: u32,
    /// Success threshold in half-open state to close circuit
    pub half_open_success_threshold: u32,
}

impl CircuitBreakerConfig {
    pub fn from_env() -> Result<Self> {
        Ok(CircuitBreakerConfig {
            enabled: env::var("CIRCUIT_BREAKER_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            failure_threshold: env::var("CIRCUIT_BREAKER_FAILURE_THRESHOLD")
                .unwrap_or_else(|_| "50.0".to_string())
                .parse()?,
            minimum_requests: env::var("CIRCUIT_BREAKER_MIN_REQUESTS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
            recovery_timeout: env::var("CIRCUIT_BREAKER_RECOVERY_TIMEOUT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            evaluation_window: env::var("CIRCUIT_BREAKER_EVALUATION_WINDOW")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            half_open_enabled: env::var("CIRCUIT_BREAKER_HALF_OPEN")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            half_open_max_requests: env::var("CIRCUIT_BREAKER_HALF_OPEN_MAX_REQUESTS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            half_open_success_threshold: env::var("CIRCUIT_BREAKER_HALF_OPEN_SUCCESS_THRESHOLD")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.enabled {
            if self.failure_threshold < 0.0 || self.failure_threshold > 100.0 {
                anyhow::bail!("Failure threshold must be between 0 and 100");
            }

            if self.minimum_requests == 0 {
                anyhow::bail!("Minimum requests must be greater than 0");
            }

            if self.half_open_enabled && self.half_open_max_requests == 0 {
                anyhow::bail!("Half-open max requests must be greater than 0");
            }
        }
        Ok(())
    }
}

/// Proxy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    /// Request timeout in seconds
    pub timeout_seconds: u64,
    /// Connection timeout in seconds
    pub connect_timeout_seconds: u64,
    /// Maximum idle connections per host
    pub max_idle_connections: usize,
    /// Idle timeout in seconds
    pub idle_timeout_seconds: u64,
    /// Whether to preserve host header
    pub preserve_host_header: bool,
    /// Whether to add X-Forwarded-* headers
    pub add_forwarded_headers: bool,
    /// Whether to remove hop-by-hop headers
    pub remove_hop_headers: bool,
    /// Custom headers to add to upstream requests
    pub upstream_headers: HashMap<String, String>,
    /// Custom headers to add to downstream responses
    pub downstream_headers: HashMap<String, String>,
    /// Buffer size for streaming responses
    pub buffer_size: usize,
}

impl ProxyConfig {
    pub fn from_env() -> Result<Self> {
        let upstream_headers_str = env::var("UPSTREAM_HEADERS").unwrap_or_default();
        let upstream_headers = if upstream_headers_str.is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&upstream_headers_str).unwrap_or_default()
        };

        let downstream_headers_str = env::var("DOWNSTREAM_HEADERS").unwrap_or_default();
        let downstream_headers = if downstream_headers_str.is_empty() {
            HashMap::new()
        } else {
            serde_json::from_str(&downstream_headers_str).unwrap_or_default()
        };

        Ok(ProxyConfig {
            timeout_seconds: env::var("PROXY_TIMEOUT")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
            connect_timeout_seconds: env::var("PROXY_CONNECT_TIMEOUT")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
            max_idle_connections: env::var("PROXY_MAX_IDLE_CONNECTIONS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            idle_timeout_seconds: env::var("PROXY_IDLE_TIMEOUT")
                .unwrap_or_else(|_| "90".to_string())
                .parse()?,
            preserve_host_header: env::var("PRESERVE_HOST_HEADER")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            add_forwarded_headers: env::var("ADD_FORWARDED_HEADERS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            remove_hop_headers: env::var("REMOVE_HOP_HEADERS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            upstream_headers,
            downstream_headers,
            buffer_size: env::var("PROXY_BUFFER_SIZE")
                .unwrap_or_else(|_| "8192".to_string())
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.timeout_seconds == 0 {
            anyhow::bail!("Proxy timeout must be greater than 0");
        }

        if self.connect_timeout_seconds == 0 {
            anyhow::bail!("Proxy connect timeout must be greater than 0");
        }

        if self.buffer_size == 0 {
            anyhow::bail!("Proxy buffer size must be greater than 0");
        }

        Ok(())
    }
}

/// Monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// Whether monitoring is enabled
    pub enabled: bool,
    /// Metrics collection interval in seconds
    pub metrics_interval: u64,
    /// Prometheus metrics endpoint
    pub prometheus_endpoint: String,
    /// Whether to enable request tracing
    pub enable_tracing: bool,
    /// Jaeger agent endpoint
    pub jaeger_endpoint: Option<String>,
    /// Sampling rate for tracing (0.0 to 1.0)
    pub trace_sampling_rate: f64,
    /// Whether to log slow requests
    pub log_slow_requests: bool,
    /// Slow request threshold in milliseconds
    pub slow_request_threshold_ms: u64,
    /// Whether to collect detailed metrics
    pub detailed_metrics: bool,
}

impl MonitoringConfig {
    pub fn from_env() -> Result<Self> {
        Ok(MonitoringConfig {
            enabled: env::var("MONITORING_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            metrics_interval: env::var("METRICS_INTERVAL")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            prometheus_endpoint: env::var("PROMETHEUS_ENDPOINT")
                .unwrap_or_else(|_| "/metrics".to_string()),
            enable_tracing: env::var("ENABLE_TRACING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            jaeger_endpoint: env::var("JAEGER_ENDPOINT").ok(),
            trace_sampling_rate: env::var("TRACE_SAMPLING_RATE")
                .unwrap_or_else(|_| "0.1".to_string())
                .parse()?,
            log_slow_requests: env::var("LOG_SLOW_REQUESTS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            slow_request_threshold_ms: env::var("SLOW_REQUEST_THRESHOLD_MS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()?,
            detailed_metrics: env::var("DETAILED_METRICS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
        })
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    /// Log format (json, text)
    pub format: String,
    /// Whether to log request details
    pub log_requests: bool,
    /// Whether to log response details
    pub log_responses: bool,
    /// Whether to log request/response bodies
    pub log_bodies: bool,
    /// Maximum body size to log
    pub max_body_size: usize,
    /// Log file path (optional)
    pub file_path: Option<String>,
    /// Whether to rotate log files
    pub rotate_logs: bool,
    /// Maximum log file size in MB
    pub max_file_size_mb: u64,
    /// Number of old log files to keep
    pub max_files: u32,
}

impl LoggingConfig {
    pub fn from_env() -> Result<Self> {
        Ok(LoggingConfig {
            level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            format: env::var("LOG_FORMAT").unwrap_or_else(|_| "json".to_string()),
            log_requests: env::var("LOG_REQUESTS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            log_responses: env::var("LOG_RESPONSES")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            log_bodies: env::var("LOG_BODIES")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            max_body_size: env::var("LOG_MAX_BODY_SIZE")
                .unwrap_or_else(|_| "1024".to_string())
                .parse()?,
            file_path: env::var("LOG_FILE_PATH").ok(),
            rotate_logs: env::var("ROTATE_LOGS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            max_file_size_mb: env::var("LOG_MAX_FILE_SIZE_MB")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            max_files: env::var("LOG_MAX_FILES")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
        })
    }
}

/// Caching configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachingConfig {
    /// Whether caching is enabled
    pub enabled: bool,
    /// Cache type (memory, redis)
    pub cache_type: String,
    /// Redis URL for distributed caching
    pub redis_url: Option<String>,
    /// Default TTL in seconds
    pub default_ttl: u64,
    /// Maximum cache size in MB
    pub max_size_mb: u64,
    /// Whether to enable response caching
    pub response_caching: bool,
    /// Cache key prefix
    pub key_prefix: String,
    /// Whether to compress cached values
    pub compress_values: bool,
}

impl CachingConfig {
    pub fn from_env() -> Result<Self> {
        Ok(CachingConfig {
            enabled: env::var("CACHING_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            cache_type: env::var("CACHE_TYPE").unwrap_or_else(|_| "memory".to_string()),
            redis_url: env::var("CACHE_REDIS_URL").ok(),
            default_ttl: env::var("CACHE_DEFAULT_TTL")
                .unwrap_or_else(|_| "300".to_string())
                .parse()?,
            max_size_mb: env::var("CACHE_MAX_SIZE_MB")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            response_caching: env::var("RESPONSE_CACHING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            key_prefix: env::var("CACHE_KEY_PREFIX").unwrap_or_else(|_| "adx-gateway".to_string()),
            compress_values: env::var("CACHE_COMPRESS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
        })
    }
}

/// SSL/TLS configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SslConfig {
    /// Whether SSL is enabled
    pub enabled: bool,
    /// Certificate file path
    pub cert_file: Option<String>,
    /// Private key file path
    pub key_file: Option<String>,
    /// CA certificate file path
    pub ca_file: Option<String>,
    /// Whether to verify client certificates
    pub verify_client: bool,
    /// Minimum TLS version (1.2, 1.3)
    pub min_version: String,
    /// Maximum TLS version (1.2, 1.3)
    pub max_version: String,
    /// Cipher suites to allow
    pub cipher_suites: Vec<String>,
    /// Whether to enable HSTS
    pub enable_hsts: bool,
    /// HSTS max age in seconds
    pub hsts_max_age: u64,
}

impl SslConfig {
    pub fn from_env() -> Result<Self> {
        let cipher_suites_str = env::var("SSL_CIPHER_SUITES").unwrap_or_default();
        let cipher_suites = if cipher_suites_str.is_empty() {
            Vec::new()
        } else {
            cipher_suites_str
                .split(',')
                .map(|s| s.trim().to_string())
                .collect()
        };

        Ok(SslConfig {
            enabled: env::var("SSL_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            cert_file: env::var("SSL_CERT_FILE").ok(),
            key_file: env::var("SSL_KEY_FILE").ok(),
            ca_file: env::var("SSL_CA_FILE").ok(),
            verify_client: env::var("SSL_VERIFY_CLIENT")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            min_version: env::var("SSL_MIN_VERSION").unwrap_or_else(|_| "1.2".to_string()),
            max_version: env::var("SSL_MAX_VERSION").unwrap_or_else(|_| "1.3".to_string()),
            cipher_suites,
            enable_hsts: env::var("SSL_ENABLE_HSTS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            hsts_max_age: env::var("SSL_HSTS_MAX_AGE")
                .unwrap_or_else(|_| "31536000".to_string()) // 1 year
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.enabled {
            if self.cert_file.is_none() {
                anyhow::bail!("SSL certificate file is required when SSL is enabled");
            }
            if self.key_file.is_none() {
                anyhow::bail!("SSL private key file is required when SSL is enabled");
            }

            match self.min_version.as_str() {
                "1.2" | "1.3" => {}
                _ => anyhow::bail!("Invalid SSL minimum version: {}", self.min_version),
            }

            match self.max_version.as_str() {
                "1.2" | "1.3" => {}
                _ => anyhow::bail!("Invalid SSL maximum version: {}", self.max_version),
            }
        }
        Ok(())
    }
}

/// Feature flags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlags {
    /// Enable request/response logging
    pub enable_request_logging: bool,
    /// Enable metrics collection
    pub enable_metrics: bool,
    /// Enable distributed tracing
    pub enable_tracing: bool,
    /// Enable rate limiting
    pub enable_rate_limiting: bool,
    /// Enable authentication
    pub enable_authentication: bool,
    /// Enable load balancing
    pub enable_load_balancing: bool,
    /// Enable circuit breaker
    pub enable_circuit_breaker: bool,
    /// Enable caching
    pub enable_caching: bool,
    /// Enable compression
    pub enable_compression: bool,
    /// Enable WebSocket proxying
    pub enable_websocket_proxy: bool,
    /// Enable admin interface
    pub enable_admin_interface: bool,
    /// Enable development mode
    pub development_mode: bool,
}

impl FeatureFlags {
    pub fn from_env() -> Result<Self> {
        Ok(FeatureFlags {
            enable_request_logging: env::var("ENABLE_REQUEST_LOGGING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_metrics: env::var("ENABLE_METRICS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_tracing: env::var("ENABLE_TRACING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_rate_limiting: env::var("ENABLE_RATE_LIMITING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_authentication: env::var("ENABLE_AUTHENTICATION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_load_balancing: env::var("ENABLE_LOAD_BALANCING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_circuit_breaker: env::var("ENABLE_CIRCUIT_BREAKER")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_caching: env::var("ENABLE_CACHING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_compression: env::var("ENABLE_COMPRESSION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_websocket_proxy: env::var("ENABLE_WEBSOCKET_PROXY")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_admin_interface: env::var("ENABLE_ADMIN_INTERFACE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            development_mode: env::var("DEVELOPMENT_MODE")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
        })
    }
}
