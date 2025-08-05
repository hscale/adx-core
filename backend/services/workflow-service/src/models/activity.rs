//! Activity model definitions for the ADX CORE Workflow Service
//!
//! This module contains data structures for workflow activities including
//! activity definitions, configurations, execution tracking, and related entities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use super::{
    ActivityStatus, Metadata, PriorityLevel, RetryPolicy, TimeoutConfig, Validatable,
    ValidationConfig,
};

/// Activity type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityType {
    Email,
    Http,
    Database,
    File,
    Approval,
    Notification,
    Transform,
    Validation,
    Integration,
    Custom,
}

impl std::fmt::Display for ActivityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActivityType::Email => write!(f, "email"),
            ActivityType::Http => write!(f, "http"),
            ActivityType::Database => write!(f, "database"),
            ActivityType::File => write!(f, "file"),
            ActivityType::Approval => write!(f, "approval"),
            ActivityType::Notification => write!(f, "notification"),
            ActivityType::Transform => write!(f, "transform"),
            ActivityType::Validation => write!(f, "validation"),
            ActivityType::Integration => write!(f, "integration"),
            ActivityType::Custom => write!(f, "custom"),
        }
    }
}

/// Activity definition structure
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct Activity {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub activity_type: ActivityType,
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    pub configuration: ActivityConfiguration,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
    pub metadata: Metadata,
    pub is_active: bool,
    pub created_by: Uuid,
    pub updated_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Activity configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ActivityConfiguration {
    pub timeout_config: TimeoutConfig,
    pub retry_policy: RetryPolicy,
    pub resource_requirements: ResourceRequirements,
    pub environment_variables: HashMap<String, String>,
    pub parameters: HashMap<String, serde_json::Value>,
    pub execution_hints: ExecutionHints,
    pub error_handling: ErrorHandlingConfig,
    pub monitoring: MonitoringConfig,
}

/// Resource requirements for activity execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ResourceRequirements {
    #[validate(range(min = 0.1, max = 32.0))]
    pub cpu_cores: f64,
    #[validate(range(min = 64, max = 16384))]
    pub memory_mb: u32,
    #[validate(range(min = 100, max = 10000))]
    pub disk_mb: u32,
    pub network_access: bool,
    pub gpu_required: bool,
    pub preferred_worker_type: Option<String>,
}

/// Execution hints for activities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionHints {
    pub cache_enabled: bool,
    pub cache_ttl_seconds: Option<u64>,
    pub idempotent: bool,
    pub side_effects: bool,
    pub atomic: bool,
    pub preferred_worker: Option<String>,
    pub max_concurrent_executions: Option<u32>,
    pub execution_mode: ActivityExecutionMode,
}

/// Activity execution mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityExecutionMode {
    Synchronous,
    Asynchronous,
    Batch,
    Stream,
}

/// Error handling configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorHandlingConfig {
    pub error_mapping: HashMap<String, String>,
    pub failure_strategies: Vec<FailureStrategy>,
    pub compensation_activity: Option<String>,
    pub escalation_policy: Option<EscalationPolicy>,
}

/// Failure strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureStrategy {
    pub error_type: String,
    pub action: FailureAction,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// Failure action enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FailureAction {
    Retry,
    Skip,
    Fail,
    Compensate,
    Escalate,
    Transform,
}

/// Escalation policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscalationPolicy {
    pub levels: Vec<EscalationLevel>,
    pub timeout_seconds: u64,
    pub max_escalations: u32,
}

/// Escalation level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscalationLevel {
    pub level: u32,
    pub recipients: Vec<String>,
    pub notification_type: NotificationType,
    pub timeout_seconds: u64,
}

/// Notification type for escalations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    Email,
    Slack,
    Webhook,
    Sms,
    PagerDuty,
}

/// Monitoring configuration for activities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub metrics_enabled: bool,
    pub tracing_enabled: bool,
    pub custom_metrics: Vec<CustomMetric>,
    pub alerts: Vec<AlertRule>,
    pub health_checks: Vec<HealthCheck>,
}

/// Custom metric definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomMetric {
    pub name: String,
    pub metric_type: MetricType,
    pub description: String,
    pub labels: HashMap<String, String>,
    pub aggregation: AggregationType,
}

/// Metric type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Summary,
}

/// Aggregation type for metrics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AggregationType {
    Sum,
    Average,
    Min,
    Max,
    Count,
    Percentile,
}

/// Alert rule for activity monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub name: String,
    pub condition: String,
    pub threshold: f64,
    pub severity: AlertSeverity,
    pub notification_channels: Vec<String>,
    pub suppression_duration_seconds: Option<u64>,
}

/// Alert severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Health check configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub name: String,
    pub check_type: HealthCheckType,
    pub interval_seconds: u64,
    pub timeout_seconds: u64,
    pub failure_threshold: u32,
    pub success_threshold: u32,
}

/// Health check type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HealthCheckType {
    Http,
    Tcp,
    Command,
    Custom,
}

/// Activity instance tracking execution state
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ActivityInstance {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub execution_id: Uuid,
    pub instance_id: String,
    pub status: ActivityStatus,
    pub priority: PriorityLevel,
    pub input_data: serde_json::Value,
    pub output_data: Option<serde_json::Value>,
    pub error_details: Option<ActivityError>,
    pub worker_identity: Option<String>,
    pub task_token: Option<String>,
    pub attempt: u32,
    pub max_attempts: u32,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub timeout_at: Option<DateTime<Utc>>,
}

/// Activity error details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityError {
    pub error_type: String,
    pub error_message: String,
    pub error_code: Option<String>,
    pub stack_trace: Option<String>,
    pub retry_state: Option<RetryState>,
    pub source_location: Option<SourceLocation>,
    pub context: HashMap<String, serde_json::Value>,
}

/// Retry state for activities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryState {
    pub attempt: u32,
    pub max_attempts: u32,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub backoff_coefficient: f64,
    pub retry_interval_seconds: u64,
    pub last_failure_reason: String,
}

/// Source location for errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceLocation {
    pub file: String,
    pub line: u32,
    pub column: Option<u32>,
    pub function: Option<String>,
}

/// Activity template for reusable activity definitions
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct ActivityTemplate {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub activity_type: ActivityType,
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    pub template_data: ActivityTemplateData,
    pub metadata: Metadata,
    pub is_public: bool,
    pub created_by: Uuid,
    pub updated_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Activity template data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityTemplateData {
    pub default_configuration: ActivityConfiguration,
    pub parameter_definitions: Vec<ParameterDefinition>,
    pub input_schema_template: serde_json::Value,
    pub output_schema_template: serde_json::Value,
    pub documentation: String,
    pub examples: Vec<ActivityExample>,
}

/// Parameter definition for activity templates
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ParameterDefinition {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub parameter_type: String,
    pub required: bool,
    pub default_value: Option<serde_json::Value>,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub validation_rules: Vec<ValidationRule>,
    pub display_hints: DisplayHints,
}

/// Validation rule for parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    pub rule_type: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub error_message: Option<String>,
}

/// Display hints for UI rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayHints {
    pub widget_type: String,
    pub placeholder: Option<String>,
    pub help_text: Option<String>,
    pub group: Option<String>,
    pub order: Option<u32>,
    pub conditional_display: Option<String>,
}

/// Activity example for documentation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityExample {
    pub name: String,
    pub description: String,
    pub input_data: serde_json::Value,
    pub expected_output: serde_json::Value,
    pub configuration: ActivityConfiguration,
}

/// Activity creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateActivityRequest {
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub activity_type: ActivityType,
    pub configuration: ActivityConfiguration,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
    pub metadata: Option<Metadata>,
}

/// Activity update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateActivityRequest {
    #[validate(length(min = 3, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub configuration: Option<ActivityConfiguration>,
    pub input_schema: Option<serde_json::Value>,
    pub output_schema: Option<serde_json::Value>,
    pub metadata: Option<Metadata>,
    pub is_active: Option<bool>,
}

/// Activity execution request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ExecuteActivityRequest {
    pub activity_id: Uuid,
    pub input_data: serde_json::Value,
    pub priority: Option<PriorityLevel>,
    pub timeout_seconds: Option<u64>,
    pub retry_policy: Option<RetryPolicy>,
    pub idempotency_key: Option<String>,
    pub correlation_id: Option<String>,
}

/// Activity list filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityFilters {
    pub tenant_id: Option<Uuid>,
    pub activity_type: Option<ActivityType>,
    pub is_active: Option<bool>,
    pub created_by: Option<Uuid>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}

/// Activity metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityMetrics {
    pub activity_id: Uuid,
    pub total_executions: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    pub average_duration_ms: f64,
    pub success_rate: f64,
    pub error_rate: f64,
    pub throughput_per_hour: f64,
    pub last_execution_at: Option<DateTime<Utc>>,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

impl Default for ActivityConfiguration {
    fn default() -> Self {
        Self {
            timeout_config: TimeoutConfig::default(),
            retry_policy: RetryPolicy::default(),
            resource_requirements: ResourceRequirements::default(),
            environment_variables: HashMap::new(),
            parameters: HashMap::new(),
            execution_hints: ExecutionHints::default(),
            error_handling: ErrorHandlingConfig::default(),
            monitoring: MonitoringConfig::default(),
        }
    }
}

impl Default for ResourceRequirements {
    fn default() -> Self {
        Self {
            cpu_cores: 1.0,
            memory_mb: 256,
            disk_mb: 512,
            network_access: true,
            gpu_required: false,
            preferred_worker_type: None,
        }
    }
}

impl Default for ExecutionHints {
    fn default() -> Self {
        Self {
            cache_enabled: false,
            cache_ttl_seconds: None,
            idempotent: false,
            side_effects: true,
            atomic: true,
            preferred_worker: None,
            max_concurrent_executions: None,
            execution_mode: ActivityExecutionMode::Synchronous,
        }
    }
}

impl Default for ErrorHandlingConfig {
    fn default() -> Self {
        Self {
            error_mapping: HashMap::new(),
            failure_strategies: vec![],
            compensation_activity: None,
            escalation_policy: None,
        }
    }
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            metrics_enabled: true,
            tracing_enabled: true,
            custom_metrics: vec![],
            alerts: vec![],
            health_checks: vec![],
        }
    }
}

impl Validatable for Activity {
    type Error = validator::ValidationErrors;

    fn validate(&self) -> Result<(), Self::Error> {
        use validator::Validate;
        self.validate()
    }
}

impl Activity {
    /// Create a new activity
    pub fn new(
        tenant_id: Uuid,
        name: String,
        description: Option<String>,
        activity_type: ActivityType,
        configuration: ActivityConfiguration,
        input_schema: serde_json::Value,
        output_schema: serde_json::Value,
        created_by: Uuid,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            description,
            activity_type,
            version: "1.0.0".to_string(),
            configuration,
            input_schema,
            output_schema,
            metadata: Metadata::default(),
            is_active: true,
            created_by,
            updated_by: created_by,
            created_at: now,
            updated_at: now,
        }
    }

    /// Check if the activity is active
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    /// Activate the activity
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    /// Deactivate the activity
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    /// Update the configuration
    pub fn update_configuration(&mut self, configuration: ActivityConfiguration) {
        self.configuration = configuration;
        self.updated_at = Utc::now();
    }
}

impl ActivityInstance {
    /// Create a new activity instance
    pub fn new(
        activity_id: Uuid,
        execution_id: Uuid,
        instance_id: String,
        input_data: serde_json::Value,
        priority: PriorityLevel,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            activity_id,
            execution_id,
            instance_id,
            status: ActivityStatus::Scheduled,
            priority,
            input_data,
            output_data: None,
            error_details: None,
            worker_identity: None,
            task_token: None,
            attempt: 1,
            max_attempts: 3,
            scheduled_at: now,
            started_at: None,
            completed_at: None,
            last_heartbeat_at: None,
            timeout_at: None,
        }
    }

    /// Start the activity instance
    pub fn start(&mut self, worker_identity: String, task_token: String) {
        self.status = ActivityStatus::Started;
        self.worker_identity = Some(worker_identity);
        self.task_token = Some(task_token);
        self.started_at = Some(Utc::now());
    }

    /// Complete the activity instance
    pub fn complete(&mut self, output_data: serde_json::Value) {
        self.status = ActivityStatus::Completed;
        self.output_data = Some(output_data);
        self.completed_at = Some(Utc::now());
    }

    /// Fail the activity instance
    pub fn fail(&mut self, error: ActivityError) {
        self.status = ActivityStatus::Failed;
        self.error_details = Some(error);
        self.completed_at = Some(Utc::now());
    }

    /// Cancel the activity instance
    pub fn cancel(&mut self) {
        self.status = ActivityStatus::Cancelled;
        self.completed_at = Some(Utc::now());
    }

    /// Record a heartbeat
    pub fn heartbeat(&mut self) {
        self.last_heartbeat_at = Some(Utc::now());
    }

    /// Check if the instance can be retried
    pub fn can_retry(&self) -> bool {
        self.attempt < self.max_attempts
            && matches!(
                self.status,
                ActivityStatus::Failed | ActivityStatus::TimedOut
            )
    }

    /// Retry the activity instance
    pub fn retry(&mut self) {
        if self.can_retry() {
            self.status = ActivityStatus::Retrying;
            self.attempt += 1;
            self.worker_identity = None;
            self.task_token = None;
            self.started_at = None;
            self.completed_at = None;
        }
    }

    /// Get the execution duration in milliseconds
    pub fn duration_ms(&self) -> Option<u64> {
        if let (Some(started), Some(completed)) = (self.started_at, self.completed_at) {
            Some((completed.timestamp_millis() - started.timestamp_millis()) as u64)
        } else {
            None
        }
    }

    /// Check if the instance has timed out
    pub fn has_timed_out(&self) -> bool {
        if let Some(timeout_at) = self.timeout_at {
            Utc::now() > timeout_at
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_activity_creation() {
        let tenant_id = Uuid::new_v4();
        let created_by = Uuid::new_v4();
        let configuration = ActivityConfiguration::default();
        let input_schema = serde_json::json!({"type": "object"});
        let output_schema = serde_json::json!({"type": "object"});

        let activity = Activity::new(
            tenant_id,
            "Test Activity".to_string(),
            Some("Test description".to_string()),
            ActivityType::Email,
            configuration,
            input_schema,
            output_schema,
            created_by,
        );

        assert_eq!(activity.tenant_id, tenant_id);
        assert_eq!(activity.name, "Test Activity");
        assert_eq!(activity.activity_type, ActivityType::Email);
        assert_eq!(activity.created_by, created_by);
        assert!(activity.is_active());
    }

    #[test]
    fn test_activity_state_transitions() {
        let mut activity = Activity::new(
            Uuid::new_v4(),
            "Test".to_string(),
            None,
            ActivityType::Http,
            ActivityConfiguration::default(),
            serde_json::json!({}),
            serde_json::json!({}),
            Uuid::new_v4(),
        );

        // Test deactivation
        activity.deactivate();
        assert!(!activity.is_active());

        // Test activation
        activity.activate();
        assert!(activity.is_active());
    }

    #[test]
    fn test_activity_instance_lifecycle() {
        let activity_id = Uuid::new_v4();
        let execution_id = Uuid::new_v4();
        let instance_id = "test-instance".to_string();
        let input_data = serde_json::json!({"test": "data"});

        let mut instance = ActivityInstance::new(
            activity_id,
            execution_id,
            instance_id.clone(),
            input_data.clone(),
            PriorityLevel::Normal,
        );

        assert_eq!(instance.activity_id, activity_id);
        assert_eq!(instance.execution_id, execution_id);
        assert_eq!(instance.instance_id, instance_id);
        assert_eq!(instance.status, ActivityStatus::Scheduled);

        // Start the instance
        instance.start("worker-1".to_string(), "token-123".to_string());
        assert_eq!(instance.status, ActivityStatus::Started);
        assert!(instance.started_at.is_some());

        // Complete the instance
        let output_data = serde_json::json!({"result": "success"});
        instance.complete(output_data);
        assert_eq!(instance.status, ActivityStatus::Completed);
        assert!(instance.output_data.is_some());
        assert!(instance.completed_at.is_some());
    }

    #[test]
    fn test_activity_instance_retry_logic() {
        let mut instance = ActivityInstance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "test".to_string(),
            serde_json::json!({}),
            PriorityLevel::Normal,
        );

        instance.max_attempts = 3;

        // Fail the instance
        let error = ActivityError {
            error_type: "TestError".to_string(),
            error_message: "Test error".to_string(),
            error_code: None,
            stack_trace: None,
            retry_state: None,
            source_location: None,
            context: HashMap::new(),
        };
        instance.fail(error);

        // Should be able to retry
        assert!(instance.can_retry());

        // Retry the instance
        instance.retry();
        assert_eq!(instance.status, ActivityStatus::Retrying);
        assert_eq!(instance.attempt, 2);

        // After max attempts, should not be able to retry
        instance.attempt = 3;
        instance.fail(ActivityError {
            error_type: "TestError".to_string(),
            error_message: "Final error".to_string(),
            error_code: None,
            stack_trace: None,
            retry_state: None,
            source_location: None,
            context: HashMap::new(),
        });

        assert!(!instance.can_retry());
    }

    #[test]
    fn test_activity_type_display() {
        assert_eq!(ActivityType::Email.to_string(), "email");
        assert_eq!(ActivityType::Http.to_string(), "http");
        assert_eq!(ActivityType::Database.to_string(), "database");
    }

    #[test]
    fn test_alert_severity_ordering() {
        assert!(AlertSeverity::Info < AlertSeverity::Warning);
        assert!(AlertSeverity::Warning < AlertSeverity::Error);
        assert!(AlertSeverity::Error < AlertSeverity::Critical);
    }
}
