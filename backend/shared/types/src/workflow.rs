//! Workflow orchestration types for Temporal integration

use crate::{common::AdxError, EntityId, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

/// Workflow definition entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowDefinition {
    /// Unique workflow definition identifier
    pub id: EntityId,
    /// Tenant ID this workflow belongs to
    pub tenant_id: EntityId,
    /// User ID who created the workflow
    pub created_by: EntityId,
    /// Workflow name
    pub name: String,
    /// Workflow description
    pub description: Option<String>,
    /// Workflow type identifier
    pub workflow_type: String,
    /// Workflow version
    pub version: String,
    /// Workflow definition schema
    pub definition: WorkflowSchema,
    /// Whether this workflow is active
    pub is_active: bool,
    /// Workflow tags for organization
    pub tags: Vec<String>,
    /// Default timeout in seconds
    pub default_timeout_seconds: Option<u64>,
    /// Default retry policy
    pub retry_policy: Option<RetryPolicy>,
    /// Workflow creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// Workflow deletion timestamp (soft delete)
    pub deleted_at: Option<Timestamp>,
}

/// Workflow schema definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowSchema {
    /// Input parameter schema
    pub input_schema: serde_json::Value,
    /// Output parameter schema
    pub output_schema: Option<serde_json::Value>,
    /// Workflow steps/activities
    pub activities: Vec<ActivityDefinition>,
    /// Workflow configuration
    pub config: WorkflowConfig,
}

/// Activity definition within a workflow
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityDefinition {
    /// Activity name
    pub name: String,
    /// Activity type
    pub activity_type: String,
    /// Activity configuration
    pub config: ActivityConfig,
    /// Input mapping from workflow context
    pub input_mapping: HashMap<String, String>,
    /// Output mapping to workflow context
    pub output_mapping: HashMap<String, String>,
    /// Activity dependencies (must complete before this)
    pub depends_on: Vec<String>,
    /// Retry policy for this activity
    pub retry_policy: Option<RetryPolicy>,
    /// Timeout for this activity in seconds
    pub timeout_seconds: Option<u64>,
}

/// Activity configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityConfig {
    /// Activity-specific parameters
    pub parameters: HashMap<String, serde_json::Value>,
    /// Environment variables
    pub environment: HashMap<String, String>,
    /// Resource requirements
    pub resources: Option<ActivityResources>,
}

/// Activity resource requirements
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityResources {
    /// CPU requirements (in cores)
    pub cpu: Option<f64>,
    /// Memory requirements (in MB)
    pub memory_mb: Option<u64>,
    /// Disk space requirements (in MB)
    pub disk_mb: Option<u64>,
}

/// Workflow configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowConfig {
    /// Workflow execution timeout in seconds
    pub execution_timeout_seconds: Option<u64>,
    /// Task timeout in seconds
    pub task_timeout_seconds: Option<u64>,
    /// Workflow ID reuse policy
    pub workflow_id_reuse_policy: WorkflowIdReusePolicy,
    /// Cron schedule (if applicable)
    pub cron_schedule: Option<String>,
    /// Search attributes for workflow visibility
    pub search_attributes: HashMap<String, String>,
    /// Memo data
    pub memo: HashMap<String, serde_json::Value>,
}

/// Workflow ID reuse policy
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowIdReusePolicy {
    /// Allow duplicate workflow IDs
    AllowDuplicate,
    /// Allow duplicate if not running
    AllowDuplicateFailedOnly,
    /// Reject duplicate workflow IDs
    RejectDuplicate,
    /// Terminate and start new if duplicate
    TerminateIfRunning,
}

/// Retry policy configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RetryPolicy {
    /// Maximum number of attempts
    pub max_attempts: u32,
    /// Initial retry interval in seconds
    pub initial_interval_seconds: u64,
    /// Backoff coefficient
    pub backoff_coefficient: f64,
    /// Maximum retry interval in seconds
    pub maximum_interval_seconds: u64,
    /// Non-retryable error types
    pub non_retryable_error_types: Vec<String>,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_interval_seconds: 1,
            backoff_coefficient: 2.0,
            maximum_interval_seconds: 60,
            non_retryable_error_types: vec![],
        }
    }
}

/// Workflow execution entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowExecution {
    /// Unique execution identifier
    pub id: EntityId,
    /// Workflow definition ID
    pub workflow_definition_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User who started the execution
    pub started_by: EntityId,
    /// Temporal workflow ID
    pub workflow_id: String,
    /// Temporal run ID
    pub run_id: String,
    /// Execution status
    pub status: WorkflowExecutionStatus,
    /// Input parameters
    pub input: serde_json::Value,
    /// Output result (if completed)
    pub output: Option<serde_json::Value>,
    /// Error information (if failed)
    pub error: Option<WorkflowError>,
    /// Execution start timestamp
    pub started_at: Timestamp,
    /// Execution completion timestamp
    pub completed_at: Option<Timestamp>,
    /// Last heartbeat timestamp
    pub last_heartbeat_at: Option<Timestamp>,
    /// Execution metadata
    pub metadata: WorkflowExecutionMetadata,
}

/// Workflow execution status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowExecutionStatus {
    /// Workflow is running
    Running,
    /// Workflow completed successfully
    Completed,
    /// Workflow failed
    Failed,
    /// Workflow was cancelled
    Cancelled,
    /// Workflow was terminated
    Terminated,
    /// Workflow timed out
    TimedOut,
    /// Workflow is continued as new
    ContinuedAsNew,
}

/// Workflow execution metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowExecutionMetadata {
    /// Task queue name
    pub task_queue: String,
    /// Workflow type
    pub workflow_type: String,
    /// Namespace
    pub namespace: String,
    /// Search attributes
    pub search_attributes: HashMap<String, String>,
    /// Memo
    pub memo: HashMap<String, serde_json::Value>,
    /// Parent workflow execution (if child workflow)
    pub parent_execution: Option<ParentExecution>,
}

/// Parent workflow execution information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParentExecution {
    /// Parent workflow ID
    pub workflow_id: String,
    /// Parent run ID
    pub run_id: String,
    /// Parent namespace
    pub namespace: String,
}

/// Workflow error information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowError {
    /// Error type
    pub error_type: String,
    /// Error message
    pub message: String,
    /// Error details
    pub details: Option<serde_json::Value>,
    /// Stack trace (if available)
    pub stack_trace: Option<String>,
    /// When the error occurred
    pub occurred_at: Timestamp,
}

/// Activity execution entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityExecution {
    /// Unique activity execution identifier
    pub id: EntityId,
    /// Workflow execution ID
    pub workflow_execution_id: EntityId,
    /// Activity name
    pub activity_name: String,
    /// Activity type
    pub activity_type: String,
    /// Activity execution status
    pub status: ActivityExecutionStatus,
    /// Activity input
    pub input: serde_json::Value,
    /// Activity output (if completed)
    pub output: Option<serde_json::Value>,
    /// Error information (if failed)
    pub error: Option<ActivityError>,
    /// Attempt number (for retries)
    pub attempt: u32,
    /// Activity start timestamp
    pub started_at: Timestamp,
    /// Activity completion timestamp
    pub completed_at: Option<Timestamp>,
    /// Last heartbeat timestamp
    pub last_heartbeat_at: Option<Timestamp>,
}

/// Activity execution status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityExecutionStatus {
    /// Activity is scheduled
    Scheduled,
    /// Activity is running
    Running,
    /// Activity completed successfully
    Completed,
    /// Activity failed
    Failed,
    /// Activity was cancelled
    Cancelled,
    /// Activity timed out
    TimedOut,
}

/// Activity error information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActivityError {
    /// Error type
    pub error_type: String,
    /// Error message
    pub message: String,
    /// Error details
    pub details: Option<serde_json::Value>,
    /// Whether this error is retryable
    pub is_retryable: bool,
    /// When the error occurred
    pub occurred_at: Timestamp,
}

/// Workflow schedule entity for cron-based workflows
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowSchedule {
    /// Unique schedule identifier
    pub id: EntityId,
    /// Workflow definition ID
    pub workflow_definition_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User who created the schedule
    pub created_by: EntityId,
    /// Schedule name
    pub name: String,
    /// Cron expression
    pub cron_expression: String,
    /// Timezone for the schedule
    pub timezone: String,
    /// Whether the schedule is active
    pub is_active: bool,
    /// Input parameters for scheduled executions
    pub input: serde_json::Value,
    /// Next scheduled execution time
    pub next_execution_at: Option<Timestamp>,
    /// Last execution time
    pub last_execution_at: Option<Timestamp>,
    /// Schedule creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
}

/// Workflow template for predefined workflows
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowTemplate {
    /// Unique template identifier
    pub id: EntityId,
    /// Template name
    pub name: String,
    /// Template description
    pub description: String,
    /// Template category
    pub category: String,
    /// Template tags
    pub tags: Vec<String>,
    /// Template schema
    pub template_schema: WorkflowSchema,
    /// Whether this is a system template
    pub is_system: bool,
    /// Template icon URL
    pub icon_url: Option<String>,
    /// Template creation timestamp
    pub created_at: Timestamp,
    /// Template version
    pub version: String,
}

/// Workflow creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateWorkflowRequest {
    /// Workflow name
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    /// Workflow description
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    /// Workflow type
    #[validate(length(min = 1, max = 100))]
    pub workflow_type: String,
    /// Workflow definition
    pub definition: WorkflowSchema,
    /// Workflow tags
    pub tags: Option<Vec<String>>,
    /// Default timeout in seconds
    #[validate(range(min = 1, max = 86400))] // Max 24 hours
    pub default_timeout_seconds: Option<u64>,
    /// Retry policy
    pub retry_policy: Option<RetryPolicy>,
}

/// Workflow execution request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ExecuteWorkflowRequest {
    /// Workflow definition ID
    pub workflow_definition_id: EntityId,
    /// Custom workflow ID (optional)
    #[validate(length(max = 255))]
    pub workflow_id: Option<String>,
    /// Input parameters
    pub input: serde_json::Value,
    /// Task queue to use
    #[validate(length(min = 1, max = 100))]
    pub task_queue: Option<String>,
    /// Execution timeout in seconds
    #[validate(range(min = 1, max = 86400))]
    pub timeout_seconds: Option<u64>,
    /// Search attributes
    pub search_attributes: Option<HashMap<String, String>>,
    /// Memo data
    pub memo: Option<HashMap<String, serde_json::Value>>,
}

/// Workflow search criteria
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowSearchCriteria {
    /// Filter by workflow type
    pub workflow_type: Option<String>,
    /// Filter by status
    pub status: Option<WorkflowExecutionStatus>,
    /// Filter by date range
    pub started_after: Option<Timestamp>,
    pub started_before: Option<Timestamp>,
    /// Filter by tags
    pub tags: Vec<String>,
    /// Filter by user who started
    pub started_by: Option<EntityId>,
    /// Search in workflow names and descriptions
    pub search_term: Option<String>,
    /// Search attributes filter
    pub search_attributes: HashMap<String, String>,
}

/// Workflow statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowStatistics {
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Total workflow executions
    pub total_executions: u64,
    /// Executions by status
    pub executions_by_status: HashMap<WorkflowExecutionStatus, u64>,
    /// Average execution time in seconds
    pub avg_execution_time_seconds: Option<f64>,
    /// Success rate (0.0 to 1.0)
    pub success_rate: f64,
    /// Most used workflow types
    pub popular_workflow_types: Vec<WorkflowTypeStats>,
    /// Statistics calculation timestamp
    pub calculated_at: Timestamp,
}

/// Workflow type statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowTypeStats {
    /// Workflow type
    pub workflow_type: String,
    /// Number of executions
    pub execution_count: u64,
    /// Success rate for this type
    pub success_rate: f64,
    /// Average execution time
    pub avg_execution_time_seconds: Option<f64>,
}

/// Signal definition for workflow communication
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SignalDefinition {
    /// Signal name
    pub name: String,
    /// Signal input schema
    pub input_schema: serde_json::Value,
    /// Signal description
    pub description: Option<String>,
}

/// Query definition for workflow state queries
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryDefinition {
    /// Query name
    pub name: String,
    /// Query input schema
    pub input_schema: Option<serde_json::Value>,
    /// Query output schema
    pub output_schema: serde_json::Value,
    /// Query description
    pub description: Option<String>,
}

/// Workflow signal request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SendSignalRequest {
    /// Workflow execution ID
    pub execution_id: EntityId,
    /// Signal name
    #[validate(length(min = 1, max = 100))]
    pub signal_name: String,
    /// Signal input
    pub input: serde_json::Value,
}

/// Workflow query request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct QueryWorkflowRequest {
    /// Workflow execution ID
    pub execution_id: EntityId,
    /// Query name
    #[validate(length(min = 1, max = 100))]
    pub query_name: String,
    /// Query input
    pub input: Option<serde_json::Value>,
}

/// Workflow errors specific to workflow operations
#[derive(Debug, Clone, PartialEq)]
pub enum WorkflowError {
    /// Workflow definition not found
    WorkflowDefinitionNotFound,
    /// Workflow execution not found
    WorkflowExecutionNotFound,
    /// Invalid workflow definition
    InvalidWorkflowDefinition(String),
    /// Workflow execution failed
    WorkflowExecutionFailed(String),
    /// Activity execution failed
    ActivityExecutionFailed(String),
    /// Workflow timeout
    WorkflowTimeout,
    /// Activity timeout
    ActivityTimeout,
    /// Invalid workflow input
    InvalidWorkflowInput(String),
    /// Workflow already running
    WorkflowAlreadyRunning,
    /// Schedule not found
    ScheduleNotFound,
    /// Invalid cron expression
    InvalidCronExpression(String),
    /// Template not found
    TemplateNotFound,
    /// Temporal service error
    TemporalServiceError(String),
}

impl From<WorkflowError> for AdxError {
    fn from(workflow_error: WorkflowError) -> Self {
        match workflow_error {
            WorkflowError::WorkflowDefinitionNotFound => AdxError::NotFound {
                resource_type: "WorkflowDefinition".to_string(),
                resource_id: "unknown".to_string(),
            },
            WorkflowError::WorkflowExecutionNotFound => AdxError::NotFound {
                resource_type: "WorkflowExecution".to_string(),
                resource_id: "unknown".to_string(),
            },
            WorkflowError::InvalidWorkflowDefinition(msg) => AdxError::Validation {
                message: format!("Invalid workflow definition: {}", msg),
                field_errors: std::collections::HashMap::new(),
            },
            WorkflowError::WorkflowExecutionFailed(msg) => AdxError::Workflow {
                workflow_id: "unknown".to_string(),
                message: format!("Workflow execution failed: {}", msg),
            },
            WorkflowError::ActivityExecutionFailed(msg) => AdxError::Workflow {
                workflow_id: "unknown".to_string(),
                message: format!("Activity execution failed: {}", msg),
            },
            WorkflowError::WorkflowTimeout => AdxError::Workflow {
                workflow_id: "unknown".to_string(),
                message: "Workflow execution timed out".to_string(),
            },
            WorkflowError::ActivityTimeout => AdxError::Workflow {
                workflow_id: "unknown".to_string(),
                message: "Activity execution timed out".to_string(),
            },
            WorkflowError::InvalidWorkflowInput(msg) => AdxError::Validation {
                message: format!("Invalid workflow input: {}", msg),
                field_errors: std::collections::HashMap::new(),
            },
            WorkflowError::WorkflowAlreadyRunning => AdxError::Conflict {
                message: "Workflow is already running".to_string(),
            },
            WorkflowError::ScheduleNotFound => AdxError::NotFound {
                resource_type: "WorkflowSchedule".to_string(),
                resource_id: "unknown".to_string(),
            },
            WorkflowError::InvalidCronExpression(msg) => AdxError::Validation {
                message: format!("Invalid cron expression: {}", msg),
                field_errors: std::collections::HashMap::new(),
            },
            WorkflowError::TemplateNotFound => AdxError::NotFound {
                resource_type: "WorkflowTemplate".to_string(),
                resource_id: "unknown".to_string(),
            },
            WorkflowError::TemporalServiceError(msg) => AdxError::ExternalService {
                service: "Temporal".to_string(),
                message: msg,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_execution_status_serialization() {
        let status = WorkflowExecutionStatus::Running;
        let serialized = serde_json::to_string(&status).unwrap();
        assert_eq!(serialized, "\"running\"");

        let deserialized: WorkflowExecutionStatus = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, WorkflowExecutionStatus::Running);
    }

    #[test]
    fn test_activity_execution_status_serialization() {
        let status = ActivityExecutionStatus::Completed;
        let serialized = serde_json::to_string(&status).unwrap();
        assert_eq!(serialized, "\"completed\"");
    }

    #[test]
    fn test_workflow_id_reuse_policy_serialization() {
        let policy = WorkflowIdReusePolicy::AllowDuplicate;
        let serialized = serde_json::to_string(&policy).unwrap();
        assert_eq!(serialized, "\"allow_duplicate\"");
    }

    #[test]
    fn test_retry_policy_default() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.max_attempts, 3);
        assert_eq!(policy.initial_interval_seconds, 1);
        assert_eq!(policy.backoff_coefficient, 2.0);
        assert_eq!(policy.maximum_interval_seconds, 60);
        assert!(policy.non_retryable_error_types.is_empty());
    }

    #[test]
    fn test_workflow_error_conversion() {
        let workflow_error = WorkflowError::InvalidWorkflowDefinition("test error".to_string());
        let adx_error: AdxError = workflow_error.into();

        match adx_error {
            AdxError::Validation { message, .. } => {
                assert_eq!(message, "Invalid workflow definition: test error");
            }
            _ => panic!("Expected Validation error"),
        }
    }

    #[test]
    fn test_workflow_schema_structure() {
        let schema = WorkflowSchema {
            input_schema: serde_json::json!({"type": "object"}),
            output_schema: None,
            activities: vec![],
            config: WorkflowConfig {
                execution_timeout_seconds: Some(3600),
                task_timeout_seconds: Some(60),
                workflow_id_reuse_policy: WorkflowIdReusePolicy::AllowDuplicate,
                cron_schedule: None,
                search_attributes: HashMap::new(),
                memo: HashMap::new(),
            },
        };

        assert!(schema.activities.is_empty());
        assert_eq!(schema.config.execution_timeout_seconds, Some(3600));
    }

    #[test]
    fn test_activity_definition_dependencies() {
        let activity = ActivityDefinition {
            name: "test_activity".to_string(),
            activity_type: "email".to_string(),
            config: ActivityConfig {
                parameters: HashMap::new(),
                environment: HashMap::new(),
                resources: None,
            },
            input_mapping: HashMap::new(),
            output_mapping: HashMap::new(),
            depends_on: vec!["previous_activity".to_string()],
            retry_policy: None,
            timeout_seconds: Some(30),
        };

        assert_eq!(activity.depends_on.len(), 1);
        assert_eq!(activity.depends_on[0], "previous_activity");
    }
}
