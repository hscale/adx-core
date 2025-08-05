//! Workflow execution model definitions for the ADX CORE Workflow Service
//!
//! This module contains data structures for tracking workflow executions,
//! including execution state, history, activity tracking, and related entities.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use super::{
    ActivityStatus, ExecutionStatus, Metadata, PriorityLevel, RetryPolicy, TimeoutConfig,
    Validatable, WorkflowStatus,
};

/// Main workflow execution structure
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Validate)]
pub struct WorkflowExecution {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub tenant_id: Uuid,
    pub execution_id: String, // Temporal execution ID
    pub run_id: String,       // Temporal run ID
    pub status: ExecutionStatus,
    pub priority: PriorityLevel,
    pub input_data: serde_json::Value,
    pub output_data: Option<serde_json::Value>,
    pub error_details: Option<ExecutionError>,
    pub execution_context: ExecutionContext,
    pub metrics: ExecutionMetrics,
    pub metadata: Metadata,
    pub started_by: Uuid,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub timeout_at: Option<DateTime<Utc>>,
}

/// Execution context information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub task_queue: String,
    pub worker_identity: Option<String>,
    pub namespace: String,
    pub workflow_type: String,
    pub workflow_version: String,
    pub attempt: u32,
    pub parent_execution_id: Option<String>,
    pub child_executions: Vec<String>,
    pub signals_received: Vec<ExecutionSignal>,
    pub queries_handled: Vec<ExecutionQuery>,
    pub environment_variables: HashMap<String, String>,
    pub execution_tags: Vec<String>,
}

/// Execution error details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionError {
    pub error_type: String,
    pub error_message: String,
    pub error_code: Option<String>,
    pub stack_trace: Option<String>,
    pub failure_source: FailureSource,
    pub retry_state: Option<RetryState>,
    pub activity_failure: Option<ActivityFailure>,
    pub timeout_type: Option<TimeoutType>,
    pub cause: Option<Box<ExecutionError>>,
}

/// Source of execution failure
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FailureSource {
    WorkflowTask,
    ActivityTask,
    ChildWorkflow,
    Signal,
    Query,
    Timer,
    Cancel,
    Terminate,
    System,
}

/// Retry state information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryState {
    pub attempt: u32,
    pub max_attempts: u32,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub backoff_coefficient: f64,
    pub retry_interval_seconds: u64,
    pub non_retryable_error_types: Vec<String>,
}

/// Activity failure details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityFailure {
    pub activity_id: String,
    pub activity_type: String,
    pub scheduled_event_id: i64,
    pub started_event_id: i64,
    pub identity: String,
    pub activity_error: ActivityError,
}

/// Activity error details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityError {
    pub message: String,
    pub source: String,
    pub stack_trace: Option<String>,
    pub cause: Option<String>,
}

/// Timeout type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TimeoutType {
    StartToClose,
    ScheduleToStart,
    ScheduleToClose,
    Heartbeat,
}

/// Execution signal received
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionSignal {
    pub signal_name: String,
    pub payload: serde_json::Value,
    pub received_at: DateTime<Utc>,
    pub sender: Option<String>,
    pub event_id: i64,
}

/// Execution query handled
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionQuery {
    pub query_name: String,
    pub args: serde_json::Value,
    pub result: serde_json::Value,
    pub handled_at: DateTime<Utc>,
    pub requester: Option<String>,
}

/// Execution metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionMetrics {
    pub total_activities: u32,
    pub completed_activities: u32,
    pub failed_activities: u32,
    pub pending_activities: u32,
    pub total_signals: u32,
    pub total_queries: u32,
    pub total_timers: u32,
    pub cpu_time_ms: u64,
    pub memory_usage_mb: u32,
    pub network_requests: u32,
    pub duration_ms: Option<u64>,
    pub queue_time_ms: Option<u64>,
}

/// Activity execution tracking
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ActivityExecution {
    pub id: Uuid,
    pub execution_id: Uuid,
    pub activity_id: String,
    pub activity_type: String,
    pub activity_name: String,
    pub status: ActivityStatus,
    pub input_data: serde_json::Value,
    pub output_data: Option<serde_json::Value>,
    pub error_details: Option<ActivityError>,
    pub attempt: u32,
    pub max_attempts: u32,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub timeout_at: Option<DateTime<Utc>>,
    pub worker_identity: Option<String>,
    pub task_token: Option<String>,
    pub retry_policy: Option<RetryPolicy>,
    pub timeout_config: Option<TimeoutConfig>,
}

/// Execution history event
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExecutionHistoryEvent {
    pub id: Uuid,
    pub execution_id: Uuid,
    pub event_id: i64,
    pub event_type: String,
    pub event_time: DateTime<Utc>,
    pub version: i64,
    pub task_id: Option<i64>,
    pub event_data: serde_json::Value,
    pub worker_identity: Option<String>,
}

/// Execution list filters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionFilters {
    pub tenant_id: Option<Uuid>,
    pub workflow_id: Option<Uuid>,
    pub status: Option<ExecutionStatus>,
    pub priority: Option<PriorityLevel>,
    pub started_by: Option<Uuid>,
    pub started_after: Option<DateTime<Utc>>,
    pub started_before: Option<DateTime<Utc>>,
    pub completed_after: Option<DateTime<Utc>>,
    pub completed_before: Option<DateTime<Utc>>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
}

/// Execution start request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct StartExecutionRequest {
    pub workflow_id: Uuid,
    pub input_data: HashMap<String, serde_json::Value>,
    pub priority: Option<PriorityLevel>,
    pub scheduled_time: Option<DateTime<Utc>>,
    pub idempotency_key: Option<String>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<Metadata>,
    pub timeout_seconds: Option<u64>,
    pub retry_policy: Option<RetryPolicy>,
}

/// Execution signal request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SignalExecutionRequest {
    #[validate(length(min = 1, max = 100))]
    pub signal_name: String,
    pub payload: serde_json::Value,
    pub execution_id: Option<String>,
    pub run_id: Option<String>,
}

/// Execution query request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct QueryExecutionRequest {
    #[validate(length(min = 1, max = 100))]
    pub query_name: String,
    pub args: serde_json::Value,
    pub execution_id: Option<String>,
    pub run_id: Option<String>,
}

/// Execution termination request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TerminateExecutionRequest {
    #[validate(length(max = 500))]
    pub reason: Option<String>,
    pub execution_id: Option<String>,
    pub run_id: Option<String>,
}

/// Execution summary for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionSummary {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub workflow_name: String,
    pub execution_id: String,
    pub status: ExecutionStatus,
    pub priority: PriorityLevel,
    pub started_by: Uuid,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub activity_count: u32,
    pub error_message: Option<String>,
    pub tags: Vec<String>,
}

/// Execution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStatistics {
    pub total_executions: u64,
    pub running_executions: u64,
    pub completed_executions: u64,
    pub failed_executions: u64,
    pub cancelled_executions: u64,
    pub timed_out_executions: u64,
    pub average_duration_ms: f64,
    pub median_duration_ms: f64,
    pub success_rate: f64,
    pub throughput_per_hour: f64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

impl Default for ExecutionContext {
    fn default() -> Self {
        Self {
            task_queue: "default".to_string(),
            worker_identity: None,
            namespace: "default".to_string(),
            workflow_type: "unknown".to_string(),
            workflow_version: "1.0.0".to_string(),
            attempt: 1,
            parent_execution_id: None,
            child_executions: vec![],
            signals_received: vec![],
            queries_handled: vec![],
            environment_variables: HashMap::new(),
            execution_tags: vec![],
        }
    }
}

impl Default for ExecutionMetrics {
    fn default() -> Self {
        Self {
            total_activities: 0,
            completed_activities: 0,
            failed_activities: 0,
            pending_activities: 0,
            total_signals: 0,
            total_queries: 0,
            total_timers: 0,
            cpu_time_ms: 0,
            memory_usage_mb: 0,
            network_requests: 0,
            duration_ms: None,
            queue_time_ms: None,
        }
    }
}

impl Validatable for WorkflowExecution {
    type Error = validator::ValidationErrors;

    fn validate(&self) -> Result<(), Self::Error> {
        use validator::Validate;
        self.validate()
    }
}

impl WorkflowExecution {
    /// Create a new workflow execution
    pub fn new(
        workflow_id: Uuid,
        tenant_id: Uuid,
        execution_id: String,
        run_id: String,
        input_data: serde_json::Value,
        started_by: Uuid,
        priority: PriorityLevel,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            workflow_id,
            tenant_id,
            execution_id,
            run_id,
            status: ExecutionStatus::Pending,
            priority,
            input_data,
            output_data: None,
            error_details: None,
            execution_context: ExecutionContext::default(),
            metrics: ExecutionMetrics::default(),
            metadata: Metadata::default(),
            started_by,
            started_at: now,
            completed_at: None,
            last_heartbeat_at: None,
            scheduled_at: None,
            timeout_at: None,
        }
    }

    /// Check if the execution is running
    pub fn is_running(&self) -> bool {
        self.status == ExecutionStatus::Running
    }

    /// Check if the execution is completed
    pub fn is_completed(&self) -> bool {
        matches!(
            self.status,
            ExecutionStatus::Completed | ExecutionStatus::Failed | ExecutionStatus::Cancelled
        )
    }

    /// Check if the execution failed
    pub fn is_failed(&self) -> bool {
        self.status == ExecutionStatus::Failed
    }

    /// Check if the execution was cancelled
    pub fn is_cancelled(&self) -> bool {
        self.status == ExecutionStatus::Cancelled
    }

    /// Get the execution duration in milliseconds
    pub fn duration_ms(&self) -> Option<u64> {
        self.completed_at.map(|completed| {
            (completed.timestamp_millis() - self.started_at.timestamp_millis()) as u64
        })
    }

    /// Mark the execution as started
    pub fn start(&mut self) {
        self.status = ExecutionStatus::Running;
        self.started_at = Utc::now();
    }

    /// Mark the execution as completed
    pub fn complete(&mut self, output_data: Option<serde_json::Value>) {
        self.status = ExecutionStatus::Completed;
        self.output_data = output_data;
        self.completed_at = Some(Utc::now());
        self.metrics.duration_ms = self.duration_ms();
    }

    /// Mark the execution as failed
    pub fn fail(&mut self, error: ExecutionError) {
        self.status = ExecutionStatus::Failed;
        self.error_details = Some(error);
        self.completed_at = Some(Utc::now());
        self.metrics.duration_ms = self.duration_ms();
    }

    /// Mark the execution as cancelled
    pub fn cancel(&mut self, reason: Option<String>) {
        self.status = ExecutionStatus::Cancelled;
        if let Some(reason) = reason {
            self.error_details = Some(ExecutionError {
                error_type: "Cancelled".to_string(),
                error_message: reason,
                error_code: Some("EXECUTION_CANCELLED".to_string()),
                stack_trace: None,
                failure_source: FailureSource::Cancel,
                retry_state: None,
                activity_failure: None,
                timeout_type: None,
                cause: None,
            });
        }
        self.completed_at = Some(Utc::now());
        self.metrics.duration_ms = self.duration_ms();
    }

    /// Update heartbeat
    pub fn heartbeat(&mut self) {
        self.last_heartbeat_at = Some(Utc::now());
    }

    /// Add a signal to the execution
    pub fn add_signal(&mut self, signal: ExecutionSignal) {
        self.execution_context.signals_received.push(signal);
        self.metrics.total_signals += 1;
    }

    /// Add a query to the execution
    pub fn add_query(&mut self, query: ExecutionQuery) {
        self.execution_context.queries_handled.push(query);
        self.metrics.total_queries += 1;
    }

    /// Check if execution has timed out
    pub fn has_timed_out(&self) -> bool {
        if let Some(timeout_at) = self.timeout_at {
            Utc::now() > timeout_at
        } else {
            false
        }
    }
}

impl ActivityExecution {
    /// Create a new activity execution
    pub fn new(
        execution_id: Uuid,
        activity_id: String,
        activity_type: String,
        activity_name: String,
        input_data: serde_json::Value,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            execution_id,
            activity_id,
            activity_type,
            activity_name,
            status: ActivityStatus::Scheduled,
            input_data,
            output_data: None,
            error_details: None,
            attempt: 1,
            max_attempts: 3,
            scheduled_at: now,
            started_at: None,
            completed_at: None,
            last_heartbeat_at: None,
            timeout_at: None,
            worker_identity: None,
            task_token: None,
            retry_policy: None,
            timeout_config: None,
        }
    }

    /// Mark the activity as started
    pub fn start(&mut self, worker_identity: Option<String>, task_token: Option<String>) {
        self.status = ActivityStatus::Started;
        self.started_at = Some(Utc::now());
        self.worker_identity = worker_identity;
        self.task_token = task_token;
    }

    /// Mark the activity as completed
    pub fn complete(&mut self, output_data: serde_json::Value) {
        self.status = ActivityStatus::Completed;
        self.output_data = Some(output_data);
        self.completed_at = Some(Utc::now());
    }

    /// Mark the activity as failed
    pub fn fail(&mut self, error: ActivityError) {
        self.status = ActivityStatus::Failed;
        self.error_details = Some(error);
        self.completed_at = Some(Utc::now());
    }

    /// Mark the activity for retry
    pub fn retry(&mut self) {
        self.status = ActivityStatus::Retrying;
        self.attempt += 1;
        self.started_at = None;
        self.worker_identity = None;
        self.task_token = None;
    }

    /// Check if the activity can be retried
    pub fn can_retry(&self) -> bool {
        self.attempt < self.max_attempts && self.status == ActivityStatus::Failed
    }

    /// Get the activity duration in milliseconds
    pub fn duration_ms(&self) -> Option<u64> {
        if let (Some(started), Some(completed)) = (self.started_at, self.completed_at) {
            Some((completed.timestamp_millis() - started.timestamp_millis()) as u64)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execution_creation() {
        let workflow_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let started_by = Uuid::new_v4();
        let execution_id = "test-execution-id".to_string();
        let run_id = "test-run-id".to_string();
        let input_data = serde_json::json!({"key": "value"});

        let execution = WorkflowExecution::new(
            workflow_id,
            tenant_id,
            execution_id.clone(),
            run_id.clone(),
            input_data.clone(),
            started_by,
            PriorityLevel::Normal,
        );

        assert_eq!(execution.workflow_id, workflow_id);
        assert_eq!(execution.tenant_id, tenant_id);
        assert_eq!(execution.execution_id, execution_id);
        assert_eq!(execution.run_id, run_id);
        assert_eq!(execution.input_data, input_data);
        assert_eq!(execution.started_by, started_by);
        assert_eq!(execution.status, ExecutionStatus::Pending);
        assert!(!execution.is_running());
        assert!(!execution.is_completed());
    }

    #[test]
    fn test_execution_state_transitions() {
        let mut execution = WorkflowExecution::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "test".to_string(),
            "test".to_string(),
            serde_json::json!({}),
            Uuid::new_v4(),
            PriorityLevel::Normal,
        );

        // Test start
        execution.start();
        assert!(execution.is_running());
        assert_eq!(execution.status, ExecutionStatus::Running);

        // Test completion
        execution.complete(Some(serde_json::json!({"result": "success"})));
        assert!(execution.is_completed());
        assert_eq!(execution.status, ExecutionStatus::Completed);
        assert!(execution.output_data.is_some());
        assert!(execution.completed_at.is_some());
    }

    #[test]
    fn test_execution_failure() {
        let mut execution = WorkflowExecution::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "test".to_string(),
            "test".to_string(),
            serde_json::json!({}),
            Uuid::new_v4(),
            PriorityLevel::Normal,
        );

        let error = ExecutionError {
            error_type: "TestError".to_string(),
            error_message: "Test error message".to_string(),
            error_code: Some("TEST001".to_string()),
            stack_trace: None,
            failure_source: FailureSource::ActivityTask,
            retry_state: None,
            activity_failure: None,
            timeout_type: None,
            cause: None,
        };

        execution.fail(error);
        assert!(execution.is_failed());
        assert!(execution.error_details.is_some());
        assert!(execution.completed_at.is_some());
    }

    #[test]
    fn test_activity_execution() {
        let execution_id = Uuid::new_v4();
        let activity_id = "test-activity".to_string();
        let activity_type = "email".to_string();
        let activity_name = "Send Email".to_string();
        let input_data = serde_json::json!({"to": "test@example.com"});

        let mut activity = ActivityExecution::new(
            execution_id,
            activity_id.clone(),
            activity_type.clone(),
            activity_name.clone(),
            input_data.clone(),
        );

        assert_eq!(activity.execution_id, execution_id);
        assert_eq!(activity.activity_id, activity_id);
        assert_eq!(activity.status, ActivityStatus::Scheduled);

        // Test start
        activity.start(Some("worker-1".to_string()), Some("task-token".to_string()));
        assert_eq!(activity.status, ActivityStatus::Started);
        assert!(activity.started_at.is_some());

        // Test completion
        activity.complete(serde_json::json!({"message_id": "123"}));
        assert_eq!(activity.status, ActivityStatus::Completed);
        assert!(activity.output_data.is_some());
        assert!(activity.completed_at.is_some());
    }

    #[test]
    fn test_activity_retry_logic() {
        let mut activity = ActivityExecution::new(
            Uuid::new_v4(),
            "test".to_string(),
            "test".to_string(),
            "test".to_string(),
            serde_json::json!({}),
        );

        activity.max_attempts = 3;

        // Fail the activity
        let error = ActivityError {
            message: "Test error".to_string(),
            source: "test".to_string(),
            stack_trace: None,
            cause: None,
        };
        activity.fail(error);

        // Should be able to retry
        assert!(activity.can_retry());

        // Retry the activity
        activity.retry();
        assert_eq!(activity.status, ActivityStatus::Retrying);
        assert_eq!(activity.attempt, 2);

        // Fail again
        let error = ActivityError {
            message: "Test error 2".to_string(),
            source: "test".to_string(),
            stack_trace: None,
            cause: None,
        };
        activity.fail(error);

        // Should still be able to retry
        assert!(activity.can_retry());

        // Retry again
        activity.retry();
        assert_eq!(activity.attempt, 3);

        // Fail one more time
        let error = ActivityError {
            message: "Test error 3".to_string(),
            source: "test".to_string(),
            stack_trace: None,
            cause: None,
        };
        activity.fail(error);

        // Should not be able to retry anymore
        assert!(!activity.can_retry());
    }

    #[test]
    fn test_execution_duration() {
        let mut execution = WorkflowExecution::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            "test".to_string(),
            "test".to_string(),
            serde_json::json!({}),
            Uuid::new_v4(),
            PriorityLevel::Normal,
        );

        // Duration should be None when not completed
        assert!(execution.duration_ms().is_none());

        // Complete the execution
        execution.complete(None);

        // Duration should be available
        assert!(execution.duration_ms().is_some());
        assert!(execution.duration_ms().unwrap() >= 0);
    }
}
