//! Temporal configuration for ADX CORE Authentication Service
//!
//! This module handles Temporal-specific configuration including:
//! - Temporal server connection settings
//! - Worker configuration
//! - Workflow and activity settings
//! - Namespace and task queue configuration
//! - Retry policies and timeouts

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Temporal configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TemporalConfig {
    /// Temporal server host
    pub host: String,

    /// Temporal server port
    pub port: u16,

    /// Temporal namespace
    pub namespace: String,

    /// Worker configuration
    pub worker: WorkerConfig,

    /// Connection settings
    pub connection: ConnectionConfig,

    /// Default workflow settings
    pub workflow_defaults: WorkflowDefaults,

    /// Default activity settings
    pub activity_defaults: ActivityDefaults,

    /// Retry policies
    pub retry_policies: RetryPolicies,

    /// Monitoring configuration
    pub monitoring: TemporalMonitoringConfig,
}

/// Worker configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkerConfig {
    /// Task queue name for auth workflows
    pub task_queue: String,

    /// Maximum concurrent workflow executions
    pub max_concurrent_workflows: usize,

    /// Maximum concurrent activity executions
    pub max_concurrent_activities: usize,

    /// Maximum concurrent local activities
    pub max_concurrent_local_activities: usize,

    /// Worker identity
    pub identity: Option<String>,

    /// Enable worker versioning
    pub enable_versioning: bool,

    /// Build ID for worker versioning
    pub build_id: Option<String>,

    /// Worker shutdown timeout
    pub shutdown_timeout: Duration,

    /// Sticky execution settings
    pub sticky_execution: StickyExecutionConfig,

    /// Workflow cache configuration
    pub workflow_cache: WorkflowCacheConfig,
}

/// Connection configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConnectionConfig {
    /// Connection timeout
    pub connection_timeout: Duration,

    /// Keep alive interval
    pub keep_alive_interval: Duration,

    /// Keep alive timeout
    pub keep_alive_timeout: Duration,

    /// Maximum number of connection retries
    pub max_retries: u32,

    /// Initial retry delay
    pub initial_retry_delay: Duration,

    /// Maximum retry delay
    pub max_retry_delay: Duration,

    /// Retry backoff coefficient
    pub backoff_coefficient: f64,

    /// Enable TLS
    pub enable_tls: bool,

    /// TLS configuration
    pub tls: Option<TlsConfig>,

    /// Compression settings
    pub compression: CompressionConfig,
}

/// TLS configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TlsConfig {
    /// Server name for TLS verification
    pub server_name: Option<String>,

    /// Client certificate path
    pub client_cert_path: Option<String>,

    /// Client private key path
    pub client_key_path: Option<String>,

    /// CA certificate path
    pub ca_cert_path: Option<String>,

    /// Disable certificate verification
    pub insecure_skip_verify: bool,
}

/// Compression configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CompressionConfig {
    /// Enable compression
    pub enabled: bool,

    /// Compression algorithm
    pub algorithm: String,

    /// Compression level
    pub level: u32,
}

/// Workflow defaults
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowDefaults {
    /// Default workflow execution timeout
    pub execution_timeout: Duration,

    /// Default workflow run timeout
    pub run_timeout: Duration,

    /// Default workflow task timeout
    pub task_timeout: Duration,

    /// Default retry policy
    pub retry_policy: RetryPolicy,

    /// Default cron schedule
    pub cron_schedule: Option<String>,

    /// Default search attributes
    pub search_attributes: std::collections::HashMap<String, String>,

    /// Default memo
    pub memo: std::collections::HashMap<String, String>,
}

/// Activity defaults
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActivityDefaults {
    /// Default activity schedule-to-close timeout
    pub schedule_to_close_timeout: Duration,

    /// Default activity schedule-to-start timeout
    pub schedule_to_start_timeout: Duration,

    /// Default activity start-to-close timeout
    pub start_to_close_timeout: Duration,

    /// Default activity heartbeat timeout
    pub heartbeat_timeout: Duration,

    /// Default retry policy
    pub retry_policy: RetryPolicy,

    /// Default activity type prefix
    pub type_prefix: String,
}

/// Retry policy configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetryPolicy {
    /// Initial retry interval
    pub initial_interval: Duration,

    /// Retry backoff coefficient
    pub backoff_coefficient: f64,

    /// Maximum retry interval
    pub maximum_interval: Duration,

    /// Maximum number of attempts
    pub maximum_attempts: u32,

    /// Non-retryable error types
    pub non_retryable_error_types: Vec<String>,
}

/// Retry policies for different operations
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetryPolicies {
    /// Retry policy for user onboarding workflow
    pub user_onboarding: RetryPolicy,

    /// Retry policy for password reset workflow
    pub password_reset: RetryPolicy,

    /// Retry policy for session management workflow
    pub session_management: RetryPolicy,

    /// Retry policy for email activities
    pub email_activities: RetryPolicy,

    /// Retry policy for database activities
    pub database_activities: RetryPolicy,

    /// Retry policy for external API activities
    pub external_api_activities: RetryPolicy,
}

/// Sticky execution configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StickyExecutionConfig {
    /// Enable sticky execution
    pub enabled: bool,

    /// Sticky schedule-to-start timeout
    pub schedule_to_start_timeout: Duration,

    /// Maximum cache size
    pub max_cache_size: usize,
}

/// Workflow cache configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowCacheConfig {
    /// Maximum number of cached workflows
    pub max_workflows: usize,

    /// Workflow cache TTL
    pub ttl: Duration,

    /// Enable cache metrics
    pub enable_metrics: bool,
}

/// Temporal monitoring configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TemporalMonitoringConfig {
    /// Enable metrics collection
    pub enable_metrics: bool,

    /// Metrics prefix
    pub metrics_prefix: String,

    /// Enable workflow execution metrics
    pub enable_workflow_metrics: bool,

    /// Enable activity execution metrics
    pub enable_activity_metrics: bool,

    /// Enable worker metrics
    pub enable_worker_metrics: bool,

    /// Metrics export interval
    pub metrics_export_interval: Duration,
}

impl TemporalConfig {
    /// Create a new Temporal configuration with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate Temporal configuration
    pub fn validate(&self) -> Result<()> {
        // Validate host and port
        if self.host.is_empty() {
            anyhow::bail!("Temporal host cannot be empty");
        }

        if self.port == 0 {
            anyhow::bail!("Temporal port cannot be 0");
        }

        // Validate namespace
        if self.namespace.is_empty() {
            anyhow::bail!("Temporal namespace cannot be empty");
        }

        // Validate worker configuration
        self.worker.validate()?;

        // Validate connection configuration
        self.connection.validate()?;

        // Validate workflow defaults
        self.workflow_defaults.validate()?;

        // Validate activity defaults
        self.activity_defaults.validate()?;

        Ok(())
    }

    /// Get Temporal server URL
    pub fn get_server_url(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// Get worker identity
    pub fn get_worker_identity(&self) -> String {
        self.worker
            .identity
            .clone()
            .unwrap_or_else(|| format!("auth-worker-{}", uuid::Uuid::new_v4()))
    }

    /// Check if TLS is enabled
    pub fn is_tls_enabled(&self) -> bool {
        self.connection.enable_tls
    }
}

impl WorkerConfig {
    /// Validate worker configuration
    pub fn validate(&self) -> Result<()> {
        if self.task_queue.is_empty() {
            anyhow::bail!("Worker task queue cannot be empty");
        }

        if self.max_concurrent_workflows == 0 {
            anyhow::bail!("Maximum concurrent workflows must be greater than 0");
        }

        if self.max_concurrent_activities == 0 {
            anyhow::bail!("Maximum concurrent activities must be greater than 0");
        }

        if self.max_concurrent_local_activities == 0 {
            anyhow::bail!("Maximum concurrent local activities must be greater than 0");
        }

        Ok(())
    }
}

impl ConnectionConfig {
    /// Validate connection configuration
    pub fn validate(&self) -> Result<()> {
        if self.connection_timeout.as_secs() == 0 {
            anyhow::bail!("Connection timeout must be greater than 0");
        }

        if self.backoff_coefficient <= 1.0 {
            anyhow::bail!("Backoff coefficient must be greater than 1.0");
        }

        if self.max_retry_delay < self.initial_retry_delay {
            anyhow::bail!(
                "Maximum retry delay must be greater than or equal to initial retry delay"
            );
        }

        Ok(())
    }
}

impl WorkflowDefaults {
    /// Validate workflow defaults
    pub fn validate(&self) -> Result<()> {
        if self.execution_timeout.as_secs() == 0 {
            anyhow::bail!("Workflow execution timeout must be greater than 0");
        }

        if self.task_timeout.as_secs() == 0 {
            anyhow::bail!("Workflow task timeout must be greater than 0");
        }

        self.retry_policy.validate()?;

        Ok(())
    }
}

impl ActivityDefaults {
    /// Validate activity defaults
    pub fn validate(&self) -> Result<()> {
        if self.schedule_to_close_timeout.as_secs() == 0 {
            anyhow::bail!("Activity schedule-to-close timeout must be greater than 0");
        }

        if self.start_to_close_timeout.as_secs() == 0 {
            anyhow::bail!("Activity start-to-close timeout must be greater than 0");
        }

        self.retry_policy.validate()?;

        Ok(())
    }
}

impl RetryPolicy {
    /// Validate retry policy
    pub fn validate(&self) -> Result<()> {
        if self.initial_interval.as_secs() == 0 {
            anyhow::bail!("Initial retry interval must be greater than 0");
        }

        if self.backoff_coefficient <= 1.0 {
            anyhow::bail!("Backoff coefficient must be greater than 1.0");
        }

        if self.maximum_interval < self.initial_interval {
            anyhow::bail!(
                "Maximum retry interval must be greater than or equal to initial interval"
            );
        }

        if self.maximum_attempts == 0 {
            anyhow::bail!("Maximum retry attempts must be greater than 0");
        }

        Ok(())
    }
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 7233,
            namespace: "default".to_string(),
            worker: WorkerConfig::default(),
            connection: ConnectionConfig::default(),
            workflow_defaults: WorkflowDefaults::default(),
            activity_defaults: ActivityDefaults::default(),
            retry_policies: RetryPolicies::default(),
            monitoring: TemporalMonitoringConfig::default(),
        }
    }
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            task_queue: "auth-task-queue".to_string(),
            max_concurrent_workflows: 100,
            max_concurrent_activities: 100,
            max_concurrent_local_activities: 100,
            identity: None,
            enable_versioning: false,
            build_id: None,
            shutdown_timeout: Duration::from_secs(30),
            sticky_execution: StickyExecutionConfig::default(),
            workflow_cache: WorkflowCacheConfig::default(),
        }
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            connection_timeout: Duration::from_secs(30),
            keep_alive_interval: Duration::from_secs(30),
            keep_alive_timeout: Duration::from_secs(5),
            max_retries: 3,
            initial_retry_delay: Duration::from_secs(1),
            max_retry_delay: Duration::from_secs(60),
            backoff_coefficient: 2.0,
            enable_tls: false,
            tls: None,
            compression: CompressionConfig::default(),
        }
    }
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            algorithm: "gzip".to_string(),
            level: 6,
        }
    }
}

impl Default for WorkflowDefaults {
    fn default() -> Self {
        Self {
            execution_timeout: Duration::from_secs(3600), // 1 hour
            run_timeout: Duration::from_secs(1800),       // 30 minutes
            task_timeout: Duration::from_secs(10),
            retry_policy: RetryPolicy::default(),
            cron_schedule: None,
            search_attributes: std::collections::HashMap::new(),
            memo: std::collections::HashMap::new(),
        }
    }
}

impl Default for ActivityDefaults {
    fn default() -> Self {
        Self {
            schedule_to_close_timeout: Duration::from_secs(300), // 5 minutes
            schedule_to_start_timeout: Duration::from_secs(60),  // 1 minute
            start_to_close_timeout: Duration::from_secs(240),    // 4 minutes
            heartbeat_timeout: Duration::from_secs(30),
            retry_policy: RetryPolicy::default(),
            type_prefix: "auth".to_string(),
        }
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            initial_interval: Duration::from_secs(1),
            backoff_coefficient: 2.0,
            maximum_interval: Duration::from_secs(60),
            maximum_attempts: 3,
            non_retryable_error_types: vec![
                "ValidationError".to_string(),
                "AuthenticationError".to_string(),
                "AuthorizationError".to_string(),
            ],
        }
    }
}

impl Default for RetryPolicies {
    fn default() -> Self {
        Self {
            user_onboarding: RetryPolicy {
                maximum_attempts: 5,
                initial_interval: Duration::from_secs(2),
                maximum_interval: Duration::from_secs(120),
                backoff_coefficient: 2.0,
                non_retryable_error_types: vec![
                    "ValidationError".to_string(),
                    "DuplicateUserError".to_string(),
                ],
            },
            password_reset: RetryPolicy {
                maximum_attempts: 3,
                initial_interval: Duration::from_secs(1),
                maximum_interval: Duration::from_secs(30),
                backoff_coefficient: 2.0,
                non_retryable_error_types: vec![
                    "UserNotFoundError".to_string(),
                    "InvalidTokenError".to_string(),
                ],
            },
            session_management: RetryPolicy {
                maximum_attempts: 3,
                initial_interval: Duration::from_secs(1),
                maximum_interval: Duration::from_secs(10),
                backoff_coefficient: 1.5,
                non_retryable_error_types: vec![
                    "InvalidSessionError".to_string(),
                    "ExpiredSessionError".to_string(),
                ],
            },
            email_activities: RetryPolicy {
                maximum_attempts: 5,
                initial_interval: Duration::from_secs(5),
                maximum_interval: Duration::from_secs(300),
                backoff_coefficient: 2.0,
                non_retryable_error_types: vec![
                    "InvalidEmailError".to_string(),
                    "BlacklistedEmailError".to_string(),
                ],
            },
            database_activities: RetryPolicy {
                maximum_attempts: 3,
                initial_interval: Duration::from_secs(1),
                maximum_interval: Duration::from_secs(30),
                backoff_coefficient: 2.0,
                non_retryable_error_types: vec![
                    "ConstraintViolationError".to_string(),
                    "SerializationError".to_string(),
                ],
            },
            external_api_activities: RetryPolicy {
                maximum_attempts: 5,
                initial_interval: Duration::from_secs(2),
                maximum_interval: Duration::from_secs(120),
                backoff_coefficient: 2.0,
                non_retryable_error_types: vec![
                    "AuthenticationError".to_string(),
                    "AuthorizationError".to_string(),
                    "BadRequestError".to_string(),
                ],
            },
        }
    }
}

impl Default for StickyExecutionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            schedule_to_start_timeout: Duration::from_secs(5),
            max_cache_size: 1000,
        }
    }
}

impl Default for WorkflowCacheConfig {
    fn default() -> Self {
        Self {
            max_workflows: 1000,
            ttl: Duration::from_secs(3600), // 1 hour
            enable_metrics: true,
        }
    }
}

impl Default for TemporalMonitoringConfig {
    fn default() -> Self {
        Self {
            enable_metrics: true,
            metrics_prefix: "adx_auth_temporal".to_string(),
            enable_workflow_metrics: true,
            enable_activity_metrics: true,
            enable_worker_metrics: true,
            metrics_export_interval: Duration::from_secs(10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temporal_config_default() {
        let config = TemporalConfig::default();
        assert!(config.validate().is_ok());
        assert_eq!(config.host, "localhost");
        assert_eq!(config.port, 7233);
        assert_eq!(config.namespace, "default");
    }

    #[test]
    fn test_temporal_config_validation() {
        let mut config = TemporalConfig::default();

        // Test empty host
        config.host = "".to_string();
        assert!(config.validate().is_err());

        // Test invalid port
        config.host = "localhost".to_string();
        config.port = 0;
        assert!(config.validate().is_err());

        // Test empty namespace
        config.port = 7233;
        config.namespace = "".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_worker_config_validation() {
        let mut config = WorkerConfig::default();

        // Test empty task queue
        config.task_queue = "".to_string();
        assert!(config.validate().is_err());

        // Test zero concurrent workflows
        config.task_queue = "test".to_string();
        config.max_concurrent_workflows = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_retry_policy_validation() {
        let mut policy = RetryPolicy::default();

        // Test zero initial interval
        policy.initial_interval = Duration::from_secs(0);
        assert!(policy.validate().is_err());

        // Test invalid backoff coefficient
        policy.initial_interval = Duration::from_secs(1);
        policy.backoff_coefficient = 0.5;
        assert!(policy.validate().is_err());

        // Test invalid maximum interval
        policy.backoff_coefficient = 2.0;
        policy.maximum_interval = Duration::from_millis(500);
        assert!(policy.validate().is_err());

        // Test zero maximum attempts
        policy.maximum_interval = Duration::from_secs(60);
        policy.maximum_attempts = 0;
        assert!(policy.validate().is_err());
    }

    #[test]
    fn test_get_server_url() {
        let config = TemporalConfig::default();
        assert_eq!(config.get_server_url(), "localhost:7233");
    }

    #[test]
    fn test_get_worker_identity() {
        let mut config = TemporalConfig::default();

        // Test with custom identity
        config.worker.identity = Some("custom-worker".to_string());
        assert_eq!(config.get_worker_identity(), "custom-worker");

        // Test with generated identity
        config.worker.identity = None;
        let identity = config.get_worker_identity();
        assert!(identity.starts_with("auth-worker-"));
    }

    #[test]
    fn test_tls_enabled() {
        let mut config = TemporalConfig::default();
        assert!(!config.is_tls_enabled());

        config.connection.enable_tls = true;
        assert!(config.is_tls_enabled());
    }
}
