//! Common types and utilities used across all services

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use uuid::Uuid;
use validator::Validate;

/// Standard error types for ADX CORE platform
#[derive(Error, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AdxError {
    /// Validation error with field-specific messages
    #[error("Validation error: {message}")]
    Validation {
        /// Human-readable error message
        message: String,
        /// Field-specific validation errors
        field_errors: HashMap<String, Vec<String>>,
    },

    /// Authentication error
    #[error("Authentication failed: {message}")]
    Authentication {
        /// Error message
        message: String,
    },

    /// Authorization error
    #[error("Authorization failed: {message}")]
    Authorization {
        /// Error message
        message: String,
    },

    /// Resource not found error
    #[error("Resource not found: {resource_type} with id {resource_id}")]
    NotFound {
        /// Type of resource
        resource_type: String,
        /// ID of the resource
        resource_id: String,
    },

    /// Conflict error (e.g., duplicate resources)
    #[error("Conflict: {message}")]
    Conflict {
        /// Error message
        message: String,
    },

    /// Database operation error
    #[error("Database error: {message}")]
    Database {
        /// Error message
        message: String,
    },

    /// External service error
    #[error("External service error: {service} - {message}")]
    ExternalService {
        /// Service name
        service: String,
        /// Error message
        message: String,
    },

    /// Temporal workflow error
    #[error("Workflow error: {workflow_id} - {message}")]
    Workflow {
        /// Workflow ID
        workflow_id: String,
        /// Error message
        message: String,
    },

    /// Rate limiting error
    #[error("Rate limit exceeded: {message}")]
    RateLimit {
        /// Error message
        message: String,
    },

    /// Internal server error
    #[error("Internal server error: {message}")]
    Internal {
        /// Error message
        message: String,
    },

    /// Tenant-specific error
    #[error("Tenant error: {tenant_id} - {message}")]
    Tenant {
        /// Tenant ID
        tenant_id: String,
        /// Error message
        message: String,
    },
}

impl AdxError {
    /// Create a validation error from validator errors
    pub fn from_validation_errors(errors: &validator::ValidationErrors) -> Self {
        let mut field_errors = HashMap::new();

        for (field, field_errors_list) in errors.field_errors() {
            let messages: Vec<String> = field_errors_list
                .iter()
                .map(|error| {
                    error
                        .message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("Invalid {}", field))
                })
                .collect();
            field_errors.insert(field.to_string(), messages);
        }

        Self::Validation {
            message: "Validation failed".to_string(),
            field_errors,
        }
    }

    /// Get the error code for this error type
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::Validation { .. } => "VALIDATION_ERROR",
            Self::Authentication { .. } => "AUTHENTICATION_ERROR",
            Self::Authorization { .. } => "AUTHORIZATION_ERROR",
            Self::NotFound { .. } => "NOT_FOUND",
            Self::Conflict { .. } => "CONFLICT",
            Self::Database { .. } => "DATABASE_ERROR",
            Self::ExternalService { .. } => "EXTERNAL_SERVICE_ERROR",
            Self::Workflow { .. } => "WORKFLOW_ERROR",
            Self::RateLimit { .. } => "RATE_LIMIT_ERROR",
            Self::Internal { .. } => "INTERNAL_ERROR",
            Self::Tenant { .. } => "TENANT_ERROR",
        }
    }

    /// Get the HTTP status code for this error
    pub fn status_code(&self) -> u16 {
        match self {
            Self::Validation { .. } => 400,
            Self::Authentication { .. } => 401,
            Self::Authorization { .. } => 403,
            Self::NotFound { .. } => 404,
            Self::Conflict { .. } => 409,
            Self::RateLimit { .. } => 429,
            Self::Database { .. } => 500,
            Self::ExternalService { .. } => 502,
            Self::Workflow { .. } => 500,
            Self::Internal { .. } => 500,
            Self::Tenant { .. } => 400,
        }
    }
}

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiResponse<T> {
    /// Indicates if the operation was successful
    pub success: bool,
    /// Response data (present on success)
    pub data: Option<T>,
    /// Error information (present on failure)
    pub error: Option<ApiError>,
    /// Additional metadata
    pub metadata: Option<ResponseMetadata>,
}

/// API error information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiError {
    /// Error code
    pub code: String,
    /// Human-readable error message
    pub message: String,
    /// Field-specific errors for validation failures
    pub field_errors: Option<HashMap<String, Vec<String>>>,
    /// Additional error details
    pub details: Option<serde_json::Value>,
}

/// Response metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResponseMetadata {
    /// Request ID for tracing
    pub request_id: Option<String>,
    /// Response timestamp
    pub timestamp: crate::Timestamp,
    /// Processing time in milliseconds
    pub processing_time_ms: Option<u64>,
    /// API version
    pub version: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Create a successful response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            metadata: Some(ResponseMetadata {
                request_id: None,
                timestamp: chrono::Utc::now(),
                processing_time_ms: None,
                version: Some(crate::VERSION.to_string()),
            }),
        }
    }

    /// Create an error response
    pub fn error(error: AdxError) -> Self {
        let api_error = ApiError {
            code: error.error_code().to_string(),
            message: error.to_string(),
            field_errors: match &error {
                AdxError::Validation { field_errors, .. } => Some(field_errors.clone()),
                _ => None,
            },
            details: None,
        };

        Self {
            success: false,
            data: None,
            error: Some(api_error),
            metadata: Some(ResponseMetadata {
                request_id: None,
                timestamp: chrono::Utc::now(),
                processing_time_ms: None,
                version: Some(crate::VERSION.to_string()),
            }),
        }
    }

    /// Add metadata to the response
    pub fn with_metadata(mut self, metadata: ResponseMetadata) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Add request ID to the response
    pub fn with_request_id(mut self, request_id: String) -> Self {
        if let Some(ref mut metadata) = self.metadata {
            metadata.request_id = Some(request_id);
        }
        self
    }
}

/// Pagination parameters for list operations
#[derive(Debug, Clone, Serialize, Deserialize, Validate, PartialEq)]
pub struct PaginationParams {
    /// Page number (1-based)
    #[validate(range(min = 1, max = 10000))]
    pub page: Option<u32>,
    /// Number of items per page
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u32>,
    /// Sort field
    pub sort_by: Option<String>,
    /// Sort direction
    pub sort_direction: Option<SortDirection>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            limit: Some(20),
            sort_by: None,
            sort_direction: Some(SortDirection::Asc),
        }
    }
}

/// Sort direction for queries
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    /// Ascending order
    Asc,
    /// Descending order
    Desc,
}

/// Pagination metadata for list responses
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaginationMeta {
    /// Current page number
    pub current_page: u32,
    /// Items per page
    pub per_page: u32,
    /// Total number of items
    pub total_items: u64,
    /// Total number of pages
    pub total_pages: u32,
    /// Whether there's a next page
    pub has_next_page: bool,
    /// Whether there's a previous page
    pub has_previous_page: bool,
}

impl PaginationMeta {
    /// Create pagination metadata
    pub fn new(current_page: u32, per_page: u32, total_items: u64) -> Self {
        let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;

        Self {
            current_page,
            per_page,
            total_items,
            total_pages,
            has_next_page: current_page < total_pages,
            has_previous_page: current_page > 1,
        }
    }
}

/// Paginated list response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaginatedResponse<T> {
    /// List of items
    pub items: Vec<T>,
    /// Pagination metadata
    pub pagination: PaginationMeta,
}

impl<T> PaginatedResponse<T> {
    /// Create a new paginated response
    pub fn new(items: Vec<T>, pagination: PaginationMeta) -> Self {
        Self { items, pagination }
    }
}

/// Health check status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    /// Service is healthy
    Healthy,
    /// Service is degraded but functional
    Degraded,
    /// Service is unhealthy
    Unhealthy,
}

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HealthCheck {
    /// Overall service status
    pub status: HealthStatus,
    /// Service version
    pub version: String,
    /// Timestamp of the health check
    pub timestamp: crate::Timestamp,
    /// Individual component checks
    pub checks: HashMap<String, ComponentHealth>,
}

/// Health status of an individual component
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComponentHealth {
    /// Component status
    pub status: HealthStatus,
    /// Response time in milliseconds
    pub response_time_ms: Option<u64>,
    /// Additional details
    pub details: Option<String>,
}

/// Audit log entry
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuditLogEntry {
    /// Unique audit log ID
    pub id: Uuid,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// User ID who performed the action
    pub user_id: Option<Uuid>,
    /// Action performed
    pub action: String,
    /// Resource type affected
    pub resource_type: String,
    /// Resource ID affected
    pub resource_id: Option<String>,
    /// Additional context data
    pub context: Option<serde_json::Value>,
    /// IP address of the client
    pub client_ip: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Timestamp when the action occurred
    pub timestamp: crate::Timestamp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adx_error_status_codes() {
        assert_eq!(
            AdxError::Validation {
                message: "test".to_string(),
                field_errors: HashMap::new()
            }
            .status_code(),
            400
        );
        assert_eq!(
            AdxError::Authentication {
                message: "test".to_string()
            }
            .status_code(),
            401
        );
        assert_eq!(
            AdxError::Authorization {
                message: "test".to_string()
            }
            .status_code(),
            403
        );
        assert_eq!(
            AdxError::NotFound {
                resource_type: "user".to_string(),
                resource_id: "123".to_string()
            }
            .status_code(),
            404
        );
    }

    #[test]
    fn test_api_response_success() {
        let response = ApiResponse::success("test data");
        assert!(response.success);
        assert_eq!(response.data, Some("test data"));
        assert!(response.error.is_none());
        assert!(response.metadata.is_some());
    }

    #[test]
    fn test_api_response_error() {
        let error = AdxError::NotFound {
            resource_type: "user".to_string(),
            resource_id: "123".to_string(),
        };
        let response: ApiResponse<String> = ApiResponse::error(error);
        assert!(!response.success);
        assert!(response.data.is_none());
        assert!(response.error.is_some());
        assert_eq!(response.error.unwrap().code, "NOT_FOUND");
    }

    #[test]
    fn test_pagination_meta() {
        let meta = PaginationMeta::new(2, 10, 95);
        assert_eq!(meta.current_page, 2);
        assert_eq!(meta.per_page, 10);
        assert_eq!(meta.total_items, 95);
        assert_eq!(meta.total_pages, 10);
        assert!(meta.has_next_page);
        assert!(meta.has_previous_page);
    }
}
