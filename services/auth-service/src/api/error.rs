//! Error handling for Authentication API
//!
//! This module provides comprehensive error handling with consistent API responses,
//! proper HTTP status codes, and detailed error information for debugging.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::api::dto::{ApiErrorResponse, ResponseMetadata};
use crate::services::ServiceError;

// ============================================================================
// API ERROR TYPES
// ============================================================================

/// Main API error enum with detailed error information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", content = "details")]
pub enum ApiError {
    /// Bad request with validation details
    BadRequest {
        message: String,
        details: Option<serde_json::Value>,
    },

    /// Authentication required
    Unauthorized {
        message: String,
        challenge: Option<String>,
    },

    /// Access forbidden
    Forbidden {
        message: String,
        required_permissions: Option<Vec<String>>,
    },

    /// Resource not found
    NotFound {
        message: String,
        resource_type: Option<String>,
        resource_id: Option<String>,
    },

    /// Resource conflict (duplicate, version mismatch, etc.)
    Conflict {
        message: String,
        conflict_type: Option<String>,
    },

    /// Validation failed with field-level errors
    ValidationFailed {
        message: String,
        errors: Vec<ValidationError>,
    },

    /// Rate limit exceeded
    RateLimited {
        message: String,
        retry_after: Option<u64>,
        limit_type: Option<String>,
    },

    /// Unsupported media type
    UnsupportedMediaType {
        message: String,
        supported_types: Vec<String>,
    },

    /// Payload too large
    PayloadTooLarge {
        message: String,
        max_size: Option<u64>,
        actual_size: Option<u64>,
    },

    /// Internal server error
    InternalError { message: String, error_id: Uuid },

    /// Service unavailable
    ServiceUnavailable {
        message: String,
        retry_after: Option<u64>,
        service_name: Option<String>,
    },

    /// Gateway timeout
    GatewayTimeout {
        message: String,
        timeout_seconds: Option<u64>,
    },
}

/// Field-level validation error
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ValidationError {
    /// Field name that failed validation
    pub field: String,

    /// Validation error message
    pub message: String,

    /// Validation rule that failed
    pub rule: Option<String>,

    /// Rejected value (sanitized)
    pub rejected_value: Option<String>,
}

/// Security audit information for errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAudit {
    /// IP address of the request
    pub ip_address: Option<String>,

    /// User agent of the request
    pub user_agent: Option<String>,

    /// User ID if authenticated
    pub user_id: Option<Uuid>,

    /// Tenant ID from request
    pub tenant_id: Option<Uuid>,

    /// Request path
    pub request_path: String,

    /// Request method
    pub request_method: String,

    /// Timestamp of the error
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

// ============================================================================
// API ERROR IMPLEMENTATION
// ============================================================================

impl ApiError {
    /// Get HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::BadRequest { .. } => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden { .. } => StatusCode::FORBIDDEN,
            ApiError::NotFound { .. } => StatusCode::NOT_FOUND,
            ApiError::Conflict { .. } => StatusCode::CONFLICT,
            ApiError::ValidationFailed { .. } => StatusCode::BAD_REQUEST,
            ApiError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            ApiError::UnsupportedMediaType { .. } => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ApiError::PayloadTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
            ApiError::InternalError { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::GatewayTimeout { .. } => StatusCode::GATEWAY_TIMEOUT,
        }
    }

    /// Get error category for monitoring and alerting
    pub fn category(&self) -> ErrorCategory {
        match self {
            ApiError::BadRequest { .. } | ApiError::ValidationFailed { .. } => {
                ErrorCategory::ClientError
            }
            ApiError::Unauthorized { .. } => ErrorCategory::AuthenticationError,
            ApiError::Forbidden { .. } => ErrorCategory::AuthorizationError,
            ApiError::NotFound { .. } => ErrorCategory::ClientError,
            ApiError::Conflict { .. } => ErrorCategory::ClientError,
            ApiError::RateLimited { .. } => ErrorCategory::RateLimitError,
            ApiError::UnsupportedMediaType { .. } => ErrorCategory::ClientError,
            ApiError::PayloadTooLarge { .. } => ErrorCategory::ClientError,
            ApiError::InternalError { .. } => ErrorCategory::ServerError,
            ApiError::ServiceUnavailable { .. } => ErrorCategory::ServerError,
            ApiError::GatewayTimeout { .. } => ErrorCategory::ServerError,
        }
    }

    /// Check if error should be retried
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            ApiError::ServiceUnavailable { .. }
                | ApiError::GatewayTimeout { .. }
                | ApiError::RateLimited { .. }
        )
    }

    /// Check if error should be logged as a security event
    pub fn is_security_relevant(&self) -> bool {
        matches!(
            self,
            ApiError::Unauthorized { .. }
                | ApiError::Forbidden { .. }
                | ApiError::RateLimited { .. }
        )
    }

    /// Get retry after seconds if applicable
    pub fn retry_after(&self) -> Option<u64> {
        match self {
            ApiError::RateLimited { retry_after, .. } => *retry_after,
            ApiError::ServiceUnavailable { retry_after, .. } => *retry_after,
            _ => None,
        }
    }
}

/// Error category for monitoring
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCategory {
    ClientError,
    AuthenticationError,
    AuthorizationError,
    RateLimitError,
    ServerError,
}

// ============================================================================
// AXUM INTEGRATION
// ============================================================================

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let response = ApiErrorResponse {
            success: false,
            error: self,
            metadata: ResponseMetadata {
                timestamp: chrono::Utc::now(),
                request_id: Uuid::new_v4(),
                version: "1.0.0".to_string(),
            },
        };

        (status, Json(response)).into_response()
    }
}

// ============================================================================
// ERROR MAPPING FROM SERVICE LAYER
// ============================================================================

impl From<ServiceError> for ApiError {
    fn from(service_error: ServiceError) -> Self {
        match service_error {
            ServiceError::AuthenticationFailed { message } => ApiError::Unauthorized {
                message,
                challenge: Some("Bearer".to_string()),
            },
            ServiceError::AuthorizationDenied { message } => ApiError::Forbidden {
                message,
                required_permissions: None,
            },
            ServiceError::ValidationError { message } => ApiError::BadRequest {
                message,
                details: None,
            },
            ServiceError::RateLimitExceeded { message } => ApiError::RateLimited {
                message,
                retry_after: Some(60),
                limit_type: None,
            },
            ServiceError::MfaRequired => ApiError::Unauthorized {
                message: "Multi-factor authentication required".to_string(),
                challenge: Some("MFA".to_string()),
            },
            ServiceError::MfaVerificationFailed => ApiError::Unauthorized {
                message: "Multi-factor authentication verification failed".to_string(),
                challenge: Some("MFA".to_string()),
            },
            ServiceError::AccountLocked { reason } => ApiError::Forbidden {
                message: format!("Account locked: {}", reason),
                required_permissions: None,
            },
            ServiceError::AccountSuspended { reason } => ApiError::Forbidden {
                message: format!("Account suspended: {}", reason),
                required_permissions: None,
            },
            ServiceError::TokenExpired => ApiError::Unauthorized {
                message: "Access token has expired".to_string(),
                challenge: Some("Bearer".to_string()),
            },
            ServiceError::TokenInvalid => ApiError::Unauthorized {
                message: "Invalid access token".to_string(),
                challenge: Some("Bearer".to_string()),
            },
            ServiceError::SessionNotFound => ApiError::Unauthorized {
                message: "Session not found or expired".to_string(),
                challenge: Some("Bearer".to_string()),
            },
            ServiceError::SessionExpired => ApiError::Unauthorized {
                message: "Session has expired".to_string(),
                challenge: Some("Bearer".to_string()),
            },
            ServiceError::UserNotFound => ApiError::NotFound {
                message: "User not found".to_string(),
                resource_type: Some("user".to_string()),
                resource_id: None,
            },
            ServiceError::EmailAlreadyExists => ApiError::Conflict {
                message: "An account with this email address already exists".to_string(),
                conflict_type: Some("duplicate_email".to_string()),
            },
            ServiceError::UsernameAlreadyExists => ApiError::Conflict {
                message: "This username is already taken".to_string(),
                conflict_type: Some("duplicate_username".to_string()),
            },
            ServiceError::PasswordPolicyViolation => ApiError::BadRequest {
                message: "Password does not meet security requirements".to_string(),
                details: Some(serde_json::json!({
                    "requirements": [
                        "At least 8 characters long",
                        "Contains uppercase and lowercase letters",
                        "Contains at least one number",
                        "Contains at least one special character"
                    ]
                })),
            },
            ServiceError::PermissionDenied { permission } => ApiError::Forbidden {
                message: format!("Insufficient permissions"),
                required_permissions: Some(vec![permission]),
            },
            ServiceError::RoleNotFound { role } => ApiError::NotFound {
                message: format!("Role '{}' not found", role),
                resource_type: Some("role".to_string()),
                resource_id: Some(role),
            },
            ServiceError::TenantAccessDenied => ApiError::Forbidden {
                message: "Access denied for this tenant".to_string(),
                required_permissions: None,
            },
            ServiceError::ExternalServiceError { service } => ApiError::ServiceUnavailable {
                message: format!("External service '{}' is currently unavailable", service),
                retry_after: Some(30),
                service_name: Some(service),
            },
            ServiceError::ConfigurationError { message } => ApiError::InternalError {
                message: "Service configuration error".to_string(),
                error_id: Uuid::new_v4(),
            },
            ServiceError::DatabaseError { message } => ApiError::InternalError {
                message: "Database operation failed".to_string(),
                error_id: Uuid::new_v4(),
            },
            ServiceError::CacheError { message } => ApiError::InternalError {
                message: "Cache operation failed".to_string(),
                error_id: Uuid::new_v4(),
            },
            ServiceError::InternalError { message } => ApiError::InternalError {
                message: "An internal error occurred".to_string(),
                error_id: Uuid::new_v4(),
            },
        }
    }
}

// ============================================================================
// VALIDATION ERROR MAPPING
// ============================================================================

impl From<validator::ValidationErrors> for ApiError {
    fn from(validation_errors: validator::ValidationErrors) -> Self {
        let errors = validation_errors
            .field_errors()
            .iter()
            .map(|(field, field_errors)| {
                ValidationError {
                    field: field.to_string(),
                    message: field_errors
                        .iter()
                        .map(|e| {
                            e.message
                                .as_ref()
                                .map(|cow| cow.to_string())
                                .unwrap_or_else(|| "Invalid value".to_string())
                        })
                        .collect::<Vec<_>>()
                        .join(", "),
                    rule: field_errors.first().map(|e| e.code.to_string()),
                    rejected_value: None, // Don't expose potentially sensitive data
                }
            })
            .collect();

        ApiError::ValidationFailed {
            message: "Request validation failed".to_string(),
            errors,
        }
    }
}

// ============================================================================
// ERROR BUILDER UTILITIES
// ============================================================================

impl ApiError {
    /// Create a bad request error
    pub fn bad_request(message: impl Into<String>) -> Self {
        ApiError::BadRequest {
            message: message.into(),
            details: None,
        }
    }

    /// Create an unauthorized error
    pub fn unauthorized(message: impl Into<String>) -> Self {
        ApiError::Unauthorized {
            message: message.into(),
            challenge: Some("Bearer".to_string()),
        }
    }

    /// Create a forbidden error
    pub fn forbidden(message: impl Into<String>) -> Self {
        ApiError::Forbidden {
            message: message.into(),
            required_permissions: None,
        }
    }

    /// Create a not found error
    pub fn not_found(message: impl Into<String>) -> Self {
        ApiError::NotFound {
            message: message.into(),
            resource_type: None,
            resource_id: None,
        }
    }

    /// Create a conflict error
    pub fn conflict(message: impl Into<String>) -> Self {
        ApiError::Conflict {
            message: message.into(),
            conflict_type: None,
        }
    }

    /// Create a rate limited error
    pub fn rate_limited(message: impl Into<String>, retry_after: Option<u64>) -> Self {
        ApiError::RateLimited {
            message: message.into(),
            retry_after,
            limit_type: None,
        }
    }

    /// Create an internal error
    pub fn internal(message: impl Into<String>) -> Self {
        ApiError::InternalError {
            message: message.into(),
            error_id: Uuid::new_v4(),
        }
    }

    /// Create a service unavailable error
    pub fn service_unavailable(message: impl Into<String>, retry_after: Option<u64>) -> Self {
        ApiError::ServiceUnavailable {
            message: message.into(),
            retry_after,
            service_name: None,
        }
    }
}

// ============================================================================
// ERROR RESPONSE HELPERS
// ============================================================================

/// Create a standardized error response
pub fn error_response(error: ApiError) -> (StatusCode, Json<ApiErrorResponse>) {
    let status = error.status_code();
    let response = ApiErrorResponse {
        success: false,
        error: error.clone(),
        metadata: ResponseMetadata {
            timestamp: chrono::Utc::now(),
            request_id: Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    };
    (status, Json(response))
}

/// Error result type for API handlers
pub type ApiResult<T> = Result<T, ApiError>;

// ============================================================================
// LOGGING AND MONITORING HELPERS
// ============================================================================

/// Log error for monitoring and debugging
pub fn log_error(error: &ApiError, security_audit: Option<SecurityAudit>) {
    use tracing::{error, info, warn};

    match error.category() {
        ErrorCategory::ServerError => {
            error!(
                error = ?error,
                category = "server_error",
                "Server error occurred"
            );
        }
        ErrorCategory::AuthenticationError | ErrorCategory::AuthorizationError => {
            warn!(
                error = ?error,
                category = "security",
                audit = ?security_audit,
                "Security-related error"
            );
        }
        ErrorCategory::RateLimitError => {
            info!(
                error = ?error,
                category = "rate_limit",
                "Rate limit exceeded"
            );
        }
        ErrorCategory::ClientError => {
            info!(
                error = ?error,
                category = "client_error",
                "Client error"
            );
        }
    }
}

/// Create error metrics for monitoring
pub fn record_error_metrics(error: &ApiError) {
    // TODO: Integrate with metrics collection system (Prometheus, etc.)
    // This would increment counters for different error types
}
