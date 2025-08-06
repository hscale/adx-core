//! Common activity traits and patterns for Temporal workflows

use crate::{TemporalError, TemporalResult};
use adx_shared_types::{EntityId, Timestamp};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use temporal_sdk::{ActContext, ActivityError};

/// Base trait for all ADX activities
#[async_trait]
pub trait AdxActivity {
    /// Activity name identifier
    fn name() -> &'static str
    where
        Self: Sized;

    /// Activity version for compatibility
    fn version() -> &'static str
    where
        Self: Sized,
    {
        "1.0"
    }

    /// Execute the activity with context
    async fn execute(&self, ctx: &ActContext) -> TemporalResult<()>;

    /// Validate activity input before execution
    fn validate_input(&self, _input: &serde_json::Value) -> TemporalResult<()> {
        Ok(())
    }

    /// Handle activity cleanup on cancellation
    async fn cleanup(&self, _ctx: &ActContext) -> TemporalResult<()> {
        Ok(())
    }
}

/// Activity execution context with ADX-specific metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdxActivityContext {
    /// Tenant ID for multi-tenant isolation
    pub tenant_id: EntityId,
    /// User ID who initiated the workflow
    pub user_id: EntityId,
    /// Workflow execution ID
    pub workflow_execution_id: EntityId,
    /// Activity execution ID
    pub activity_execution_id: EntityId,
    /// Activity name
    pub activity_name: String,
    /// Execution attempt number
    pub attempt: u32,
    /// Maximum retry attempts
    pub max_attempts: u32,
    /// Activity start time
    pub started_at: Timestamp,
    /// Custom metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl AdxActivityContext {
    /// Create a new activity context
    pub fn new(
        tenant_id: EntityId,
        user_id: EntityId,
        workflow_execution_id: EntityId,
        activity_execution_id: EntityId,
        activity_name: String,
    ) -> Self {
        Self {
            tenant_id,
            user_id,
            workflow_execution_id,
            activity_execution_id,
            activity_name,
            attempt: 1,
            max_attempts: 3,
            started_at: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }

    /// Add metadata to the context
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Get metadata value
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Check if this is the last retry attempt
    pub fn is_last_attempt(&self) -> bool {
        self.attempt >= self.max_attempts
    }

    /// Get remaining retry attempts
    pub fn remaining_attempts(&self) -> u32 {
        if self.attempt >= self.max_attempts {
            0
        } else {
            self.max_attempts - self.attempt
        }
    }
}

/// Email notification activity
pub struct EmailActivity {
    smtp_config: EmailConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub from_address: String,
    pub use_tls: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailInput {
    pub to: Vec<String>,
    pub cc: Option<Vec<String>>,
    pub bcc: Option<Vec<String>>,
    pub subject: String,
    pub body: String,
    pub html_body: Option<String>,
    pub attachments: Option<Vec<EmailAttachment>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailAttachment {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailOutput {
    pub message_id: String,
    pub sent_at: Timestamp,
    pub recipients_count: usize,
}

impl EmailActivity {
    pub fn new(config: EmailConfig) -> Self {
        Self { smtp_config: config }
    }
}

#[async_trait]
impl AdxActivity for EmailActivity {
    fn name() -> &'static str {
        "email_notification"
    }

    async fn execute(&self, ctx: &ActContext) -> TemporalResult<()> {
        let input: EmailInput = ctx.get_input()?;

        // Validate email input
        if input.to.is_empty() {
            return Err(TemporalError::ActivityError(
                "Email recipients list cannot be empty".to_string(),
            ));
        }

        // Record activity heartbeat
        ctx.record_heartbeat(&serde_json::json!({
            "status": "sending",
            "recipients": input.to.len()
        }));

        // Simulate email sending (replace with actual SMTP implementation)
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        let output = EmailOutput {
            message_id: format!("msg_{}", uuid::Uuid::new_v4()),
            sent_at: chrono::Utc::now(),
            recipients_count: input.to.len(),
        };

        ctx.complete(output)?;
        Ok(())
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let email_input: EmailInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if email_input.to.is_empty() {
            return Err(TemporalError::ActivityError(
                "Email recipients list cannot be empty".to_string(),
            ));
        }

        if email_input.subject.trim().is_empty() {
            return Err(TemporalError::ActivityError(
                "Email subject cannot be empty".to_string(),
            ));
        }

        Ok(())
    }
}

/// HTTP request activity
pub struct HttpActivity {
    client: reqwest::Client,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HttpInput {
    pub method: String,
    pub url: String,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<serde_json::Value>,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HttpOutput {
    pub status_code: u16,
    pub headers: HashMap<String, String>,
    pub body: serde_json::Value,
    pub response_time_ms: u64,
}

impl HttpActivity {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

impl Default for HttpActivity {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AdxActivity for HttpActivity {
    fn name() -> &'static str {
        "http_request"
    }

    async fn execute(&self, ctx: &ActContext) -> TemporalResult<()> {
        let input: HttpInput = ctx.get_input()?;
        let start_time = std::time::Instant::now();

        // Build request
        let method = reqwest::Method::from_bytes(input.method.as_bytes())
            .map_err(|e| TemporalError::ActivityError(format!("Invalid HTTP method: {}", e)))?;

        let mut request = self.client.request(method, &input.url);

        // Add headers
        if let Some(headers) = &input.headers {
            for (key, value) in headers {
                request = request.header(key, value);
            }
        }

        // Add body
        if let Some(body) = &input.body {
            request = request.json(body);
        }

        // Set timeout
        if let Some(timeout) = input.timeout_seconds {
            request = request.timeout(std::time::Duration::from_secs(timeout));
        }

        // Record heartbeat
        ctx.record_heartbeat(&serde_json::json!({
            "status": "sending_request",
            "url": input.url
        }));

        // Execute request
        let response = request
            .send()
            .await
            .map_err(|e| TemporalError::ActivityError(format!("HTTP request failed: {}", e)))?;

        let status_code = response.status().as_u16();
        let response_headers: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_text = response
            .text()
            .await
            .map_err(|e| TemporalError::ActivityError(format!("Failed to read response body: {}", e)))?;

        let body_json: serde_json::Value = if body_text.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_str(&body_text).unwrap_or(serde_json::Value::String(body_text))
        };

        let response_time_ms = start_time.elapsed().as_millis() as u64;

        let output = HttpOutput {
            status_code,
            headers: response_headers,
            body: body_json,
            response_time_ms,
        };

        ctx.complete(output)?;
        Ok(())
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let http_input: HttpInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        // Validate URL
        url::Url::parse(&http_input.url)
            .map_err(|e| TemporalError::ActivityError(format!("Invalid URL: {}", e)))?;

        // Validate HTTP method
        reqwest::Method::from_bytes(http_input.method.as_bytes())
            .map_err(|e| TemporalError::ActivityError(format!("Invalid HTTP method: {}", e)))?;

        Ok(())
    }
}

/// Database operation activity
pub struct DatabaseActivity {
    connection_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseInput {
    pub operation: DatabaseOperation,
    pub table: String,
    pub data: Option<serde_json::Value>,
    pub conditions: Option<HashMap<String, serde_json::Value>>,
    pub tenant_id: EntityId,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum DatabaseOperation {
    Insert,
    Update,
    Delete,
    Select,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseOutput {
    pub affected_rows: u64,
    pub result: Option<serde_json::Value>,
    pub execution_time_ms: u64,
}

impl DatabaseActivity {
    pub fn new(connection_string: String) -> Self {
        Self { connection_string }
    }
}

#[async_trait]
impl AdxActivity for DatabaseActivity {
    fn name() -> &'static str {
        "database_operation"
    }

    async fn execute(&self, ctx: &ActContext) -> TemporalResult<()> {
        let input: DatabaseInput = ctx.get_input()?;
        let start_time = std::time::Instant::now();

        // Record heartbeat
        ctx.record_heartbeat(&serde_json::json!({
            "status": "executing_query",
            "operation": format!("{:?}", input.operation),
            "table": input.table
        }));

        // Simulate database operation (replace with actual database implementation)
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let execution_time_ms = start_time.elapsed().as_millis() as u64;

        let output = DatabaseOutput {
            affected_rows: 1,
            result: Some(serde_json::json!({
                "success": true,
                "operation": format!("{:?}", input.operation)
            })),
            execution_time_ms,
        };

        ctx.complete(output)?;
        Ok(())
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let db_input: DatabaseInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if db_input.table.trim().is_empty() {
            return Err(TemporalError::ActivityError(
                "Table name cannot be empty".to_string(),
            ));
        }

        // Validate tenant isolation
        if db_input.tenant_id.is_nil() {
            return Err(TemporalError::ActivityError(
                "Tenant ID is required for database operations".to_string(),
            ));
        }

        Ok(())
    }
}

/// File processing activity
pub struct FileProcessingActivity {
    storage_config: FileStorageConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileStorageConfig {
    pub provider: String,
    pub bucket: String,
    pub region: Option<String>,
    pub access_key: Option<String>,
    pub secret_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileProcessingInput {
    pub file_id: EntityId,
    pub file_path: String,
    pub processing_type: FileProcessingType,
    pub tenant_id: EntityId,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum FileProcessingType {
    VirusScan,
    ThumbnailGeneration,
    MetadataExtraction,
    FormatConversion { target_format: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileProcessingOutput {
    pub file_id: EntityId,
    pub processing_result: serde_json::Value,
    pub processing_time_ms: u64,
    pub output_files: Vec<String>,
}

impl FileProcessingActivity {
    pub fn new(config: FileStorageConfig) -> Self {
        Self {
            storage_config: config,
        }
    }
}

#[async_trait]
impl AdxActivity for FileProcessingActivity {
    fn name() -> &'static str {
        "file_processing"
    }

    async fn execute(&self, ctx: &ActContext) -> TemporalResult<()> {
        let input: FileProcessingInput = ctx.get_input()?;
        let start_time = std::time::Instant::now();

        // Record heartbeat
        ctx.record_heartbeat(&serde_json::json!({
            "status": "processing_file",
            "file_id": input.file_id,
            "processing_type": format!("{:?}", input.processing_type)
        }));

        // Simulate file processing based on type
        let processing_result = match input.processing_type {
            FileProcessingType::VirusScan => {
                tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
                serde_json::json!({
                    "clean": true,
                    "threats_found": 0,
                    "scanner": "ClamAV"
                })
            }
            FileProcessingType::ThumbnailGeneration => {
                tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
                serde_json::json!({
                    "thumbnail_sizes": ["small", "medium", "large"],
                    "format": "jpeg"
                })
            }
            FileProcessingType::MetadataExtraction => {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                serde_json::json!({
                    "file_type": "image/jpeg",
                    "dimensions": { "width": 1920, "height": 1080 },
                    "size_bytes": 1024000
                })
            }
            FileProcessingType::FormatConversion { target_format } => {
                tokio::time::sleep(std::time::Duration::from_millis(3000)).await;
                serde_json::json!({
                    "original_format": "png",
                    "target_format": target_format,
                    "conversion_successful": true
                })
            }
        };

        let processing_time_ms = start_time.elapsed().as_millis() as u64;

        let output = FileProcessingOutput {
            file_id: input.file_id,
            processing_result,
            processing_time_ms,
            output_files: vec![format!("processed_{}", input.file_id)],
        };

        ctx.complete(output)?;
        Ok(())
    }

    fn validate_input(&self, input: &serde_json::Value) -> TemporalResult<()> {
        let file_input: FileProcessingInput = serde_json::from_value(input.clone())
            .map_err(|e| TemporalError::SerializationError(e.to_string()))?;

        if file_input.file_id.is_nil() {
            return Err(TemporalError::ActivityError(
                "File ID cannot be empty".to_string(),
            ));
        }

        if file_input.tenant_id.is_nil() {
            return Err(TemporalError::ActivityError(
                "Tenant ID is required for file processing".to_string(),
            ));
        }

        Ok(())
    }
}

/// Activity registry for managing available activities
pub struct ActivityRegistry {
    activities: HashMap<String, Box<dyn AdxActivity + Send + Sync>>,
}

impl ActivityRegistry {
    /// Create a new activity registry
    pub fn new() -> Self {
        Self {
            activities: HashMap::new(),
        }
    }

    /// Register an activity
    pub fn register<T>(&mut self, activity: T)
    where
        T: AdxActivity + Send + Sync + 'static,
    {
        let name = T::name().to_string();
        self.activities.insert(name, Box::new(activity));
    }

    /// Get an activity by name
    pub fn get(&self, name: &str) -> Option<&Box<dyn AdxActivity + Send + Sync>> {
        self.activities.get(name)
    }

    /// List all registered activities
    pub fn list_activities(&self) -> Vec<&String> {
        self.activities.keys().collect()
    }

    /// Check if an activity is registered
    pub fn contains(&self, name: &str) -> bool {
        self.activities.contains_key(name)
    }
}

impl Default for ActivityRegistry {
    fn default() -> Self {
        let mut registry = Self::new();

        // Register default activities
        registry.register(HttpActivity::new());
        registry.register(DatabaseActivity::new("postgresql://localhost/adx".to_string()));
        registry.register(FileProcessingActivity::new(FileStorageConfig {
            provider: "local".to_string(),
            bucket: "adx-files".to_string(),
            region: None,
            access_key: None,
            secret_key: None,
        }));

        registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adx_activity_context() {
        let tenant_id = uuid::Uuid::new_v4();
        let user_id = uuid::Uuid::new_v4();
        let workflow_id = uuid::Uuid::new_v4();
        let activity_id = uuid::Uuid::new_v4();

        let ctx = AdxActivityContext::new(
            tenant_id,
            user_id,
            workflow_id,
            activity_id,
            "test_activity".to_string(),
        )
        .with_metadata("test_key".to_string(), serde_json::json!("test_value"));

        assert_eq!(ctx.tenant_id, tenant_id);
        assert_eq!(ctx.user_id, user_id);
        assert_eq!(ctx.workflow_execution_id, workflow_id);
        assert_eq!(ctx.activity_execution_id, activity_id);
        assert_eq!(ctx.activity_name, "test_activity");
        assert_eq!(ctx.attempt, 1);
        assert_eq!(ctx.max_attempts, 3);
        assert!(!ctx.is_last_attempt());
        assert_eq!(ctx.remaining_attempts(), 2);
        assert_eq!(
            ctx.get_metadata("test_key"),
            Some(&serde_json::json!("test_value"))
        );
    }

    #[test]
    fn test_email_activity_validation() {
        let config = EmailConfig {
            smtp_host: "localhost".to_string(),
            smtp_port: 587,
            username: "test".to_string(),
            password: "password".to_string(),
            from_address: "test@example.com".to_string(),
            use_tls: true,
        };

        let activity = EmailActivity::new(config);

        // Valid input
        let valid_input = serde_json::json!({
            "to": ["recipient@example.com"],
            "subject": "Test Subject",
            "body": "Test Body"
        });
        assert!(activity.validate_input(&valid_input).is_ok());

        // Invalid input - empty recipients
        let invalid_input = serde_json::json!({
            "to": [],
            "subject": "Test Subject",
            "body": "Test Body"
        });
        assert!(activity.validate_input(&invalid_input).is_err());

        // Invalid input - empty subject
        let invalid_input = serde_json::json!({
            "to": ["recipient@example.com"],
            "subject": "",
            "body": "Test Body"
        });
        assert!(activity.validate_input(&invalid_input).is_err());
    }

    #[test]
    fn test_http_activity_validation() {
        let activity = HttpActivity::new();

        // Valid input
        let valid_input = serde_json::json!({
            "method": "GET",
            "url": "https://api.example.com/test"
        });
        assert!(activity.validate_input(&valid_input).is_ok());

        // Invalid input - bad URL
        let invalid_input = serde_json::json!({
            "method": "GET",
            "url": "not-a-valid-url"
        });
        assert!(activity.validate_input(&invalid_input).is_err());

        // Invalid input - bad method
        let invalid_input = serde_json::json!({
            "method": "INVALID",
            "url": "https://api.example.com/test"
        });
        assert!(activity.validate_input(&invalid_input).is_err());
    }

    #[test]
    fn test_activity_registry() {
        let mut registry = ActivityRegistry::new();

        let http_activity = HttpActivity::new();
        registry.register(http_activity);

        assert!(registry.contains("http_request"));
        assert!(!registry.contains("nonexistent_activity"));

        let activities = registry.list_activities();
        assert_eq!(activities.len(), 1);
        assert!(activities.contains(&&"http_request".to_string()));
    }

    #[test]
    fn test_database_activity_validation() {
        let activity = DatabaseActivity::new("postgresql://localhost/test".to_string());

        // Valid input
        let valid_input = serde_json::json!({
            "operation": "Select",
            "table": "users",
            "tenant_id": uuid::Uuid::new_v4()
        });
        assert!(activity.validate_input(&valid_input).is_ok());

        // Invalid input - empty table
        let invalid_input = serde_json::json!({
            "operation": "Select",
            "table": "",
            "tenant_id": uuid::Uuid::new_v4()
        });
        assert!(activity.validate_input(&invalid_input).is_err());

        // Invalid input - nil tenant ID
        let invalid_input = serde_json::json!({
            "operation": "Select",
            "table": "users",
            "tenant_id": uuid::Uuid::nil()
        });
        assert!(activity.validate_input(&invalid_input).is_err());
    }

    #[test]
    fn test_file_processing_activity_validation() {
        let config = FileStorageConfig {
            provider: "s3".to_string(),
            bucket: "test-bucket".to_string(),
            region: Some("us-east-1".to_string()),
            access_key: None,
            secret_key: None,
        };

        let activity = FileProcessingActivity::new(config);

        // Valid input
        let valid_input = serde_json::json!({
            "file_id": uuid::Uuid::new_v4(),
            "file_path": "/path/to/file.jpg",
            "processing_type": "VirusScan",
            "tenant_id": uuid::Uuid::new_v4()
        });
        assert!(activity.validate_input(&valid_input).is_ok());

        // Invalid input - nil file ID
        let invalid_input = serde_json::json!({
            "file_id": uuid::Uuid::nil(),
            "file_path": "/path/to/file.jpg",
            "processing_type": "VirusScan",
            "tenant_id": uuid::Uuid::new_v4()
        });
        assert!(activity.validate_input(&invalid_input).is_err());
    }
}
