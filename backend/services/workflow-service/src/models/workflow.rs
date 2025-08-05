//! Workflow model definitions for the ADX CORE Workflow Service
//!
//! This module contains the core workflow data structures including
//! workflow definitions, configurations, and related entities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use super::{
    ActivityStatus, ExecutionStatus, Metadata, PriorityLevel, RetryPolicy, TimeoutConfig,
    Validatable, ValidationConfig, WorkflowCategory, WorkflowStatus,
};

/// Main workflow definition structure
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct Workflow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    pub category: WorkflowCategory,
    pub status: WorkflowStatus,
    pub priority: PriorityLevel,
    pub definition: serde_json::Value,
    pub configuration: WorkflowConfiguration,
    pub metadata: Metadata,
    pub created_by: Uuid,
    pub updated_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
    pub archived_at: Option<DateTime<Utc>>,
}

/// Workflow configuration structure
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowConfiguration {
    pub timeout_config: TimeoutConfig,
    pub retry_policy: RetryPolicy,
    pub notification_preferences: NotificationPreferences,
    pub validation_config: ValidationConfig,
    pub execution_config: ExecutionConfiguration,
    pub scheduling_config: Option<SchedulingConfiguration>,
    pub environment_variables: HashMap<String, String>,
    pub resource_limits: ResourceLimits,
}

/// Notification preferences for workflows
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferences {
    pub email_enabled: bool,
    pub slack_enabled: bool,
    pub webhook_enabled: bool,
    pub email_recipients: Vec<String>,
    pub slack_channels: Vec<String>,
    pub webhook_urls: Vec<String>,
    pub notify_on_start: bool,
    pub notify_on_completion: bool,
    pub notify_on_failure: bool,
    pub notify_on_timeout: bool,
}

/// Execution configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ExecutionConfiguration {
    #[validate(range(min = 1, max = 1000))]
    pub max_concurrent_executions: u32,
    pub enable_parallel_execution: bool,
    pub execution_mode: ExecutionMode,
    pub task_queue: String,
    pub worker_identity: Option<String>,
    pub isolation_level: IsolationLevel,
    pub resource_allocation: ResourceAllocation,
}

/// Execution mode enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Sequential,
    Parallel,
    Conditional,
    EventDriven,
}

/// Isolation level for workflow execution
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IsolationLevel {
    None,
    Process,
    Container,
    Virtual,
}

/// Resource allocation for workflow execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ResourceAllocation {
    #[validate(range(min = 0.1, max = 32.0))]
    pub cpu_cores: f64,
    #[validate(range(min = 128, max = 32768))]
    pub memory_mb: u32,
    #[validate(range(min = 1, max = 10000))]
    pub disk_mb: u32,
    pub gpu_enabled: bool,
    pub network_bandwidth_mbps: Option<u32>,
}

/// Resource limits for workflows
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ResourceLimits {
    #[validate(range(min = 1, max = 86400))]
    pub max_execution_time_seconds: u64,
    #[validate(range(min = 1, max = 1000000))]
    pub max_memory_usage_mb: u32,
    #[validate(range(min = 1, max = 10000))]
    pub max_cpu_usage_percent: u32,
    #[validate(range(min = 1, max = 100000))]
    pub max_disk_usage_mb: u32,
    #[validate(range(min = 1, max = 1000))]
    pub max_network_requests: u32,
}

/// Scheduling configuration for workflows
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SchedulingConfiguration {
    pub enabled: bool,
    #[validate(length(min = 1, max = 100))]
    pub cron_expression: String,
    pub timezone: String,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub max_executions: Option<u32>,
    pub overlap_policy: OverlapPolicy,
    pub catchup_enabled: bool,
}

/// Overlap policy for scheduled workflows
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OverlapPolicy {
    Allow,
    Skip,
    Terminate,
    BufferOne,
    BufferAll,
}

/// Workflow definition structure
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowDefinition {
    #[validate(length(min = 1, max = 50))]
    pub version: String,
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub inputs: Vec<WorkflowInput>,
    pub outputs: Vec<WorkflowOutput>,
    pub activities: Vec<ActivityDefinition>,
    pub flows: Vec<WorkflowFlow>,
    pub error_handlers: Vec<ErrorHandler>,
    pub compensation_handlers: Vec<CompensationHandler>,
}

/// Workflow input definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowInput {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub data_type: String,
    pub required: bool,
    pub default_value: Option<serde_json::Value>,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub validation_rules: Vec<ValidationRule>,
}

/// Workflow output definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowOutput {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub data_type: String,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub source: OutputSource,
}

/// Output source specification
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OutputSource {
    Activity { activity_id: String, field: String },
    Input { input_name: String },
    Constant { value: serde_json::Value },
    Expression { expression: String },
}

/// Activity definition within a workflow
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ActivityDefinition {
    #[validate(length(min = 1, max = 100))]
    pub id: String,
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub activity_type: String,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub inputs: HashMap<String, InputBinding>,
    pub outputs: Vec<String>,
    pub configuration: ActivityConfiguration,
    pub conditions: Vec<ActivityCondition>,
    pub retry_policy: Option<RetryPolicy>,
    pub timeout_config: Option<TimeoutConfig>,
}

/// Input binding for activity
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputBinding {
    WorkflowInput { name: String },
    ActivityOutput { activity_id: String, output: String },
    Constant { value: serde_json::Value },
    Expression { expression: String },
    Variable { name: String },
}

/// Activity configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityConfiguration {
    pub parameters: HashMap<String, serde_json::Value>,
    pub environment_variables: HashMap<String, String>,
    pub resource_requirements: ResourceAllocation,
    pub execution_hints: ExecutionHints,
}

/// Execution hints for activities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionHints {
    pub preferred_worker: Option<String>,
    pub cache_enabled: bool,
    pub cache_ttl_seconds: Option<u64>,
    pub idempotent: bool,
    pub side_effects: bool,
}

/// Activity condition for conditional execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ActivityCondition {
    #[validate(length(min = 1, max = 1000))]
    pub expression: String,
    pub condition_type: ConditionType,
    pub failure_action: FailureAction,
}

/// Condition type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConditionType {
    PreCondition,
    PostCondition,
    ContinueCondition,
    SkipCondition,
}

/// Failure action for condition failures
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FailureAction {
    Fail,
    Skip,
    Retry,
    Compensate,
    Continue,
}

/// Workflow flow definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowFlow {
    #[validate(length(min = 1, max = 100))]
    pub from_activity: String,
    #[validate(length(min = 1, max = 100))]
    pub to_activity: String,
    pub conditions: Vec<FlowCondition>,
    pub flow_type: FlowType,
}

/// Flow condition for workflow transitions
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FlowCondition {
    #[validate(length(min = 1, max = 1000))]
    pub expression: String,
    pub condition_type: FlowConditionType,
}

/// Flow condition type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlowConditionType {
    Success,
    Failure,
    Always,
    Custom,
}

/// Flow type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlowType {
    Sequential,
    Parallel,
    Conditional,
    Loop,
    Switch,
}

/// Error handler definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ErrorHandler {
    #[validate(length(min = 1, max = 100))]
    pub id: String,
    pub error_types: Vec<String>,
    pub handler_type: ErrorHandlerType,
    pub actions: Vec<ErrorAction>,
}

/// Error handler type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorHandlerType {
    Retry,
    Compensate,
    Escalate,
    Ignore,
    Custom,
}

/// Error action definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ErrorAction {
    RetryActivity {
        activity_id: String,
        max_attempts: u32,
    },
    ExecuteActivity {
        activity_id: String,
    },
    SendNotification {
        message: String,
        recipients: Vec<String>,
    },
    SetVariable {
        name: String,
        value: serde_json::Value,
    },
    TerminateWorkflow {
        reason: String,
    },
}

/// Compensation handler definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CompensationHandler {
    #[validate(length(min = 1, max = 100))]
    pub id: String,
    pub trigger_conditions: Vec<String>,
    pub compensation_activities: Vec<String>,
    pub compensation_order: CompensationOrder,
}

/// Compensation order enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompensationOrder {
    Reverse,
    Forward,
    Parallel,
    Custom,
}

/// Validation rule for inputs
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ValidationRule {
    #[validate(length(min = 1, max = 50))]
    pub rule_type: String,
    pub parameters: HashMap<String, serde_json::Value>,
    #[validate(length(max = 200))]
    pub error_message: Option<String>,
}

/// Workflow creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateWorkflowRequest {
    #[validate(length(min = 3, max = 255))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub category: WorkflowCategory,
    pub priority: PriorityLevel,
    pub definition: WorkflowDefinition,
    pub configuration: WorkflowConfiguration,
    pub metadata: Option<Metadata>,
}

/// Workflow update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateWorkflowRequest {
    #[validate(length(min = 3, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub category: Option<WorkflowCategory>,
    pub priority: Option<PriorityLevel>,
    pub status: Option<WorkflowStatus>,
    pub definition: Option<WorkflowDefinition>,
    pub configuration: Option<WorkflowConfiguration>,
    pub metadata: Option<Metadata>,
}

/// Workflow start request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct StartWorkflowRequest {
    pub workflow_id: Uuid,
    pub input_data: HashMap<String, serde_json::Value>,
    pub priority: Option<PriorityLevel>,
    pub scheduled_time: Option<DateTime<Utc>>,
    pub idempotency_key: Option<String>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<Metadata>,
}

/// Workflow signal request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowSignalRequest {
    #[validate(length(min = 1, max = 100))]
    pub signal_name: String,
    pub payload: serde_json::Value,
    pub execution_id: Option<Uuid>,
}

/// Workflow query request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowQueryRequest {
    #[validate(length(min = 1, max = 100))]
    pub query_name: String,
    pub args: serde_json::Value,
    pub execution_id: Option<Uuid>,
}

/// Workflow list filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowFilters {
    pub tenant_id: Option<Uuid>,
    pub status: Option<WorkflowStatus>,
    pub category: Option<WorkflowCategory>,
    pub priority: Option<PriorityLevel>,
    pub created_by: Option<Uuid>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}

impl Default for WorkflowConfiguration {
    fn default() -> Self {
        Self {
            timeout_config: TimeoutConfig::default(),
            retry_policy: RetryPolicy::default(),
            notification_preferences: NotificationPreferences::default(),
            validation_config: ValidationConfig::default(),
            execution_config: ExecutionConfiguration::default(),
            scheduling_config: None,
            environment_variables: HashMap::new(),
            resource_limits: ResourceLimits::default(),
        }
    }
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self {
            email_enabled: true,
            slack_enabled: false,
            webhook_enabled: false,
            email_recipients: vec![],
            slack_channels: vec![],
            webhook_urls: vec![],
            notify_on_start: false,
            notify_on_completion: true,
            notify_on_failure: true,
            notify_on_timeout: true,
        }
    }
}

impl Default for ExecutionConfiguration {
    fn default() -> Self {
        Self {
            max_concurrent_executions: 10,
            enable_parallel_execution: true,
            execution_mode: ExecutionMode::Sequential,
            task_queue: "default".to_string(),
            worker_identity: None,
            isolation_level: IsolationLevel::Process,
            resource_allocation: ResourceAllocation::default(),
        }
    }
}

impl Default for ResourceAllocation {
    fn default() -> Self {
        Self {
            cpu_cores: 1.0,
            memory_mb: 512,
            disk_mb: 1024,
            gpu_enabled: false,
            network_bandwidth_mbps: None,
        }
    }
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_execution_time_seconds: 3600, // 1 hour
            max_memory_usage_mb: 2048,        // 2GB
            max_cpu_usage_percent: 80,
            max_disk_usage_mb: 5120, // 5GB
            max_network_requests: 1000,
        }
    }
}

impl Validatable for Workflow {
    type Error = validator::ValidationErrors;

    fn validate(&self) -> Result<(), Self::Error> {
        use validator::Validate;
        self.validate()
    }
}

impl Workflow {
    /// Create a new workflow instance
    pub fn new(
        tenant_id: Uuid,
        name: String,
        description: Option<String>,
        category: WorkflowCategory,
        definition: WorkflowDefinition,
        configuration: WorkflowConfiguration,
        created_by: Uuid,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            description,
            version: definition.version.clone(),
            category,
            status: WorkflowStatus::Draft,
            priority: PriorityLevel::Normal,
            definition: serde_json::to_value(definition).unwrap_or_default(),
            configuration,
            metadata: Metadata::default(),
            created_by,
            updated_by: created_by,
            created_at: now,
            updated_at: now,
            published_at: None,
            archived_at: None,
        }
    }

    /// Check if the workflow is active
    pub fn is_active(&self) -> bool {
        self.status == WorkflowStatus::Active
    }

    /// Check if the workflow is draft
    pub fn is_draft(&self) -> bool {
        self.status == WorkflowStatus::Draft
    }

    /// Check if the workflow is archived
    pub fn is_archived(&self) -> bool {
        self.status == WorkflowStatus::Archived
    }

    /// Get the workflow definition as typed struct
    pub fn get_definition(&self) -> Result<WorkflowDefinition, serde_json::Error> {
        serde_json::from_value(self.definition.clone())
    }

    /// Update the workflow definition
    pub fn update_definition(
        &mut self,
        definition: WorkflowDefinition,
    ) -> Result<(), serde_json::Error> {
        self.definition = serde_json::to_value(definition)?;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Publish the workflow
    pub fn publish(&mut self) {
        self.status = WorkflowStatus::Active;
        self.published_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Archive the workflow
    pub fn archive(&mut self) {
        self.status = WorkflowStatus::Archived;
        self.archived_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Pause the workflow
    pub fn pause(&mut self) {
        self.status = WorkflowStatus::Paused;
        self.updated_at = Utc::now();
    }

    /// Resume the workflow
    pub fn resume(&mut self) {
        self.status = WorkflowStatus::Active;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_workflow_definition() -> WorkflowDefinition {
        WorkflowDefinition {
            version: "1.0.0".to_string(),
            name: "Test Workflow".to_string(),
            description: Some("A test workflow".to_string()),
            inputs: vec![],
            outputs: vec![],
            activities: vec![],
            flows: vec![],
            error_handlers: vec![],
            compensation_handlers: vec![],
        }
    }

    #[test]
    fn test_workflow_creation() {
        let tenant_id = Uuid::new_v4();
        let created_by = Uuid::new_v4();
        let definition = create_test_workflow_definition();
        let configuration = WorkflowConfiguration::default();

        let workflow = Workflow::new(
            tenant_id,
            "Test Workflow".to_string(),
            Some("Test description".to_string()),
            WorkflowCategory::UserManagement,
            definition,
            configuration,
            created_by,
        );

        assert_eq!(workflow.tenant_id, tenant_id);
        assert_eq!(workflow.name, "Test Workflow");
        assert_eq!(workflow.category, WorkflowCategory::UserManagement);
        assert_eq!(workflow.status, WorkflowStatus::Draft);
        assert_eq!(workflow.created_by, created_by);
        assert!(workflow.is_draft());
        assert!(!workflow.is_active());
    }

    #[test]
    fn test_workflow_state_transitions() {
        let mut workflow = Workflow::new(
            Uuid::new_v4(),
            "Test".to_string(),
            None,
            WorkflowCategory::Custom,
            create_test_workflow_definition(),
            WorkflowConfiguration::default(),
            Uuid::new_v4(),
        );

        // Test publish
        workflow.publish();
        assert!(workflow.is_active());
        assert!(workflow.published_at.is_some());

        // Test pause
        workflow.pause();
        assert_eq!(workflow.status, WorkflowStatus::Paused);

        // Test resume
        workflow.resume();
        assert!(workflow.is_active());

        // Test archive
        workflow.archive();
        assert!(workflow.is_archived());
        assert!(workflow.archived_at.is_some());
    }

    #[test]
    fn test_workflow_validation() {
        let workflow = Workflow::new(
            Uuid::new_v4(),
            "".to_string(), // Invalid: too short
            None,
            WorkflowCategory::Custom,
            create_test_workflow_definition(),
            WorkflowConfiguration::default(),
            Uuid::new_v4(),
        );

        assert!(workflow.validate().is_err());
    }

    #[test]
    fn test_execution_mode_serialization() {
        let mode = ExecutionMode::Parallel;
        let json = serde_json::to_string(&mode).unwrap();
        assert_eq!(json, "\"parallel\"");

        let deserialized: ExecutionMode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, ExecutionMode::Parallel);
    }

    #[test]
    fn test_priority_level_ordering() {
        assert!(PriorityLevel::Low < PriorityLevel::Normal);
        assert!(PriorityLevel::Normal < PriorityLevel::High);
        assert!(PriorityLevel::High < PriorityLevel::Critical);
    }

    #[test]
    fn test_resource_allocation_validation() {
        let mut allocation = ResourceAllocation::default();
        allocation.cpu_cores = 0.05; // Invalid: too low

        let config = ExecutionConfiguration {
            resource_allocation: allocation,
            ..ExecutionConfiguration::default()
        };

        assert!(config.validate().is_err());
    }
}
