//! ADX CORE - Temporal Utilities Library
//!
//! This library provides shared utilities for Temporal workflow orchestration,
//! including client setup, common workflow patterns, activity traits, and
//! serialization helpers used across all backend services.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod activities;
pub mod client;
pub mod serialization;
pub mod workflows;

// Re-export commonly used types
pub use activities::*;
pub use client::*;
pub use serialization::*;
pub use workflows::*;

// Re-export Temporal SDK types for convenience
pub use temporal_sdk::{
    Activity, ActivityError, ActivityOptions, WfContext, Worker, WorkerBuilder, Workflow,
    WorkflowError, WorkflowOptions,
};

// Re-export shared types
pub use adx_shared_types::{
    workflow::*, ActivityDefinition, ActivityExecution, RetryPolicy, WorkflowDefinition,
    WorkflowExecution, WorkflowExecutionStatus,
};

// Re-export commonly used external types
pub use async_trait::async_trait;
pub use chrono::{DateTime, Utc};
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;

/// Result type alias for Temporal operations
pub type TemporalResult<T> = Result<T, TemporalError>;

/// Common error types for Temporal operations
#[derive(Debug, thiserror::Error)]
pub enum TemporalError {
    /// Temporal client connection error
    #[error("Temporal client error: {0}")]
    ClientError(String),

    /// Workflow execution error
    #[error("Workflow execution error: {0}")]
    WorkflowError(String),

    /// Activity execution error
    #[error("Activity execution error: {0}")]
    ActivityError(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Timeout error
    #[error("Operation timed out: {0}")]
    TimeoutError(String),
}

impl From<temporal_sdk::WorkflowError> for TemporalError {
    fn from(err: temporal_sdk::WorkflowError) -> Self {
        Self::WorkflowError(err.to_string())
    }
}

impl From<temporal_sdk::ActivityError> for TemporalError {
    fn from(err: temporal_sdk::ActivityError) -> Self {
        Self::ActivityError(err.to_string())
    }
}

impl From<serde_json::Error> for TemporalError {
    fn from(err: serde_json::Error) -> Self {
        Self::SerializationError(err.to_string())
    }
}

/// Version information for the temporal utilities library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default task queue name for ADX workflows
pub const DEFAULT_TASK_QUEUE: &str = "adx-core-task-queue";

/// Default namespace for ADX workflows
pub const DEFAULT_NAMESPACE: &str = "adx-core";

/// Maximum workflow execution timeout (24 hours)
pub const MAX_WORKFLOW_TIMEOUT_SECONDS: u64 = 86400;

/// Maximum activity timeout (1 hour)
pub const MAX_ACTIVITY_TIMEOUT_SECONDS: u64 = 3600;

/// Default workflow execution timeout (1 hour)
pub const DEFAULT_WORKFLOW_TIMEOUT_SECONDS: u64 = 3600;

/// Default activity timeout (5 minutes)
pub const DEFAULT_ACTIVITY_TIMEOUT_SECONDS: u64 = 300;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_is_set() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_default_constants() {
        assert_eq!(DEFAULT_TASK_QUEUE, "adx-core-task-queue");
        assert_eq!(DEFAULT_NAMESPACE, "adx-core");
        assert_eq!(MAX_WORKFLOW_TIMEOUT_SECONDS, 86400);
        assert_eq!(MAX_ACTIVITY_TIMEOUT_SECONDS, 3600);
    }

    #[test]
    fn test_temporal_error_conversion() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json");
        assert!(json_err.is_err());

        let temporal_err: TemporalError = json_err.unwrap_err().into();
        match temporal_err {
            TemporalError::SerializationError(_) => {}
            _ => panic!("Expected SerializationError"),
        }
    }
}
