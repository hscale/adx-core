//! ADX CORE Workflow Service - Error Handling Module
//!
//! This module defines comprehensive error types and handling for the workflow service.
//! It provides structured error types that can be serialized for API responses and
//! logged for debugging purposes.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use tracing::error;

/// Error codes for different types of errors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // Workflow errors (1000-1999)
    WorkflowNotFound = 1001,
    WorkflowAlreadyExists = 1002,
    WorkflowInvalidDefinition = 1003,
    WorkflowExecutionFailed = 1004,
    WorkflowAlreadyRunning = 1005,
    WorkflowNotRunning = 1006,
    WorkflowTimeout = 1007,
    WorkflowCancelled = 1008,
    WorkflowVersionMismatch = 1009,

    // Execution errors (2000-2999)
    ExecutionNotFound = 2001,
    ExecutionAlreadyCompleted = 2002,
    ExecutionTimeout = 2003,
    ExecutionCancelled = 2004,
    ExecutionFailed = 2005,
    ExecutionRetryExhausted = 2006,
    ExecutionInvalidInput = 2007,
    ExecutionInvalidState = 2008,

    // Template errors (3000-3999)
    TemplateNotFound = 3001,
    TemplateAlreadyExists = 3002,
    TemplateInvalidSchema = 3003,
    TemplateInstantiationFailed = 3004,
    TemplateVersionMismatch = 3005,
    TemplateParameterMissing = 3006,
    TemplateValidationFailed = 3007,

    // Scheduler errors (4000-4999)
    ScheduleNotFound = 4001,
    ScheduleAlreadyExists = 4002,
    ScheduleInvalidCron = 4003,
    ScheduleExecutionFailed = 4004,
    ScheduleAlreadyActive = 4005,
    ScheduleNotActive = 4006,
    ScheduleTimezoneMismatch = 4007,

    // Monitoring errors (5000-5999)
    MonitoringMetricsUnavailable = 5001,
    MonitoringAlertConfigInvalid = 5002,
    MonitoringDataCorrupted = 5003,
    MonitoringServiceUnavailable = 5004,

    // Authentication/Authorization errors (6000-6999)
    Unauthorized = 6001,
    Forbidden = 6002,
    TenantNotFound = 6003,
    TenantAccessDenied = 6004,
    InvalidToken = 6005,
    TokenExpired = 6006,
    PermissionDenied = 6007,

    // Validation errors (7000-7999)
    ValidationFailed = 7001,
    InvalidInput = 7002,
    MissingRequiredField = 7003,
    InvalidFormat = 7004,
    ValueOutOfRange = 7005,
    InvalidConfiguration = 7006,

    // Database errors (8000-8999)
    DatabaseConnectionFailed = 8001,
    DatabaseQueryFailed = 8002,
    DatabaseConstraintViolation = 8003,
    DatabaseTransactionFailed = 8004,
    DatabaseMigrationFailed = 8005,
    DatabaseTimeout = 8006,

    // External service errors (9000-9999)
    TemporalServiceUnavailable = 9001,
    TemporalConnectionFailed = 9002,
    TemporalOperationFailed = 9003,
    RedisConnectionFailed = 9004,
    RedisOperationFailed = 9005,
    ExternalApiError = 9006,
    NetworkTimeout = 9007,

    // Internal/System errors (10000+)
    InternalServerError = 10001,
    ConfigurationError = 10002,
    SerializationError = 10003,
    DeserializationError = 10004,
    FileSystemError = 10005,
    ResourceExhausted = 10006,
    ServiceUnavailable = 10007,
}

impl ErrorCode {
    /// Get the HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            // Client errors (4xx)
            ErrorCode::WorkflowNotFound
            | ErrorCode::ExecutionNotFound
            | ErrorCode::TemplateNotFound
            | ErrorCode::ScheduleNotFound
            | ErrorCode::TenantNotFound => StatusCode::NOT_FOUND,

            ErrorCode::Unauthorized | ErrorCode::InvalidToken | ErrorCode::TokenExpired => {
                StatusCode::UNAUTHORIZED
            }

            ErrorCode::Forbidden | ErrorCode::TenantAccessDenied | ErrorCode::PermissionDenied => {
                StatusCode::FORBIDDEN
            }

            ErrorCode::WorkflowAlreadyExists
            | ErrorCode::TemplateAlreadyExists
            | ErrorCode::ScheduleAlreadyExists
            | ErrorCode::ExecutionAlreadyCompleted => StatusCode::CONFLICT,

            ErrorCode::ValidationFailed
            | ErrorCode::InvalidInput
            | ErrorCode::MissingRequiredField
            | ErrorCode::InvalidFormat
            | ErrorCode::ValueOutOfRange
            | ErrorCode::WorkflowInvalidDefinition
            | ErrorCode::TemplateInvalidSchema
            | ErrorCode::ScheduleInvalidCron
            | ErrorCode::ExecutionInvalidInput
            | ErrorCode::ExecutionInvalidState
            | ErrorCode::TemplateParameterMissing => StatusCode::BAD_REQUEST,

            ErrorCode::WorkflowTimeout
            | ErrorCode::ExecutionTimeout
            | ErrorCode::DatabaseTimeout
            | ErrorCode::NetworkTimeout => StatusCode::REQUEST_TIMEOUT,

            // Server errors (5xx)
            ErrorCode::WorkflowExecutionFailed
            | ErrorCode::ExecutionFailed
            | ErrorCode::TemplateInstantiationFailed
            | ErrorCode::ScheduleExecutionFailed
            | ErrorCode::MonitoringServiceUnavailable
            | ErrorCode::DatabaseConnectionFailed
            | ErrorCode::DatabaseQueryFailed
            | ErrorCode::DatabaseTransactionFailed
            | ErrorCode::TemporalServiceUnavailable
            | ErrorCode::TemporalConnectionFailed
            | ErrorCode::TemporalOperationFailed
            | ErrorCode::RedisConnectionFailed
            | ErrorCode::RedisOperationFailed
            | ErrorCode::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,

            ErrorCode::InternalServerError
            | ErrorCode::ConfigurationError
            | ErrorCode::SerializationError
            | ErrorCode::DeserializationError
            | ErrorCode::FileSystemError
            | ErrorCode::DatabaseMigrationFailed
            | ErrorCode::MonitoringDataCorrupted => StatusCode::INTERNAL_SERVER_ERROR,

            ErrorCode::ResourceExhausted => StatusCode::TOO_MANY_REQUESTS,

            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Get a human-readable description of the error
    pub fn description(&self) -> &'static str {
        match self {
            ErrorCode::WorkflowNotFound => "Workflow not found",
            ErrorCode::WorkflowAlreadyExists => "Workflow already exists",
            ErrorCode::WorkflowInvalidDefinition => "Invalid workflow definition",
            ErrorCode::WorkflowExecutionFailed => "Workflow execution failed",
            ErrorCode::WorkflowAlreadyRunning => "Workflow is already running",
            ErrorCode::WorkflowNotRunning => "Workflow is not running",
            ErrorCode::WorkflowTimeout => "Workflow execution timed out",
            ErrorCode::WorkflowCancelled => "Workflow was cancelled",
            ErrorCode::WorkflowVersionMismatch => "Workflow version mismatch",

            ErrorCode::ExecutionNotFound => "Execution not found",
            ErrorCode::ExecutionAlreadyCompleted => "Execution already completed",
            ErrorCode::ExecutionTimeout => "Execution timed out",
            ErrorCode::ExecutionCancelled => "Execution was cancelled",
            ErrorCode::ExecutionFailed => "Execution failed",
            ErrorCode::ExecutionRetryExhausted => "Execution retry attempts exhausted",
            ErrorCode::ExecutionInvalidInput => "Invalid execution input",
            ErrorCode::ExecutionInvalidState => "Invalid execution state",

            ErrorCode::TemplateNotFound => "Template not found",
            ErrorCode::TemplateAlreadyExists => "Template already exists",
            ErrorCode::TemplateInvalidSchema => "Invalid template schema",
            ErrorCode::TemplateInstantiationFailed => "Template instantiation failed",
            ErrorCode::TemplateVersionMismatch => "Template version mismatch",
            ErrorCode::TemplateParameterMissing => "Required template parameter missing",
            ErrorCode::TemplateValidationFailed => "Template validation failed",

            ErrorCode::ScheduleNotFound => "Schedule not found",
            ErrorCode::ScheduleAlreadyExists => "Schedule already exists",
            ErrorCode::ScheduleInvalidCron => "Invalid cron expression",
            ErrorCode::ScheduleExecutionFailed => "Schedule execution failed",
            ErrorCode::ScheduleAlreadyActive => "Schedule is already active",
            ErrorCode::ScheduleNotActive => "Schedule is not active",
            ErrorCode::ScheduleTimezoneMismatch => "Schedule timezone mismatch",

            ErrorCode::MonitoringMetricsUnavailable => "Monitoring metrics unavailable",
            ErrorCode::MonitoringAlertConfigInvalid => "Invalid monitoring alert configuration",
            ErrorCode::MonitoringDataCorrupted => "Monitoring data corrupted",
            ErrorCode::MonitoringServiceUnavailable => "Monitoring service unavailable",

            ErrorCode::Unauthorized => "Authentication required",
            ErrorCode::Forbidden => "Access forbidden",
            ErrorCode::TenantNotFound => "Tenant not found",
            ErrorCode::TenantAccessDenied => "Tenant access denied",
            ErrorCode::InvalidToken => "Invalid authentication token",
            ErrorCode::TokenExpired => "Authentication token expired",
            ErrorCode::PermissionDenied => "Permission denied",

            ErrorCode::ValidationFailed => "Validation failed",
            ErrorCode::InvalidInput => "Invalid input provided",
            ErrorCode::MissingRequiredField => "Required field missing",
            ErrorCode::InvalidFormat => "Invalid format",
            ErrorCode::ValueOutOfRange => "Value out of allowed range",
            ErrorCode::InvalidConfiguration => "Invalid configuration",

            ErrorCode::DatabaseConnectionFailed => "Database connection failed",
            ErrorCode::DatabaseQueryFailed => "Database query failed",
            ErrorCode::DatabaseConstraintViolation => "Database constraint violation",
            ErrorCode::DatabaseTransactionFailed => "Database transaction failed",
            ErrorCode::DatabaseMigrationFailed => "Database migration failed",
            ErrorCode::DatabaseTimeout => "Database operation timed out",

            ErrorCode::TemporalServiceUnavailable => "Temporal service unavailable",
            ErrorCode::TemporalConnectionFailed => "Failed to connect to Temporal",
            ErrorCode::TemporalOperationFailed => "Temporal operation failed",
            ErrorCode::RedisConnectionFailed => "Redis connection failed",
            ErrorCode::RedisOperationFailed => "Redis operation failed",
            ErrorCode::ExternalApiError => "External API error",
            ErrorCode::NetworkTimeout => "Network operation timed out",

            ErrorCode::InternalServerError => "Internal server error",
            ErrorCode::ConfigurationError => "Configuration error",
            ErrorCode::SerializationError => "Serialization error",
            ErrorCode::DeserializationError => "Deserialization error",
            ErrorCode::FileSystemError => "File system error",
            ErrorCode::ResourceExhausted => "Resource exhausted",
            ErrorCode::ServiceUnavailable => "Service unavailable",
        }
    }
}

/// Context information for errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub tenant_id: Option<uuid::Uuid>,
    pub user_id: Option<uuid::Uuid>,
    pub workflow_id: Option<uuid::Uuid>,
    pub execution_id: Option<String>,
    pub template_id: Option<uuid::Uuid>,
    pub schedule_id: Option<uuid::Uuid>,
    pub request_id: Option<String>,
    pub correlation_id: Option<String>,
    pub additional_info: std::collections::HashMap<String, String>,
}

impl Default for ErrorContext {
    fn default() -> Self {
        Self {
            tenant_id: None,
            user_id: None,
            workflow_id: None,
            execution_id: None,
            template_id: None,
            schedule_id: None,
            request_id: None,
            correlation_id: None,
            additional_info: std::collections::HashMap::new(),
        }
    }
}

/// Base error structure for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    pub details: Option<String>,
    pub context: Option<ErrorContext>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
            context: None,
            timestamp: chrono::Utc::now(),
        }
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    pub fn with_context(mut self, context: ErrorContext) -> Self {
        self.context = Some(context);
        self
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code as u32, self.message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.code.status_code();
        error!("API Error: {:?}", self);
        (status, Json(self)).into_response()
    }
}

/// Workflow-specific errors
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Workflow not found: {id}")]
    NotFound { id: uuid::Uuid },

    #[error("Workflow already exists: {name}")]
    AlreadyExists { name: String },

    #[error("Invalid workflow definition: {reason}")]
    InvalidDefinition { reason: String },

    #[error("Workflow execution failed: {reason}")]
    ExecutionFailed { reason: String },

    #[error("Workflow is already running: {id}")]
    AlreadyRunning { id: uuid::Uuid },

    #[error("Workflow is not running: {id}")]
    NotRunning { id: uuid::Uuid },

    #[error("Workflow timeout: {id}")]
    Timeout { id: uuid::Uuid },

    #[error("Workflow cancelled: {id}")]
    Cancelled { id: uuid::Uuid },

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Temporal error: {0}")]
    Temporal(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Permission denied: {reason}")]
    PermissionDenied { reason: String },

    #[error("Internal error: {0}")]
    Internal(String),
}

impl WorkflowError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            WorkflowError::NotFound { id } => ApiError::new(
                ErrorCode::WorkflowNotFound,
                format!("Workflow {} not found", id),
            ),
            WorkflowError::AlreadyExists { name } => ApiError::new(
                ErrorCode::WorkflowAlreadyExists,
                format!("Workflow '{}' already exists", name),
            ),
            WorkflowError::InvalidDefinition { reason } => ApiError::new(
                ErrorCode::WorkflowInvalidDefinition,
                "Invalid workflow definition",
            )
            .with_details(reason),
            WorkflowError::ExecutionFailed { reason } => ApiError::new(
                ErrorCode::WorkflowExecutionFailed,
                "Workflow execution failed",
            )
            .with_details(reason),
            WorkflowError::AlreadyRunning { id } => ApiError::new(
                ErrorCode::WorkflowAlreadyRunning,
                format!("Workflow {} is already running", id),
            ),
            WorkflowError::NotRunning { id } => ApiError::new(
                ErrorCode::WorkflowNotRunning,
                format!("Workflow {} is not running", id),
            ),
            WorkflowError::Timeout { id } => ApiError::new(
                ErrorCode::WorkflowTimeout,
                format!("Workflow {} timed out", id),
            ),
            WorkflowError::Cancelled { id } => ApiError::new(
                ErrorCode::WorkflowCancelled,
                format!("Workflow {} was cancelled", id),
            ),
            WorkflowError::Database(e) => {
                ApiError::new(ErrorCode::DatabaseQueryFailed, "Database operation failed")
                    .with_details(e.to_string())
            }
            WorkflowError::Temporal(e) => ApiError::new(
                ErrorCode::TemporalOperationFailed,
                "Temporal operation failed",
            )
            .with_details(e),
            WorkflowError::Validation(e) => {
                ApiError::new(ErrorCode::ValidationFailed, "Validation failed").with_details(e)
            }
            WorkflowError::PermissionDenied { reason } => {
                ApiError::new(ErrorCode::PermissionDenied, "Permission denied").with_details(reason)
            }
            WorkflowError::Internal(e) => {
                ApiError::new(ErrorCode::InternalServerError, "Internal server error")
                    .with_details(e)
            }
        }
    }
}

impl IntoResponse for WorkflowError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}

/// Execution-specific errors
#[derive(Debug, thiserror::Error)]
pub enum ExecutionError {
    #[error("Execution not found: {id}")]
    NotFound { id: String },

    #[error("Execution already completed: {id}")]
    AlreadyCompleted { id: String },

    #[error("Execution timeout: {id}")]
    Timeout { id: String },

    #[error("Execution failed: {reason}")]
    Failed { reason: String },

    #[error("Invalid execution input: {reason}")]
    InvalidInput { reason: String },

    #[error("Invalid execution state: {current}, expected: {expected}")]
    InvalidState { current: String, expected: String },

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Temporal error: {0}")]
    Temporal(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl ExecutionError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            ExecutionError::NotFound { id } => ApiError::new(
                ErrorCode::ExecutionNotFound,
                format!("Execution {} not found", id),
            ),
            ExecutionError::AlreadyCompleted { id } => ApiError::new(
                ErrorCode::ExecutionAlreadyCompleted,
                format!("Execution {} already completed", id),
            ),
            ExecutionError::Timeout { id } => ApiError::new(
                ErrorCode::ExecutionTimeout,
                format!("Execution {} timed out", id),
            ),
            ExecutionError::Failed { reason } => {
                ApiError::new(ErrorCode::ExecutionFailed, "Execution failed").with_details(reason)
            }
            ExecutionError::InvalidInput { reason } => {
                ApiError::new(ErrorCode::ExecutionInvalidInput, "Invalid execution input")
                    .with_details(reason)
            }
            ExecutionError::InvalidState { current, expected } => ApiError::new(
                ErrorCode::ExecutionInvalidState,
                format!(
                    "Invalid execution state: {}, expected: {}",
                    current, expected
                ),
            ),
            ExecutionError::Database(e) => {
                ApiError::new(ErrorCode::DatabaseQueryFailed, "Database operation failed")
                    .with_details(e.to_string())
            }
            ExecutionError::Temporal(e) => ApiError::new(
                ErrorCode::TemporalOperationFailed,
                "Temporal operation failed",
            )
            .with_details(e),
            ExecutionError::Internal(e) => {
                ApiError::new(ErrorCode::InternalServerError, "Internal server error")
                    .with_details(e)
            }
        }
    }
}

impl IntoResponse for ExecutionError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}

/// Template-specific errors
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("Template not found: {id}")]
    NotFound { id: uuid::Uuid },

    #[error("Template already exists: {name}")]
    AlreadyExists { name: String },

    #[error("Invalid template schema: {reason}")]
    InvalidSchema { reason: String },

    #[error("Template instantiation failed: {reason}")]
    InstantiationFailed { reason: String },

    #[error("Required parameter missing: {parameter}")]
    ParameterMissing { parameter: String },

    #[error("Template validation failed: {reason}")]
    ValidationFailed { reason: String },

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl TemplateError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            TemplateError::NotFound { id } => ApiError::new(
                ErrorCode::TemplateNotFound,
                format!("Template {} not found", id),
            ),
            TemplateError::AlreadyExists { name } => ApiError::new(
                ErrorCode::TemplateAlreadyExists,
                format!("Template '{}' already exists", name),
            ),
            TemplateError::InvalidSchema { reason } => {
                ApiError::new(ErrorCode::TemplateInvalidSchema, "Invalid template schema")
                    .with_details(reason)
            }
            TemplateError::InstantiationFailed { reason } => ApiError::new(
                ErrorCode::TemplateInstantiationFailed,
                "Template instantiation failed",
            )
            .with_details(reason),
            TemplateError::ParameterMissing { parameter } => ApiError::new(
                ErrorCode::TemplateParameterMissing,
                format!("Required parameter '{}' missing", parameter),
            ),
            TemplateError::ValidationFailed { reason } => ApiError::new(
                ErrorCode::TemplateValidationFailed,
                "Template validation failed",
            )
            .with_details(reason),
            TemplateError::Database(e) => {
                ApiError::new(ErrorCode::DatabaseQueryFailed, "Database operation failed")
                    .with_details(e.to_string())
            }
            TemplateError::Serialization(e) => {
                ApiError::new(ErrorCode::SerializationError, "Serialization error")
                    .with_details(e.to_string())
            }
            TemplateError::Internal(e) => {
                ApiError::new(ErrorCode::InternalServerError, "Internal server error")
                    .with_details(e)
            }
        }
    }
}

impl IntoResponse for TemplateError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}

/// Scheduler-specific errors
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    #[error("Schedule not found: {id}")]
    NotFound { id: uuid::Uuid },

    #[error("Schedule already exists: {name}")]
    AlreadyExists { name: String },

    #[error("Invalid cron expression: {expression}")]
    InvalidCron { expression: String },

    #[error("Schedule execution failed: {reason}")]
    ExecutionFailed { reason: String },

    #[error("Schedule is already active: {id}")]
    AlreadyActive { id: uuid::Uuid },

    #[error("Schedule is not active: {id}")]
    NotActive { id: uuid::Uuid },

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Temporal error: {0}")]
    Temporal(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl SchedulerError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            SchedulerError::NotFound { id } => ApiError::new(
                ErrorCode::ScheduleNotFound,
                format!("Schedule {} not found", id),
            ),
            SchedulerError::AlreadyExists { name } => ApiError::new(
                ErrorCode::ScheduleAlreadyExists,
                format!("Schedule '{}' already exists", name),
            ),
            SchedulerError::InvalidCron { expression } => ApiError::new(
                ErrorCode::ScheduleInvalidCron,
                format!("Invalid cron expression: {}", expression),
            ),
            SchedulerError::ExecutionFailed { reason } => ApiError::new(
                ErrorCode::ScheduleExecutionFailed,
                "Schedule execution failed",
            )
            .with_details(reason),
            SchedulerError::AlreadyActive { id } => ApiError::new(
                ErrorCode::ScheduleAlreadyActive,
                format!("Schedule {} is already active", id),
            ),
            SchedulerError::NotActive { id } => ApiError::new(
                ErrorCode::ScheduleNotActive,
                format!("Schedule {} is not active", id),
            ),
            SchedulerError::Database(e) => {
                ApiError::new(ErrorCode::DatabaseQueryFailed, "Database operation failed")
                    .with_details(e.to_string())
            }
            SchedulerError::Temporal(e) => ApiError::new(
                ErrorCode::TemporalOperationFailed,
                "Temporal operation failed",
            )
            .with_details(e),
            SchedulerError::Internal(e) => {
                ApiError::new(ErrorCode::InternalServerError, "Internal server error")
                    .with_details(e)
            }
        }
    }
}

impl IntoResponse for SchedulerError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}

/// Monitoring-specific errors
#[derive(Debug, thiserror::Error)]
pub enum MonitoringError {
    #[error("Metrics unavailable: {reason}")]
    MetricsUnavailable { reason: String },

    #[error("Invalid alert configuration: {reason}")]
    InvalidAlertConfig { reason: String },

    #[error("Monitoring data corrupted: {reason}")]
    DataCorrupted { reason: String },

    #[error("Monitoring service unavailable")]
    ServiceUnavailable,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Redis error: {0}")]
    Redis(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl MonitoringError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            MonitoringError::MetricsUnavailable { reason } => ApiError::new(
                ErrorCode::MonitoringMetricsUnavailable,
                "Monitoring metrics unavailable",
            )
            .with_details(reason),
            MonitoringError::InvalidAlertConfig { reason } => ApiError::new(
                ErrorCode::MonitoringAlertConfigInvalid,
                "Invalid alert configuration",
            )
            .with_details(reason),
            MonitoringError::DataCorrupted { reason } => ApiError::new(
                ErrorCode::MonitoringDataCorrupted,
                "Monitoring data corrupted",
            )
            .with_details(reason),
            MonitoringError::ServiceUnavailable => ApiError::new(
                ErrorCode::MonitoringServiceUnavailable,
                "Monitoring service unavailable",
            ),
            MonitoringError::Database(e) => {
                ApiError::new(ErrorCode::DatabaseQueryFailed, "Database operation failed")
                    .with_details(e.to_string())
            }
            MonitoringError::Redis(e) => {
                ApiError::new(ErrorCode::RedisOperationFailed, "Redis operation failed")
                    .with_details(e)
            }
            MonitoringError::Internal(e) => {
                ApiError::new(ErrorCode::InternalServerError, "Internal server error")
                    .with_details(e)
            }
        }
    }
}

impl IntoResponse for MonitoringError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}

/// Validation-specific errors
#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Validation failed: {field} - {reason}")]
    FieldValidation { field: String, reason: String },

    #[error("Missing required field: {field}")]
    MissingField { field: String },

    #[error("Invalid format: {field} - {reason}")]
    InvalidFormat { field: String, reason: String },

    #[error("Value out of range: {field} - {reason}")]
    OutOfRange { field: String, reason: String },

    #[error("Invalid configuration: {reason}")]
    InvalidConfiguration { reason: String },
}

impl ValidationError {
    pub fn to_api_error(&self) -> ApiError {
        match self {
            ValidationError::FieldValidation { field, reason } => ApiError::new(
                ErrorCode::ValidationFailed,
                format!("Validation failed for field '{}'", field),
            )
            .with_details(reason),
            ValidationError::MissingField { field } => ApiError::new(
                ErrorCode::MissingRequiredField,
                format!("Required field '{}' is missing", field),
            ),
            ValidationError::InvalidFormat { field, reason } => ApiError::new(
                ErrorCode::InvalidFormat,
                format!("Invalid format for field '{}'", field),
            )
            .with_details(reason),
            ValidationError::OutOfRange { field, reason } => ApiError::new(
                ErrorCode::ValueOutOfRange,
                format!("Value out of range for field '{}'", field),
            )
            .with_details(reason),
            ValidationError::InvalidConfiguration { reason } => {
                ApiError::new(ErrorCode::InvalidConfiguration, "Invalid configuration")
                    .with_details(reason)
            }
        }
    }
}

impl IntoResponse for ValidationError {
    fn into_response(self) -> Response {
        self.to_api_error().into_response()
    }
}
