//! Data models for the ADX CORE Workflow Service
//!
//! This module contains all the data structures and models used throughout
//! the workflow service, including workflow definitions, executions, templates,
//! activities, schedules, and related entities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

pub mod activity;
pub mod execution;
pub mod schedule;
pub mod template;
pub mod workflow;

pub use activity::*;
pub use execution::*;
pub use schedule::*;
pub use template::*;
pub use workflow::*;

/// Common pagination parameters
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PaginationParams {
    #[validate(range(min = 1, max = 1000))]
    pub limit: Option<u32>,

    #[validate(range(min = 0))]
    pub offset: Option<u32>,

    pub cursor: Option<String>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            limit: Some(50),
            offset: Some(0),
            cursor: None,
        }
    }
}

/// Common filter parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterParams {
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub status: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
    pub updated_after: Option<DateTime<Utc>>,
    pub updated_before: Option<DateTime<Utc>>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
}

/// Common sort parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortParams {
    pub field: String,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

impl Default for SortParams {
    fn default() -> Self {
        Self {
            field: "created_at".to_string(),
            direction: SortDirection::Desc,
        }
    }
}

/// Generic response wrapper for paginated results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationInfo,
}

/// Pagination information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationInfo {
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub has_next: bool,
    pub has_prev: bool,
    pub next_cursor: Option<String>,
    pub prev_cursor: Option<String>,
}

/// Common error response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub code: Option<String>,
    pub details: Option<serde_json::Value>,
    pub timestamp: DateTime<Utc>,
    pub request_id: Option<String>,
}

impl ErrorResponse {
    pub fn new(error: &str, message: &str) -> Self {
        Self {
            error: error.to_string(),
            message: message.to_string(),
            code: None,
            details: None,
            timestamp: Utc::now(),
            request_id: None,
        }
    }

    pub fn with_code(mut self, code: &str) -> Self {
        self.code = Some(code.to_string());
        self
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn with_request_id(mut self, request_id: &str) -> Self {
        self.request_id = Some(request_id.to_string());
        self
    }
}

/// Common success response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessResponse<T> {
    pub data: T,
    pub message: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub request_id: Option<String>,
}

impl<T> SuccessResponse<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            message: None,
            timestamp: Utc::now(),
            request_id: None,
        }
    }

    pub fn with_message(mut self, message: &str) -> Self {
        self.message = Some(message.to_string());
        self
    }

    pub fn with_request_id(mut self, request_id: &str) -> Self {
        self.request_id = Some(request_id.to_string());
        self
    }
}

/// Workflow status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "workflow_status", rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowStatus {
    Draft,
    Active,
    Paused,
    Stopped,
    Archived,
    Error,
}

impl std::fmt::Display for WorkflowStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkflowStatus::Draft => write!(f, "DRAFT"),
            WorkflowStatus::Active => write!(f, "ACTIVE"),
            WorkflowStatus::Paused => write!(f, "PAUSED"),
            WorkflowStatus::Stopped => write!(f, "STOPPED"),
            WorkflowStatus::Archived => write!(f, "ARCHIVED"),
            WorkflowStatus::Error => write!(f, "ERROR"),
        }
    }
}

/// Execution status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "execution_status", rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum ExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
    Terminated,
    ContinuedAsNew,
}

impl std::fmt::Display for ExecutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionStatus::Pending => write!(f, "PENDING"),
            ExecutionStatus::Running => write!(f, "RUNNING"),
            ExecutionStatus::Completed => write!(f, "COMPLETED"),
            ExecutionStatus::Failed => write!(f, "FAILED"),
            ExecutionStatus::Cancelled => write!(f, "CANCELLED"),
            ExecutionStatus::TimedOut => write!(f, "TIMED_OUT"),
            ExecutionStatus::Terminated => write!(f, "TERMINATED"),
            ExecutionStatus::ContinuedAsNew => write!(f, "CONTINUED_AS_NEW"),
        }
    }
}

/// Activity status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "activity_status", rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum ActivityStatus {
    Scheduled,
    Started,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
    Retrying,
}

impl std::fmt::Display for ActivityStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActivityStatus::Scheduled => write!(f, "SCHEDULED"),
            ActivityStatus::Started => write!(f, "STARTED"),
            ActivityStatus::Completed => write!(f, "COMPLETED"),
            ActivityStatus::Failed => write!(f, "FAILED"),
            ActivityStatus::Cancelled => write!(f, "CANCELLED"),
            ActivityStatus::TimedOut => write!(f, "TIMED_OUT"),
            ActivityStatus::Retrying => write!(f, "RETRYING"),
        }
    }
}

/// Schedule status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "schedule_status", rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum ScheduleStatus {
    Active,
    Paused,
    Stopped,
    Error,
}

impl std::fmt::Display for ScheduleStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScheduleStatus::Active => write!(f, "ACTIVE"),
            ScheduleStatus::Paused => write!(f, "PAUSED"),
            ScheduleStatus::Stopped => write!(f, "STOPPED"),
            ScheduleStatus::Error => write!(f, "ERROR"),
        }
    }
}

/// Priority levels for workflows and executions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, sqlx::Type)]
#[sqlx(type_name = "priority_level", rename_all = "UPPERCASE")]
#[serde(rename_all = "UPPERCASE")]
pub enum PriorityLevel {
    Low,
    Normal,
    High,
    Critical,
}

impl std::fmt::Display for PriorityLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriorityLevel::Low => write!(f, "LOW"),
            PriorityLevel::Normal => write!(f, "NORMAL"),
            PriorityLevel::High => write!(f, "HIGH"),
            PriorityLevel::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// Retry policy for activities and workflows
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_interval_seconds: u64,
    pub backoff_coefficient: f64,
    pub maximum_interval_seconds: u64,
    pub non_retryable_error_types: Vec<String>,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_interval_seconds: 1,
            backoff_coefficient: 2.0,
            maximum_interval_seconds: 100,
            non_retryable_error_types: vec![
                "InvalidArgument".to_string(),
                "PermissionDenied".to_string(),
                "Unauthenticated".to_string(),
            ],
        }
    }
}

/// Timeout configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeoutConfig {
    pub schedule_to_close_timeout_seconds: Option<u64>,
    pub schedule_to_start_timeout_seconds: Option<u64>,
    pub start_to_close_timeout_seconds: Option<u64>,
    pub heartbeat_timeout_seconds: Option<u64>,
}

impl Default for TimeoutConfig {
    fn default() -> Self {
        Self {
            schedule_to_close_timeout_seconds: Some(3600), // 1 hour
            schedule_to_start_timeout_seconds: Some(300),  // 5 minutes
            start_to_close_timeout_seconds: Some(300),     // 5 minutes
            heartbeat_timeout_seconds: Some(30),           // 30 seconds
        }
    }
}

/// Workflow signal definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSignal {
    pub name: String,
    pub payload: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    pub sender: Option<String>,
}

/// Workflow query definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowQuery {
    pub name: String,
    pub args: serde_json::Value,
}

/// Workflow query result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowQueryResult {
    pub result: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

/// Workflow event for audit and monitoring
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WorkflowEvent {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub execution_id: Option<Uuid>,
    pub event_type: String,
    pub event_data: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub source: String,
}

/// Metrics aggregation period
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricsPeriod {
    Hour,
    Day,
    Week,
    Month,
}

/// Workflow metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowMetrics {
    pub workflow_id: Uuid,
    pub period: MetricsPeriod,
    pub total_executions: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    pub cancelled_executions: u64,
    pub average_duration_seconds: f64,
    pub median_duration_seconds: f64,
    pub min_duration_seconds: u64,
    pub max_duration_seconds: u64,
    pub error_rate: f64,
    pub throughput_per_hour: f64,
    pub timestamp: DateTime<Utc>,
}

/// System health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub service: String,
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub dependencies: HashMap<String, DependencyHealth>,
    pub metrics: Option<SystemMetrics>,
    pub timestamp: DateTime<Utc>,
}

/// Dependency health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyHealth {
    pub status: String,
    pub response_time_ms: Option<u64>,
    pub last_check: DateTime<Utc>,
    pub error: Option<String>,
}

/// System metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_usage_percent: f64,
    pub memory_usage_percent: f64,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub active_connections: u32,
    pub total_requests: u64,
    pub requests_per_second: f64,
    pub active_workflows: u32,
    pub active_executions: u32,
    pub queue_depth: u32,
}

/// Configuration for workflow validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationConfig {
    pub max_workflow_size_bytes: usize,
    pub max_activity_count: u32,
    pub max_nesting_depth: u32,
    pub allowed_activity_types: Vec<String>,
    pub required_fields: Vec<String>,
    pub custom_validators: Vec<String>,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            max_workflow_size_bytes: 1024 * 1024, // 1MB
            max_activity_count: 100,
            max_nesting_depth: 10,
            allowed_activity_types: vec![
                "email".to_string(),
                "database".to_string(),
                "http".to_string(),
                "file".to_string(),
                "approval".to_string(),
            ],
            required_fields: vec![
                "name".to_string(),
                "version".to_string(),
                "activities".to_string(),
            ],
            custom_validators: vec![],
        }
    }
}

/// Audit trail entry
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditEntry {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: Option<Uuid>,
    pub tenant_id: Uuid,
    pub changes: serde_json::Value,
    pub metadata: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Notification preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferences {
    pub email_enabled: bool,
    pub slack_enabled: bool,
    pub webhook_enabled: bool,
    pub email_events: Vec<String>,
    pub slack_events: Vec<String>,
    pub webhook_events: Vec<String>,
    pub webhook_url: Option<String>,
    pub slack_channel: Option<String>,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self {
            email_enabled: true,
            slack_enabled: false,
            webhook_enabled: false,
            email_events: vec![
                "workflow_failed".to_string(),
                "workflow_completed".to_string(),
            ],
            slack_events: vec![],
            webhook_events: vec![],
            webhook_url: None,
            slack_channel: None,
        }
    }
}

/// Workflow category for organization
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowCategory {
    UserManagement,
    FileProcessing,
    TenantOperations,
    SystemMaintenance,
    DataProcessing,
    Integration,
    Approval,
    Notification,
    Custom,
}

impl std::fmt::Display for WorkflowCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkflowCategory::UserManagement => write!(f, "user_management"),
            WorkflowCategory::FileProcessing => write!(f, "file_processing"),
            WorkflowCategory::TenantOperations => write!(f, "tenant_operations"),
            WorkflowCategory::SystemMaintenance => write!(f, "system_maintenance"),
            WorkflowCategory::DataProcessing => write!(f, "data_processing"),
            WorkflowCategory::Integration => write!(f, "integration"),
            WorkflowCategory::Approval => write!(f, "approval"),
            WorkflowCategory::Notification => write!(f, "notification"),
            WorkflowCategory::Custom => write!(f, "custom"),
        }
    }
}

/// Common validation traits
pub trait Validatable {
    type Error;
    fn validate(&self) -> Result<(), Self::Error>;
}

/// Common metadata structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Metadata {
    pub tags: Vec<String>,
    pub labels: HashMap<String, String>,
    pub annotations: HashMap<String, String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
}

impl Metadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_tag(mut self, tag: &str) -> Self {
        self.tags.push(tag.to_string());
        self
    }

    pub fn with_label(mut self, key: &str, value: &str) -> Self {
        self.labels.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_annotation(mut self, key: &str, value: &str) -> Self {
        self.annotations.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_custom_field(mut self, key: &str, value: serde_json::Value) -> Self {
        self.custom_fields.insert(key.to_string(), value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_status_display() {
        assert_eq!(WorkflowStatus::Draft.to_string(), "DRAFT");
        assert_eq!(WorkflowStatus::Active.to_string(), "ACTIVE");
        assert_eq!(WorkflowStatus::Error.to_string(), "ERROR");
    }

    #[test]
    fn test_execution_status_display() {
        assert_eq!(ExecutionStatus::Pending.to_string(), "PENDING");
        assert_eq!(ExecutionStatus::Running.to_string(), "RUNNING");
        assert_eq!(ExecutionStatus::Completed.to_string(), "COMPLETED");
    }

    #[test]
    fn test_priority_level_ordering() {
        assert!(PriorityLevel::Low < PriorityLevel::Normal);
        assert!(PriorityLevel::Normal < PriorityLevel::High);
        assert!(PriorityLevel::High < PriorityLevel::Critical);
    }

    #[test]
    fn test_metadata_builder() {
        let metadata = Metadata::new()
            .with_tag("test")
            .with_label("env", "dev")
            .with_annotation("description", "Test workflow")
            .with_custom_field("custom", serde_json::json!({"key": "value"}));

        assert_eq!(metadata.tags, vec!["test"]);
        assert_eq!(metadata.labels.get("env"), Some(&"dev".to_string()));
        assert_eq!(
            metadata.annotations.get("description"),
            Some(&"Test workflow".to_string())
        );
        assert!(metadata.custom_fields.contains_key("custom"));
    }

    #[test]
    fn test_pagination_params_default() {
        let params = PaginationParams::default();
        assert_eq!(params.limit, Some(50));
        assert_eq!(params.offset, Some(0));
        assert_eq!(params.cursor, None);
    }

    #[test]
    fn test_retry_policy_default() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.max_attempts, 3);
        assert_eq!(policy.initial_interval_seconds, 1);
        assert_eq!(policy.backoff_coefficient, 2.0);
        assert_eq!(policy.maximum_interval_seconds, 100);
        assert!(!policy.non_retryable_error_types.is_empty());
    }

    #[test]
    fn test_error_response_builder() {
        let error = ErrorResponse::new("ValidationError", "Invalid input")
            .with_code("VAL001")
            .with_request_id("req-123");

        assert_eq!(error.error, "ValidationError");
        assert_eq!(error.message, "Invalid input");
        assert_eq!(error.code, Some("VAL001".to_string()));
        assert_eq!(error.request_id, Some("req-123".to_string()));
    }

    #[test]
    fn test_success_response_builder() {
        let response = SuccessResponse::new("test data")
            .with_message("Operation successful")
            .with_request_id("req-456");

        assert_eq!(response.data, "test data");
        assert_eq!(response.message, Some("Operation successful".to_string()));
        assert_eq!(response.request_id, Some("req-456".to_string()));
    }
}
