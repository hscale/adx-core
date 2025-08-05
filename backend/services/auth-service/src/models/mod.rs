//! Data models for ADX CORE Authentication Service
//!
//! This module contains all data structures used throughout the authentication service,
//! including database entities, API request/response models, and internal data types.
//!
//! The models are organized into the following categories:
//! - User-related models (users, profiles, preferences)
//! - Authentication models (credentials, tokens, sessions)
//! - Authorization models (roles, permissions, policies)
//! - Multi-factor authentication models (TOTP, SMS, backup codes)
//! - Audit and logging models (events, logs, metrics)
//! - External integration models (SSO, API keys)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub mod api_key;
pub mod audit;
pub mod auth;
pub mod mfa;
pub mod permission;
pub mod role;
pub mod session;
pub mod sso;
pub mod tenant;
pub mod token;
pub mod user;

pub use api_key::*;
pub use audit::*;
pub use auth::*;
pub use mfa::*;
pub use permission::*;
pub use role::*;
pub use session::*;
pub use sso::*;
pub use tenant::*;
pub use token::*;
pub use user::*;

/// Common metadata for all entities
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct EntityMetadata {
    /// Unique identifier
    pub id: Uuid,

    /// Tenant ID for multi-tenant isolation
    pub tenant_id: Uuid,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Created by user ID
    pub created_by: Option<Uuid>,

    /// Last updated by user ID
    pub updated_by: Option<Uuid>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: i64,
}

/// Standard error types for the authentication service
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Authentication failed")]
    AuthenticationFailed,

    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Account locked")]
    AccountLocked,

    #[error("Account disabled")]
    AccountDisabled,

    #[error("Account not verified")]
    AccountNotVerified,

    #[error("Token expired")]
    TokenExpired,

    #[error("Token invalid")]
    TokenInvalid,

    #[error("Token blacklisted")]
    TokenBlacklisted,

    #[error("Session expired")]
    SessionExpired,

    #[error("Session invalid")]
    SessionInvalid,

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Permission denied")]
    PermissionDenied,

    #[error("Insufficient privileges")]
    InsufficientPrivileges,

    #[error("User not found")]
    UserNotFound,

    #[error("User already exists")]
    UserAlreadyExists,

    #[error("Email already registered")]
    EmailAlreadyRegistered,

    #[error("Invalid email format")]
    InvalidEmailFormat,

    #[error("Password too weak")]
    PasswordTooWeak,

    #[error("Password reused")]
    PasswordReused,

    #[error("Password expired")]
    PasswordExpired,

    #[error("MFA required")]
    MfaRequired,

    #[error("MFA code invalid")]
    MfaCodeInvalid,

    #[error("MFA code expired")]
    MfaCodeExpired,

    #[error("MFA not configured")]
    MfaNotConfigured,

    #[error("Tenant not found")]
    TenantNotFound,

    #[error("Tenant disabled")]
    TenantDisabled,

    #[error("Role not found")]
    RoleNotFound,

    #[error("Permission not found")]
    PermissionNotFound,

    #[error("SSO provider not found")]
    SsoProviderNotFound,

    #[error("SSO authentication failed")]
    SsoAuthenticationFailed,

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("External service error: {0}")]
    ExternalServiceError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Internal server error: {0}")]
    InternalError(String),
}

/// Result type for authentication operations
pub type AuthResult<T> = Result<T, AuthError>;

/// Status enumeration for various entities
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "status", rename_all = "lowercase")]
pub enum Status {
    Active,
    Inactive,
    Pending,
    Suspended,
    Disabled,
    Deleted,
}

/// Verification status for emails, phones, etc.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "verification_status", rename_all = "lowercase")]
pub enum VerificationStatus {
    Unverified,
    Pending,
    Verified,
    Failed,
    Expired,
}

/// Priority levels for various operations
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "priority", rename_all = "lowercase")]
pub enum Priority {
    Low,
    Normal,
    High,
    Critical,
}

/// Severity levels for security events
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "severity", rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Device types for device tracking
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "device_type", rename_all = "lowercase")]
pub enum DeviceType {
    Desktop,
    Mobile,
    Tablet,
    Unknown,
}

/// Operating system types
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "os_type", rename_all = "lowercase")]
pub enum OsType {
    Windows,
    MacOS,
    Linux,
    iOS,
    Android,
    Unknown,
}

/// Browser types
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "browser_type", rename_all = "lowercase")]
pub enum BrowserType {
    Chrome,
    Firefox,
    Safari,
    Edge,
    Opera,
    Unknown,
}

/// Location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    /// Country code (ISO 3166-1 alpha-2)
    pub country: Option<String>,

    /// Country name
    pub country_name: Option<String>,

    /// Region/state
    pub region: Option<String>,

    /// City
    pub city: Option<String>,

    /// Postal code
    pub postal_code: Option<String>,

    /// Latitude
    pub latitude: Option<f64>,

    /// Longitude
    pub longitude: Option<f64>,

    /// Timezone
    pub timezone: Option<String>,
}

/// Device fingerprint information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceFingerprint {
    /// User agent string
    pub user_agent: String,

    /// Screen resolution
    pub screen_resolution: Option<String>,

    /// Color depth
    pub color_depth: Option<u32>,

    /// Timezone offset
    pub timezone_offset: Option<i32>,

    /// Language
    pub language: Option<String>,

    /// Platform
    pub platform: Option<String>,

    /// Available fonts
    pub fonts: Vec<String>,

    /// Plugins
    pub plugins: Vec<String>,

    /// Canvas fingerprint
    pub canvas_fingerprint: Option<String>,

    /// WebGL fingerprint
    pub webgl_fingerprint: Option<String>,

    /// Audio fingerprint
    pub audio_fingerprint: Option<String>,
}

/// Request metadata for audit logging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestMetadata {
    /// Request ID for tracing
    pub request_id: String,

    /// HTTP method
    pub method: String,

    /// Request path
    pub path: String,

    /// Query parameters
    pub query_params: HashMap<String, String>,

    /// Request headers
    pub headers: HashMap<String, String>,

    /// Client IP address
    pub client_ip: String,

    /// User agent
    pub user_agent: Option<String>,

    /// Referrer
    pub referrer: Option<String>,

    /// Request timestamp
    pub timestamp: DateTime<Utc>,

    /// Request size in bytes
    pub request_size: Option<u64>,

    /// Response status code
    pub response_status: Option<u16>,

    /// Response size in bytes
    pub response_size: Option<u64>,

    /// Processing duration in milliseconds
    pub processing_duration: Option<u64>,
}

/// Pagination parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    /// Page number (1-based)
    pub page: u32,

    /// Items per page
    pub per_page: u32,

    /// Total number of items
    pub total: u64,

    /// Total number of pages
    pub total_pages: u32,

    /// Whether there's a next page
    pub has_next: bool,

    /// Whether there's a previous page
    pub has_prev: bool,
}

/// Paginated response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    /// The data items
    pub data: Vec<T>,

    /// Pagination metadata
    pub pagination: Pagination,
}

/// Filter criteria for queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterCriteria {
    /// Field name to filter by
    pub field: String,

    /// Filter operator
    pub operator: FilterOperator,

    /// Filter value
    pub value: serde_json::Value,
}

/// Filter operators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOperator {
    Equals,
    NotEquals,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Like,
    ILike,
    In,
    NotIn,
    IsNull,
    IsNotNull,
    Between,
    Contains,
    StartsWith,
    EndsWith,
}

/// Sort criteria for queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortCriteria {
    /// Field name to sort by
    pub field: String,

    /// Sort direction
    pub direction: SortDirection,
}

/// Sort directions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Query parameters for list operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryParams {
    /// Pagination parameters
    pub pagination: Option<Pagination>,

    /// Filter criteria
    pub filters: Vec<FilterCriteria>,

    /// Sort criteria
    pub sort: Vec<SortCriteria>,

    /// Search query
    pub search: Option<String>,

    /// Include deleted records
    pub include_deleted: bool,
}

/// API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    /// Success status
    pub success: bool,

    /// Response data
    pub data: Option<T>,

    /// Error message
    pub error: Option<String>,

    /// Error code
    pub error_code: Option<String>,

    /// Request ID for tracing
    pub request_id: Option<String>,

    /// Response timestamp
    pub timestamp: DateTime<Utc>,
}

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    /// Service status
    pub status: String,

    /// Service version
    pub version: String,

    /// Timestamp
    pub timestamp: DateTime<Utc>,

    /// Dependencies status
    pub dependencies: HashMap<String, DependencyHealth>,
}

/// Dependency health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyHealth {
    /// Dependency status
    pub status: String,

    /// Response time in milliseconds
    pub response_time: Option<u64>,

    /// Error message if unhealthy
    pub error: Option<String>,

    /// Last check timestamp
    pub last_check: DateTime<Utc>,
}

impl Default for EntityMetadata {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            created_at: now,
            updated_at: now,
            created_by: None,
            updated_by: None,
            deleted_at: None,
            version: 1,
        }
    }
}

impl Default for Status {
    fn default() -> Self {
        Status::Active
    }
}

impl Default for VerificationStatus {
    fn default() -> Self {
        VerificationStatus::Unverified
    }
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Normal
    }
}

impl Default for Severity {
    fn default() -> Self {
        Severity::Info
    }
}

impl<T> ApiResponse<T> {
    /// Create a successful response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            error_code: None,
            request_id: None,
            timestamp: Utc::now(),
        }
    }

    /// Create an error response
    pub fn error(error: String, error_code: Option<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
            error_code,
            request_id: None,
            timestamp: Utc::now(),
        }
    }

    /// Set request ID for tracing
    pub fn with_request_id(mut self, request_id: String) -> Self {
        self.request_id = Some(request_id);
        self
    }
}

impl Pagination {
    /// Create pagination from page, per_page, and total
    pub fn new(page: u32, per_page: u32, total: u64) -> Self {
        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;
        let has_next = page < total_pages;
        let has_prev = page > 1;

        Self {
            page,
            per_page,
            total,
            total_pages,
            has_next,
            has_prev,
        }
    }

    /// Calculate offset for database queries
    pub fn offset(&self) -> u64 {
        ((self.page - 1) * self.per_page) as u64
    }

    /// Calculate limit for database queries
    pub fn limit(&self) -> u64 {
        self.per_page as u64
    }
}

impl<T> PaginatedResponse<T> {
    /// Create a new paginated response
    pub fn new(data: Vec<T>, pagination: Pagination) -> Self {
        Self { data, pagination }
    }
}

impl From<sqlx::Error> for AuthError {
    fn from(err: sqlx::Error) -> Self {
        AuthError::DatabaseError(err.to_string())
    }
}

impl From<redis::RedisError> for AuthError {
    fn from(err: redis::RedisError) -> Self {
        AuthError::ExternalServiceError(format!("Redis error: {}", err))
    }
}

impl From<reqwest::Error> for AuthError {
    fn from(err: reqwest::Error) -> Self {
        AuthError::ExternalServiceError(format!("HTTP client error: {}", err))
    }
}

impl From<serde_json::Error> for AuthError {
    fn from(err: serde_json::Error) -> Self {
        AuthError::ValidationError(format!("JSON serialization error: {}", err))
    }
}

impl From<uuid::Error> for AuthError {
    fn from(err: uuid::Error) -> Self {
        AuthError::ValidationError(format!("UUID error: {}", err))
    }
}

impl From<chrono::ParseError> for AuthError {
    fn from(err: chrono::ParseError) -> Self {
        AuthError::ValidationError(format!("Date parse error: {}", err))
    }
}

impl From<anyhow::Error> for AuthError {
    fn from(err: anyhow::Error) -> Self {
        AuthError::InternalError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_metadata_default() {
        let metadata = EntityMetadata::default();
        assert_ne!(metadata.id, Uuid::nil());
        assert_ne!(metadata.tenant_id, Uuid::nil());
        assert_eq!(metadata.version, 1);
    }

    #[test]
    fn test_api_response_success() {
        let response = ApiResponse::success("test data");
        assert!(response.success);
        assert_eq!(response.data, Some("test data"));
        assert!(response.error.is_none());
    }

    #[test]
    fn test_api_response_error() {
        let response: ApiResponse<()> =
            ApiResponse::error("Test error".to_string(), Some("TEST_ERROR".to_string()));
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.error, Some("Test error".to_string()));
        assert_eq!(response.error_code, Some("TEST_ERROR".to_string()));
    }

    #[test]
    fn test_pagination_calculation() {
        let pagination = Pagination::new(2, 10, 25);
        assert_eq!(pagination.page, 2);
        assert_eq!(pagination.per_page, 10);
        assert_eq!(pagination.total, 25);
        assert_eq!(pagination.total_pages, 3);
        assert!(pagination.has_next);
        assert!(pagination.has_prev);
        assert_eq!(pagination.offset(), 10);
        assert_eq!(pagination.limit(), 10);
    }

    #[test]
    fn test_auth_error_conversion() {
        let sql_error = sqlx::Error::RowNotFound;
        let auth_error: AuthError = sql_error.into();
        matches!(auth_error, AuthError::DatabaseError(_));
    }
}
