//! ADX CORE Workflow Service - Helpers Module
//!
//! This module provides common utility functions for workflow operations,
//! audit logging, data formatting, and general helper functions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Audit action types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    WorkflowCreated,
    WorkflowUpdated,
    WorkflowDeleted,
    WorkflowStarted,
    WorkflowStopped,
    WorkflowPaused,
    WorkflowResumed,
    WorkflowCancelled,
    ExecutionStarted,
    ExecutionCompleted,
    ExecutionFailed,
    ExecutionCancelled,
    ExecutionRetried,
    TemplateCreated,
    TemplateUpdated,
    TemplateDeleted,
    TemplateInstantiated,
    ScheduleCreated,
    ScheduleUpdated,
    ScheduleDeleted,
    ScheduleTriggered,
    ScheduleActivated,
    ScheduleDeactivated,
    UserAccess,
    PermissionGranted,
    PermissionRevoked,
    ConfigurationChanged,
    SystemStartup,
    SystemShutdown,
}

impl AuditAction {
    /// Get a human-readable description of the action
    pub fn description(&self) -> &'static str {
        match self {
            AuditAction::WorkflowCreated => "Workflow created",
            AuditAction::WorkflowUpdated => "Workflow updated",
            AuditAction::WorkflowDeleted => "Workflow deleted",
            AuditAction::WorkflowStarted => "Workflow started",
            AuditAction::WorkflowStopped => "Workflow stopped",
            AuditAction::WorkflowPaused => "Workflow paused",
            AuditAction::WorkflowResumed => "Workflow resumed",
            AuditAction::WorkflowCancelled => "Workflow cancelled",
            AuditAction::ExecutionStarted => "Execution started",
            AuditAction::ExecutionCompleted => "Execution completed",
            AuditAction::ExecutionFailed => "Execution failed",
            AuditAction::ExecutionCancelled => "Execution cancelled",
            AuditAction::ExecutionRetried => "Execution retried",
            AuditAction::TemplateCreated => "Template created",
            AuditAction::TemplateUpdated => "Template updated",
            AuditAction::TemplateDeleted => "Template deleted",
            AuditAction::TemplateInstantiated => "Template instantiated",
            AuditAction::ScheduleCreated => "Schedule created",
            AuditAction::ScheduleUpdated => "Schedule updated",
            AuditAction::ScheduleDeleted => "Schedule deleted",
            AuditAction::ScheduleTriggered => "Schedule triggered",
            AuditAction::ScheduleActivated => "Schedule activated",
            AuditAction::ScheduleDeactivated => "Schedule deactivated",
            AuditAction::UserAccess => "User access",
            AuditAction::PermissionGranted => "Permission granted",
            AuditAction::PermissionRevoked => "Permission revoked",
            AuditAction::ConfigurationChanged => "Configuration changed",
            AuditAction::SystemStartup => "System startup",
            AuditAction::SystemShutdown => "System shutdown",
        }
    }

    /// Get the severity level of the action
    pub fn severity(&self) -> AuditSeverity {
        match self {
            AuditAction::WorkflowCreated
            | AuditAction::WorkflowUpdated
            | AuditAction::WorkflowStarted
            | AuditAction::ExecutionStarted
            | AuditAction::ExecutionCompleted
            | AuditAction::TemplateCreated
            | AuditAction::TemplateUpdated
            | AuditAction::TemplateInstantiated
            | AuditAction::ScheduleCreated
            | AuditAction::ScheduleUpdated
            | AuditAction::ScheduleTriggered
            | AuditAction::UserAccess => AuditSeverity::Info,

            AuditAction::WorkflowPaused
            | AuditAction::WorkflowResumed
            | AuditAction::WorkflowStopped
            | AuditAction::ExecutionRetried
            | AuditAction::ScheduleActivated
            | AuditAction::ScheduleDeactivated
            | AuditAction::PermissionGranted
            | AuditAction::PermissionRevoked
            | AuditAction::ConfigurationChanged => AuditSeverity::Warning,

            AuditAction::WorkflowDeleted
            | AuditAction::WorkflowCancelled
            | AuditAction::ExecutionFailed
            | AuditAction::ExecutionCancelled
            | AuditAction::TemplateDeleted
            | AuditAction::ScheduleDeleted => AuditSeverity::Error,

            AuditAction::SystemStartup | AuditAction::SystemShutdown => AuditSeverity::Critical,
        }
    }
}

/// Audit severity levels
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuditSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Audit context for logging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditContext {
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub workflow_id: Option<Uuid>,
    pub execution_id: Option<String>,
    pub template_id: Option<Uuid>,
    pub schedule_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub request_id: Option<String>,
    pub correlation_id: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub additional_data: HashMap<String, serde_json::Value>,
}

impl Default for AuditContext {
    fn default() -> Self {
        Self {
            tenant_id: None,
            user_id: None,
            workflow_id: None,
            execution_id: None,
            template_id: None,
            schedule_id: None,
            session_id: None,
            request_id: None,
            correlation_id: None,
            ip_address: None,
            user_agent: None,
            additional_data: HashMap::new(),
        }
    }
}

impl AuditContext {
    /// Create a new audit context with basic information
    pub fn new(tenant_id: Option<Uuid>, user_id: Option<Uuid>) -> Self {
        Self {
            tenant_id,
            user_id,
            ..Default::default()
        }
    }

    /// Add workflow context
    pub fn with_workflow(mut self, workflow_id: Uuid) -> Self {
        self.workflow_id = Some(workflow_id);
        self
    }

    /// Add execution context
    pub fn with_execution(mut self, execution_id: String) -> Self {
        self.execution_id = Some(execution_id);
        self
    }

    /// Add template context
    pub fn with_template(mut self, template_id: Uuid) -> Self {
        self.template_id = Some(template_id);
        self
    }

    /// Add schedule context
    pub fn with_schedule(mut self, schedule_id: Uuid) -> Self {
        self.schedule_id = Some(schedule_id);
        self
    }

    /// Add request context
    pub fn with_request(mut self, request_id: String, correlation_id: Option<String>) -> Self {
        self.request_id = Some(request_id);
        self.correlation_id = correlation_id;
        self
    }

    /// Add client context
    pub fn with_client(mut self, ip_address: Option<String>, user_agent: Option<String>) -> Self {
        self.ip_address = ip_address;
        self.user_agent = user_agent;
        self
    }

    /// Add additional data
    pub fn with_data(mut self, key: String, value: serde_json::Value) -> Self {
        self.additional_data.insert(key, value);
        self
    }
}

/// Audit entry structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: Uuid,
    pub action: AuditAction,
    pub severity: AuditSeverity,
    pub timestamp: DateTime<Utc>,
    pub context: AuditContext,
    pub message: String,
    pub details: Option<String>,
    pub success: bool,
    pub duration_ms: Option<u64>,
}

impl AuditEntry {
    /// Create a new audit entry
    pub fn new(action: AuditAction, context: AuditContext, message: String) -> Self {
        let severity = action.severity();
        Self {
            id: Uuid::new_v4(),
            action,
            severity,
            timestamp: Utc::now(),
            context,
            message,
            details: None,
            success: true,
            duration_ms: None,
        }
    }

    /// Add details to the audit entry
    pub fn with_details(mut self, details: String) -> Self {
        self.details = Some(details);
        self
    }

    /// Mark the audit entry as failed
    pub fn with_failure(mut self) -> Self {
        self.success = false;
        self
    }

    /// Add duration information
    pub fn with_duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }
}

/// Create an audit entry for logging
pub fn create_audit_entry(
    action: AuditAction,
    context: AuditContext,
    message: impl Into<String>,
) -> AuditEntry {
    AuditEntry::new(action, context, message.into())
}

/// Generate a new workflow ID
pub fn generate_workflow_id() -> Uuid {
    Uuid::new_v4()
}

/// Generate a new execution ID with timestamp prefix
pub fn generate_execution_id() -> String {
    let timestamp = Utc::now().format("%Y%m%d%H%M%S");
    let uuid = Uuid::new_v4();
    format!("exec_{}_{}", timestamp, uuid.simple())
}

/// Generate a random string of specified length
pub fn generate_random_string(length: usize) -> String {
    use rand::{distributions::Alphanumeric, Rng};
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// Generate a secure token for API operations
pub fn generate_secure_token() -> String {
    let timestamp = Utc::now().timestamp();
    let random = generate_random_string(16);
    format!("{}_{}", timestamp, random)
}

/// Format duration in human-readable format
pub fn format_duration(duration: std::time::Duration) -> String {
    let total_seconds = duration.as_secs();

    if total_seconds < 60 {
        format!("{}s", total_seconds)
    } else if total_seconds < 3600 {
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        if seconds == 0 {
            format!("{}m", minutes)
        } else {
            format!("{}m {}s", minutes, seconds)
        }
    } else if total_seconds < 86400 {
        let hours = total_seconds / 3600;
        let remaining = total_seconds % 3600;
        let minutes = remaining / 60;
        if minutes == 0 {
            format!("{}h", hours)
        } else {
            format!("{}h {}m", hours, minutes)
        }
    } else {
        let days = total_seconds / 86400;
        let remaining = total_seconds % 86400;
        let hours = remaining / 3600;
        if hours == 0 {
            format!("{}d", days)
        } else {
            format!("{}d {}h", days, hours)
        }
    }
}

/// Parse workflow metadata from JSON
pub fn parse_workflow_metadata(
    metadata: &str,
) -> Result<HashMap<String, String>, serde_json::Error> {
    serde_json::from_str(metadata)
}

/// Sanitize input string by removing potentially harmful characters
pub fn sanitize_input(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_.:@".contains(*c))
        .collect()
}

/// Create a correlation ID for request tracking
pub fn create_correlation_id() -> String {
    format!("corr_{}", Uuid::new_v4().simple())
}

/// Create a request ID for API request tracking
pub fn create_request_id() -> String {
    format!("req_{}", Uuid::new_v4().simple())
}

/// Convert bytes to human-readable format
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }

    let base = 1024_f64;
    let exp = (bytes as f64).log(base).floor() as usize;
    let unit = UNITS.get(exp).unwrap_or(&"TB");
    let size = bytes as f64 / base.powi(exp as i32);

    format!("{:.1} {}", size, unit)
}

/// Convert percentage to string with formatting
pub fn format_percentage(value: f64) -> String {
    format!("{:.1}%", value * 100.0)
}

/// Truncate string to maximum length with ellipsis
pub fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}

/// Check if a string is a valid identifier (alphanumeric + underscore/hyphen)
pub fn is_valid_identifier(s: &str) -> bool {
    if s.is_empty() || s.len() > 255 {
        return false;
    }
    s.chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// Normalize string for consistent comparison
pub fn normalize_string(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Extract file extension from filename
pub fn get_file_extension(filename: &str) -> Option<String> {
    std::path::Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
}

/// Calculate checksum for data integrity
pub fn calculate_checksum(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Generate a slug from a string (URL-friendly identifier)
pub fn generate_slug(input: &str) -> String {
    input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Parse duration string (e.g., "30s", "5m", "1h") to std::time::Duration
pub fn parse_duration_string(duration_str: &str) -> Result<std::time::Duration, String> {
    if duration_str.is_empty() {
        return Err("Duration string cannot be empty".to_string());
    }

    let (number_part, unit_part) = duration_str.split_at(duration_str.len() - 1);

    let number: u64 = number_part
        .parse()
        .map_err(|_| format!("Invalid number in duration: {}", number_part))?;

    match unit_part {
        "s" => Ok(std::time::Duration::from_secs(number)),
        "m" => Ok(std::time::Duration::from_secs(number * 60)),
        "h" => Ok(std::time::Duration::from_secs(number * 3600)),
        "d" => Ok(std::time::Duration::from_secs(number * 86400)),
        _ => Err(format!("Invalid duration unit: {}", unit_part)),
    }
}

/// Convert chrono Duration to std Duration
pub fn chrono_to_std_duration(duration: chrono::Duration) -> Option<std::time::Duration> {
    duration.to_std().ok()
}

/// Convert std Duration to chrono Duration
pub fn std_to_chrono_duration(duration: std::time::Duration) -> chrono::Duration {
    chrono::Duration::from_std(duration).unwrap_or_else(|_| chrono::Duration::zero())
}

/// Retry configuration for operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryConfig {
    pub max_attempts: u32,
    pub initial_delay: std::time::Duration,
    pub max_delay: std::time::Duration,
    pub backoff_multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_delay: std::time::Duration::from_secs(1),
            max_delay: std::time::Duration::from_secs(60),
            backoff_multiplier: 2.0,
        }
    }
}

impl RetryConfig {
    /// Calculate delay for the given attempt
    pub fn delay_for_attempt(&self, attempt: u32) -> std::time::Duration {
        if attempt == 0 {
            return self.initial_delay;
        }

        let delay_secs =
            self.initial_delay.as_secs_f64() * self.backoff_multiplier.powi(attempt as i32 - 1);

        let delay = std::time::Duration::from_secs_f64(delay_secs);
        std::cmp::min(delay, self.max_delay)
    }
}

/// Batch processing configuration
#[derive(Debug, Clone)]
pub struct BatchConfig {
    pub batch_size: usize,
    pub max_concurrent: usize,
    pub timeout: std::time::Duration,
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            batch_size: 100,
            max_concurrent: 10,
            timeout: std::time::Duration::from_secs(300), // 5 minutes
        }
    }
}

/// Split a collection into batches
pub fn create_batches<T>(items: Vec<T>, batch_size: usize) -> Vec<Vec<T>> {
    items
        .chunks(batch_size)
        .map(|chunk| chunk.to_vec())
        .collect()
}

/// Merge two JSON objects
pub fn merge_json_objects(
    base: &serde_json::Value,
    override_obj: &serde_json::Value,
) -> serde_json::Value {
    match (base, override_obj) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(override_map)) => {
            let mut result = base_map.clone();
            for (key, value) in override_map {
                if let Some(base_value) = result.get(key) {
                    result.insert(key.clone(), merge_json_objects(base_value, value));
                } else {
                    result.insert(key.clone(), value.clone());
                }
            }
            serde_json::Value::Object(result)
        }
        _ => override_obj.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_generate_execution_id() {
        let id = generate_execution_id();
        assert!(id.starts_with("exec_"));
        assert!(id.len() > 20);
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(std::time::Duration::from_secs(30)), "30s");
        assert_eq!(
            format_duration(std::time::Duration::from_secs(90)),
            "1m 30s"
        );
        assert_eq!(
            format_duration(std::time::Duration::from_secs(3660)),
            "1h 1m"
        );
        assert_eq!(format_duration(std::time::Duration::from_secs(86400)), "1d");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn test_sanitize_input() {
        assert_eq!(sanitize_input("hello@world.com"), "hello@world.com");
        assert_eq!(sanitize_input("test<script>"), "testscript");
        assert_eq!(sanitize_input("user_name-123"), "user_name-123");
    }

    #[test]
    fn test_is_valid_identifier() {
        assert!(is_valid_identifier("valid_name"));
        assert!(is_valid_identifier("valid-name"));
        assert!(is_valid_identifier("validName123"));
        assert!(!is_valid_identifier(""));
        assert!(!is_valid_identifier("invalid name"));
        assert!(!is_valid_identifier("invalid@name"));
    }

    #[test]
    fn test_generate_slug() {
        assert_eq!(generate_slug("Hello World"), "hello-world");
        assert_eq!(generate_slug("Test@Example.com"), "test-example-com");
        assert_eq!(generate_slug("Multiple   Spaces"), "multiple-spaces");
    }

    #[test]
    fn test_parse_duration_string() {
        assert_eq!(
            parse_duration_string("30s").unwrap(),
            std::time::Duration::from_secs(30)
        );
        assert_eq!(
            parse_duration_string("5m").unwrap(),
            std::time::Duration::from_secs(300)
        );
        assert_eq!(
            parse_duration_string("1h").unwrap(),
            std::time::Duration::from_secs(3600)
        );
        assert_eq!(
            parse_duration_string("2d").unwrap(),
            std::time::Duration::from_secs(172800)
        );
        assert!(parse_duration_string("invalid").is_err());
    }

    #[test]
    fn test_retry_config_delay() {
        let config = RetryConfig::default();
        assert_eq!(
            config.delay_for_attempt(0),
            std::time::Duration::from_secs(1)
        );
        assert_eq!(
            config.delay_for_attempt(1),
            std::time::Duration::from_secs(1)
        );
        assert_eq!(
            config.delay_for_attempt(2),
            std::time::Duration::from_secs(2)
        );
        assert_eq!(
            config.delay_for_attempt(3),
            std::time::Duration::from_secs(4)
        );
    }

    #[test]
    fn test_create_batches() {
        let items = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let batches = create_batches(items, 3);
        assert_eq!(batches.len(), 4);
        assert_eq!(batches[0], vec![1, 2, 3]);
        assert_eq!(batches[1], vec![4, 5, 6]);
        assert_eq!(batches[2], vec![7, 8, 9]);
        assert_eq!(batches[3], vec![10]);
    }

    #[test]
    fn test_merge_json_objects() {
        let base = json!({
            "name": "test",
            "config": {
                "timeout": 30,
                "retries": 3
            }
        });

        let override_obj = json!({
            "config": {
                "timeout": 60
            },
            "version": "1.0.0"
        });

        let result = merge_json_objects(&base, &override_obj);
        let expected = json!({
            "name": "test",
            "config": {
                "timeout": 60,
                "retries": 3
            },
            "version": "1.0.0"
        });

        assert_eq!(result, expected);
    }

    #[test]
    fn test_audit_context_builder() {
        let context = AuditContext::new(Some(Uuid::new_v4()), Some(Uuid::new_v4()))
            .with_workflow(Uuid::new_v4())
            .with_execution("test_execution".to_string())
            .with_request("req_123".to_string(), Some("corr_456".to_string()));

        assert!(context.tenant_id.is_some());
        assert!(context.user_id.is_some());
        assert!(context.workflow_id.is_some());
        assert!(context.execution_id.is_some());
        assert!(context.request_id.is_some());
        assert!(context.correlation_id.is_some());
    }

    #[test]
    fn test_audit_entry_creation() {
        let context = AuditContext::default();
        let entry = create_audit_entry(
            AuditAction::WorkflowCreated,
            context,
            "Test workflow created",
        );

        assert_eq!(entry.action, AuditAction::WorkflowCreated);
        assert_eq!(entry.message, "Test workflow created");
        assert!(entry.success);
        assert!(entry.duration_ms.is_none());
    }
}
