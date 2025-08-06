//! Temporal client configuration and setup utilities

use crate::{TemporalError, TemporalResult, DEFAULT_NAMESPACE, DEFAULT_TASK_QUEUE};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use temporal_sdk::{Client, ClientOptions, Worker, WorkerBuilder};
use url::Url;

/// Temporal client configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalConfig {
    /// Temporal server URL
    pub server_url: String,
    /// Namespace to use
    pub namespace: String,
    /// Default task queue
    pub task_queue: String,
    /// Client identity
    pub identity: Option<String>,
    /// TLS configuration
    pub tls: Option<TlsConfig>,
    /// Connection timeout in seconds
    pub connection_timeout_seconds: u64,
    /// Keep alive interval in seconds
    pub keep_alive_interval_seconds: u64,
    /// Maximum retry attempts for operations
    pub max_retry_attempts: u32,
    /// Enable metrics
    pub enable_metrics: bool,
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            server_url: "http://localhost:7233".to_string(),
            namespace: DEFAULT_NAMESPACE.to_string(),
            task_queue: DEFAULT_TASK_QUEUE.to_string(),
            identity: None,
            tls: None,
            connection_timeout_seconds: 30,
            keep_alive_interval_seconds: 30,
            max_retry_attempts: 3,
            enable_metrics: true,
        }
    }
}

/// TLS configuration for Temporal client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    /// Client certificate path
    pub cert_path: Option<String>,
    /// Client private key path
    pub key_path: Option<String>,
    /// CA certificate path
    pub ca_path: Option<String>,
    /// Server name for certificate verification
    pub server_name: Option<String>,
    /// Skip certificate verification (insecure)
    pub insecure_skip_verify: bool,
}

/// Temporal client wrapper with ADX-specific functionality
#[derive(Clone)]
pub struct AdxTemporalClient {
    /// Underlying Temporal client
    client: Client,
    /// Client configuration
    config: TemporalConfig,
}

impl AdxTemporalClient {
    /// Create a new Temporal client with the given configuration
    pub async fn new(config: TemporalConfig) -> TemporalResult<Self> {
        let client = Self::create_client(&config).await?;

        Ok(Self { client, config })
    }

    /// Create a new Temporal client from environment variables
    pub async fn from_env() -> TemporalResult<Self> {
        let config = Self::config_from_env()?;
        Self::new(config).await
    }

    /// Get the underlying Temporal client
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get the client configuration
    pub fn config(&self) -> &TemporalConfig {
        &self.config
    }

    /// Create a worker with the configured task queue
    pub fn create_worker(&self) -> WorkerBuilder<'_> {
        WorkerBuilder::new(&self.client, &self.config.task_queue)
    }

    /// Create a worker with a custom task queue
    pub fn create_worker_with_queue(&self, task_queue: &str) -> WorkerBuilder<'_> {
        WorkerBuilder::new(&self.client, task_queue)
    }

    /// Start a workflow execution
    pub async fn start_workflow<T>(
        &self,
        workflow_type: &str,
        workflow_id: &str,
        input: T,
    ) -> TemporalResult<WorkflowHandle>
    where
        T: Serialize,
    {
        let input_json = serde_json::to_value(input)?;

        let handle = self
            .client
            .start_workflow(
                workflow_type.to_string(),
                workflow_id.to_string(),
                input_json,
                Default::default(),
            )
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(WorkflowHandle {
            client: self.client.clone(),
            workflow_id: workflow_id.to_string(),
            run_id: handle.run_id().to_string(),
        })
    }

    /// Start a workflow execution with custom options
    pub async fn start_workflow_with_options<T>(
        &self,
        workflow_type: &str,
        workflow_id: &str,
        input: T,
        options: WorkflowStartOptions,
    ) -> TemporalResult<WorkflowHandle>
    where
        T: Serialize,
    {
        let input_json = serde_json::to_value(input)?;

        let mut temporal_options = temporal_sdk::WorkflowOptions::default();

        if let Some(timeout) = options.execution_timeout {
            temporal_options = temporal_options.execution_timeout(timeout);
        }

        if let Some(timeout) = options.task_timeout {
            temporal_options = temporal_options.task_timeout(timeout);
        }

        if let Some(task_queue) = options.task_queue {
            temporal_options = temporal_options.task_queue(task_queue);
        }

        let handle = self
            .client
            .start_workflow(workflow_type.to_string(), workflow_id.to_string(), input_json, temporal_options)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(WorkflowHandle {
            client: self.client.clone(),
            workflow_id: workflow_id.to_string(),
            run_id: handle.run_id().to_string(),
        })
    }

    /// Get a workflow handle by workflow ID
    pub fn get_workflow_handle(&self, workflow_id: &str, run_id: Option<&str>) -> WorkflowHandle {
        WorkflowHandle {
            client: self.client.clone(),
            workflow_id: workflow_id.to_string(),
            run_id: run_id.unwrap_or("").to_string(),
        }
    }

    /// Signal a workflow
    pub async fn signal_workflow<T>(
        &self,
        workflow_id: &str,
        signal_name: &str,
        input: T,
    ) -> TemporalResult<()>
    where
        T: Serialize,
    {
        let input_json = serde_json::to_value(input)?;

        self.client
            .signal_workflow(workflow_id, None, signal_name, input_json)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }

    /// Query a workflow
    pub async fn query_workflow<T, R>(
        &self,
        workflow_id: &str,
        query_name: &str,
        input: T,
    ) -> TemporalResult<R>
    where
        T: Serialize,
        R: for<'de> Deserialize<'de>,
    {
        let input_json = serde_json::to_value(input)?;

        let result = self
            .client
            .query_workflow(workflow_id, None, query_name, input_json)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        let output: R = serde_json::from_value(result)?;
        Ok(output)
    }

    /// Cancel a workflow
    pub async fn cancel_workflow(&self, workflow_id: &str) -> TemporalResult<()> {
        self.client
            .cancel_workflow(workflow_id, None)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }

    /// Terminate a workflow
    pub async fn terminate_workflow(&self, workflow_id: &str, reason: &str) -> TemporalResult<()> {
        self.client
            .terminate_workflow(workflow_id, None, reason)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }

    /// Check if the client is healthy
    pub async fn health_check(&self) -> TemporalResult<bool> {
        // Try to list namespaces as a simple health check
        match self.client.list_namespaces().await {
            Ok(_) => Ok(true),
            Err(e) => {
                tracing::warn!("Temporal health check failed: {}", e);
                Ok(false)
            }
        }
    }

    /// Create the underlying Temporal client
    async fn create_client(config: &TemporalConfig) -> TemporalResult<Client> {
        let server_url = Url::parse(&config.server_url)
            .map_err(|e| TemporalError::ConfigError(format!("Invalid server URL: {}", e)))?;

        let mut options = ClientOptions::default()
            .target_url(server_url)
            .namespace(&config.namespace);

        if let Some(identity) = &config.identity {
            options = options.identity(identity.clone());
        }

        // Configure TLS if provided
        if let Some(tls_config) = &config.tls {
            if tls_config.insecure_skip_verify {
                options = options.tls_no_verify();
            } else if let (Some(cert_path), Some(key_path)) = (&tls_config.cert_path, &tls_config.key_path) {
                options = options.tls_client_cert_path(cert_path, key_path);
            }

            if let Some(ca_path) = &tls_config.ca_path {
                options = options.tls_ca_cert_path(ca_path);
            }

            if let Some(server_name) = &tls_config.server_name {
                options = options.tls_server_name(server_name);
            }
        }

        Client::connect(options)
            .await
            .map_err(|e| TemporalError::ClientError(e.to_string()))
    }

    /// Load configuration from environment variables
    fn config_from_env() -> TemporalResult<TemporalConfig> {
        let mut config = TemporalConfig::default();

        if let Ok(server_url) = std::env::var("TEMPORAL_SERVER_URL") {
            config.server_url = server_url;
        }

        if let Ok(namespace) = std::env::var("TEMPORAL_NAMESPACE") {
            config.namespace = namespace;
        }

        if let Ok(task_queue) = std::env::var("TEMPORAL_TASK_QUEUE") {
            config.task_queue = task_queue;
        }

        if let Ok(identity) = std::env::var("TEMPORAL_IDENTITY") {
            config.identity = Some(identity);
        }

        // TLS configuration from environment
        let tls_cert_path = std::env::var("TEMPORAL_TLS_CERT_PATH").ok();
        let tls_key_path = std::env::var("TEMPORAL_TLS_KEY_PATH").ok();
        let tls_ca_path = std::env::var("TEMPORAL_TLS_CA_PATH").ok();
        let tls_server_name = std::env::var("TEMPORAL_TLS_SERVER_NAME").ok();
        let tls_insecure = std::env::var("TEMPORAL_TLS_INSECURE_SKIP_VERIFY")
            .unwrap_or_else(|_| "false".to_string())
            .parse()
            .unwrap_or(false);

        if tls_cert_path.is_some() || tls_key_path.is_some() || tls_ca_path.is_some() || tls_insecure {
            config.tls = Some(TlsConfig {
                cert_path: tls_cert_path,
                key_path: tls_key_path,
                ca_path: tls_ca_path,
                server_name: tls_server_name,
                insecure_skip_verify: tls_insecure,
            });
        }

        Ok(config)
    }
}

/// Workflow execution handle
#[derive(Debug, Clone)]
pub struct WorkflowHandle {
    client: Client,
    workflow_id: String,
    run_id: String,
}

impl WorkflowHandle {
    /// Get the workflow ID
    pub fn workflow_id(&self) -> &str {
        &self.workflow_id
    }

    /// Get the run ID
    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    /// Wait for workflow completion and get the result
    pub async fn get_result<T>(&self) -> TemporalResult<T>
    where
        T: for<'de> Deserialize<'de>,
    {
        let result = self
            .client
            .get_workflow_result(&self.workflow_id, Some(&self.run_id))
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        let output: T = serde_json::from_value(result)?;
        Ok(output)
    }

    /// Signal this workflow
    pub async fn signal<T>(&self, signal_name: &str, input: T) -> TemporalResult<()>
    where
        T: Serialize,
    {
        let input_json = serde_json::to_value(input)?;

        self.client
            .signal_workflow(&self.workflow_id, Some(&self.run_id), signal_name, input_json)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }

    /// Query this workflow
    pub async fn query<T, R>(&self, query_name: &str, input: T) -> TemporalResult<R>
    where
        T: Serialize,
        R: for<'de> Deserialize<'de>,
    {
        let input_json = serde_json::to_value(input)?;

        let result = self
            .client
            .query_workflow(&self.workflow_id, Some(&self.run_id), query_name, input_json)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        let output: R = serde_json::from_value(result)?;
        Ok(output)
    }

    /// Cancel this workflow
    pub async fn cancel(&self) -> TemporalResult<()> {
        self.client
            .cancel_workflow(&self.workflow_id, Some(&self.run_id))
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }

    /// Terminate this workflow
    pub async fn terminate(&self, reason: &str) -> TemporalResult<()> {
        self.client
            .terminate_workflow(&self.workflow_id, Some(&self.run_id), reason)
            .await
            .map_err(|e| TemporalError::WorkflowError(e.to_string()))?;

        Ok(())
    }
}

/// Options for starting a workflow
#[derive(Debug, Clone, Default)]
pub struct WorkflowStartOptions {
    /// Workflow execution timeout
    pub execution_timeout: Option<Duration>,
    /// Task timeout
    pub task_timeout: Option<Duration>,
    /// Custom task queue
    pub task_queue: Option<String>,
    /// Search attributes
    pub search_attributes: Option<std::collections::HashMap<String, String>>,
    /// Memo data
    pub memo: Option<std::collections::HashMap<String, serde_json::Value>>,
}

impl WorkflowStartOptions {
    /// Create new workflow start options
    pub fn new() -> Self {
        Self::default()
    }

    /// Set execution timeout
    pub fn execution_timeout(mut self, timeout: Duration) -> Self {
        self.execution_timeout = Some(timeout);
        self
    }

    /// Set task timeout
    pub fn task_timeout(mut self, timeout: Duration) -> Self {
        self.task_timeout = Some(timeout);
        self
    }

    /// Set custom task queue
    pub fn task_queue(mut self, task_queue: String) -> Self {
        self.task_queue = Some(task_queue);
        self
    }

    /// Add search attribute
    pub fn search_attribute(mut self, key: String, value: String) -> Self {
        self.search_attributes
            .get_or_insert_with(std::collections::HashMap::new)
            .insert(key, value);
        self
    }

    /// Add memo data
    pub fn memo(mut self, key: String, value: serde_json::Value) -> Self {
        self.memo
            .get_or_insert_with(std::collections::HashMap::new)
            .insert(key, value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temporal_config_default() {
        let config = TemporalConfig::default();
        assert_eq!(config.server_url, "http://localhost:7233");
        assert_eq!(config.namespace, DEFAULT_NAMESPACE);
        assert_eq!(config.task_queue, DEFAULT_TASK_QUEUE);
        assert!(config.identity.is_none());
        assert!(config.tls.is_none());
    }

    #[test]
    fn test_workflow_start_options_builder() {
        let options = WorkflowStartOptions::new()
            .execution_timeout(Duration::from_secs(3600))
            .task_timeout(Duration::from_secs(300))
            .task_queue("custom-queue".to_string())
            .search_attribute("tenant_id".to_string(), "123".to_string())
            .memo("version".to_string(), serde_json::json!("1.0"));

        assert_eq!(options.execution_timeout, Some(Duration::from_secs(3600)));
        assert_eq!(options.task_timeout, Some(Duration::from_secs(300)));
        assert_eq!(options.task_queue, Some("custom-queue".to_string()));
        assert!(options.search_attributes.is_some());
        assert!(options.memo.is_some());
    }

    #[test]
    fn test_tls_config_serialization() {
        let tls_config = TlsConfig {
            cert_path: Some("/path/to/cert.pem".to_string()),
            key_path: Some("/path/to/key.pem".to_string()),
            ca_path: Some("/path/to/ca.pem".to_string()),
            server_name: Some("temporal.example.com".to_string()),
            insecure_skip_verify: false,
        };

        let serialized = serde_json::to_string(&tls_config).unwrap();
        let deserialized: TlsConfig = serde_json::from_str(&serialized).unwrap();

        assert_eq!(tls_config.cert_path, deserialized.cert_path);
        assert_eq!(tls_config.key_path, deserialized.key_path);
        assert_eq!(tls_config.ca_path, deserialized.ca_path);
        assert_eq!(tls_config.server_name, deserialized.server_name);
        assert_eq!(tls_config.insecure_skip_verify, deserialized.insecure_skip_verify);
    }

    #[tokio::test]
    async fn test_config_from_env() {
        // Set environment variables
        std::env::set_var("TEMPORAL_SERVER_URL", "http://temporal.example.com:7233");
        std::env::set_var("TEMPORAL_NAMESPACE", "test-namespace");
        std::env::set_var("TEMPORAL_TASK_QUEUE", "test-queue");
        std::env::set_var("TEMPORAL_IDENTITY", "test-worker");

        let config = AdxTemporalClient::config_from_env().unwrap();

        assert_eq!(config.server_url, "http://temporal.example.com:7233");
        assert_eq!(config.namespace, "test-namespace");
        assert_eq!(config.task_queue, "test-queue");
        assert_eq!(config.identity, Some("test-worker".to_string()));

        // Clean up
        std::env::remove_var("TEMPORAL_SERVER_URL");
        std::env::remove_var("TEMPORAL_NAMESPACE");
        std::env::remove_var("TEMPORAL_TASK_QUEUE");
        std::env::remove_var("TEMPORAL_IDENTITY");
    }
}
