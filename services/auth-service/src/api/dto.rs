//! Data Transfer Objects for Authentication API
//!
//! This module contains all request and response models for the authentication API,
//! with validation, serialization, and OpenAPI schema generation.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

// ============================================================================
// COMMON API TYPES
// ============================================================================

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: T,
    pub error: Option<String>,
    pub metadata: ResponseMetadata,
}

/// Error response wrapper
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorResponse {
    pub success: bool,
    pub error: ApiError,
    pub metadata: ResponseMetadata,
}

/// Response metadata
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResponseMetadata {
    pub timestamp: DateTime<Utc>,
    pub request_id: Uuid,
    pub version: String,
}

/// API error details
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", content = "details")]
pub enum ApiError {
    BadRequest { message: String },
    Unauthorized { message: String },
    Forbidden { message: String },
    NotFound { message: String },
    Conflict { message: String },
    ValidationFailed { errors: Vec<ValidationError> },
    RateLimited { retry_after: Option<u64> },
    InternalError { message: String },
    ServiceUnavailable { message: String },
}

/// Validation error details
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl ApiError {
    pub fn status_code(&self) -> axum::http::StatusCode {
        use axum::http::StatusCode;
        match self {
            ApiError::BadRequest { .. } => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden { .. } => StatusCode::FORBIDDEN,
            ApiError::NotFound { .. } => StatusCode::NOT_FOUND,
            ApiError::Conflict { .. } => StatusCode::CONFLICT,
            ApiError::ValidationFailed { .. } => StatusCode::BAD_REQUEST,
            ApiError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            ApiError::InternalError { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

// ============================================================================
// AUTHENTICATION DTOs
// ============================================================================

/// User login request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    /// User email address
    #[validate(email, length(max = 320))]
    pub email: String,

    /// User password
    #[validate(length(min = 1, max = 128))]
    pub password: String,

    /// MFA verification code (if MFA is enabled)
    #[validate(length(min = 6, max = 8))]
    pub mfa_code: Option<String>,

    /// Remember me option for extended session
    #[serde(default)]
    pub remember_me: bool,

    /// Device fingerprint for security tracking
    pub device_fingerprint: Option<String>,
}

/// User login response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    /// JWT access token
    pub access_token: Option<String>,

    /// JWT refresh token
    pub refresh_token: Option<String>,

    /// Token expiration in seconds
    pub expires_in: Option<u64>,

    /// User ID
    pub user_id: Uuid,

    /// Whether MFA is required for this login
    pub mfa_required: bool,

    /// MFA token for completing authentication
    pub mfa_token: Option<String>,

    /// Session ID
    pub session_id: Option<Uuid>,

    /// User profile information
    pub user_profile: Option<UserProfile>,
}

/// User registration request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct RegisterRequest {
    /// User email address
    #[validate(email, length(max = 320))]
    pub email: String,

    /// User password
    #[validate(length(min = 8, max = 128))]
    pub password: String,

    /// User full name
    #[validate(length(min = 1, max = 255))]
    pub name: String,

    /// Agree to terms of service
    #[validate(custom = "validate_terms_accepted")]
    pub terms_accepted: bool,

    /// Marketing emails consent
    #[serde(default)]
    pub marketing_consent: bool,
}

/// User registration response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RegisterResponse {
    /// Created user ID
    pub user_id: Uuid,

    /// Whether email verification is required
    pub email_verification_required: bool,

    /// Message to display to user
    pub message: String,
}

/// Token refresh request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct RefreshTokenRequest {
    /// Refresh token
    #[validate(length(min = 1))]
    pub refresh_token: String,
}

/// Token refresh response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RefreshTokenResponse {
    /// New access token
    pub access_token: String,

    /// Token expiration in seconds
    pub expires_in: u64,

    /// New refresh token (if rotated)
    pub refresh_token: Option<String>,
}

/// Forgot password request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct ForgotPasswordRequest {
    /// User email address
    #[validate(email, length(max = 320))]
    pub email: String,
}

/// Forgot password response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ForgotPasswordResponse {
    /// Message to display to user
    pub message: String,
}

/// Reset password request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct ResetPasswordRequest {
    /// Password reset token
    #[validate(length(min = 1))]
    pub token: String,

    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

/// Reset password response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResetPasswordResponse {
    /// Whether password reset was successful
    pub success: bool,

    /// Message to display to user
    pub message: String,
}

// ============================================================================
// MFA DTOs
// ============================================================================

/// MFA setup request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct SetupMfaRequest {
    /// MFA method (totp, sms, email)
    #[validate(custom = "validate_mfa_method")]
    pub method: String,

    /// Phone number for SMS MFA
    #[validate(length(max = 20))]
    pub phone_number: Option<String>,
}

/// MFA setup response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SetupMfaResponse {
    /// TOTP secret for QR code generation
    pub secret: Option<String>,

    /// QR code data URL for TOTP setup
    pub qr_code: Option<String>,

    /// Backup codes for recovery
    pub backup_codes: Vec<String>,

    /// Setup instructions
    pub instructions: String,
}

/// MFA verification request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct VerifyMfaRequest {
    /// MFA code from authenticator app or SMS
    #[validate(length(min = 6, max = 8))]
    pub code: String,

    /// MFA token from login process
    pub mfa_token: Option<String>,

    /// Whether to trust this device
    #[serde(default)]
    pub trust_device: bool,
}

/// MFA verification response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VerifyMfaResponse {
    /// Whether verification was successful
    pub success: bool,

    /// Access token if verification successful
    pub access_token: Option<String>,

    /// Refresh token if verification successful
    pub refresh_token: Option<String>,

    /// Token expiration in seconds
    pub expires_in: Option<u64>,

    /// Session ID
    pub session_id: Option<Uuid>,
}

/// Backup codes response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BackupCodesResponse {
    /// List of backup codes
    pub codes: Vec<String>,

    /// Number of codes remaining
    pub remaining_count: u32,
}

/// Verify backup code request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct VerifyBackupCodeRequest {
    /// Backup code
    #[validate(length(min = 8, max = 12))]
    pub code: String,

    /// MFA token from login process
    pub mfa_token: Option<String>,
}

// ============================================================================
// SESSION DTOs
// ============================================================================

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SessionInfo {
    /// Session ID
    pub id: Uuid,

    /// Device information
    pub device_info: Option<String>,

    /// IP address
    pub ip_address: Option<String>,

    /// User agent
    pub user_agent: Option<String>,

    /// Session creation time
    pub created_at: DateTime<Utc>,

    /// Last activity time
    pub last_accessed_at: DateTime<Utc>,

    /// Session expiration time
    pub expires_at: DateTime<Utc>,

    /// Whether this is the current session
    pub is_current: bool,

    /// Geographic location
    pub location: Option<SessionLocation>,
}

/// Session location information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SessionLocation {
    pub country: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
}

/// Sessions list response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SessionsResponse {
    /// List of active sessions
    pub sessions: Vec<SessionInfo>,

    /// Total number of sessions
    pub total_count: u32,
}

/// Terminate session request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct TerminateSessionRequest {
    /// Session ID to terminate
    pub session_id: Uuid,
}

// ============================================================================
// USER DTOs
// ============================================================================

/// User profile information
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserProfile {
    /// User ID
    pub id: Uuid,

    /// User email
    pub email: String,

    /// User full name
    pub name: String,

    /// Account status
    pub status: String,

    /// Whether email is verified
    pub email_verified: bool,

    /// Whether MFA is enabled
    pub mfa_enabled: bool,

    /// Account creation time
    pub created_at: DateTime<Utc>,

    /// Last login time
    pub last_login_at: Option<DateTime<Utc>>,

    /// User roles
    pub roles: Vec<String>,

    /// User preferences
    pub preferences: Option<UserPreferences>,
}

/// User preferences
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserPreferences {
    /// Language preference
    pub language: Option<String>,

    /// Timezone preference
    pub timezone: Option<String>,

    /// Email notifications enabled
    pub email_notifications: bool,

    /// SMS notifications enabled
    pub sms_notifications: bool,

    /// Marketing emails enabled
    pub marketing_emails: bool,
}

/// Update profile request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct UpdateProfileRequest {
    /// Updated name
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,

    /// Updated preferences
    pub preferences: Option<UserPreferences>,
}

/// Change password request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct ChangePasswordRequest {
    /// Current password
    #[validate(length(min = 1))]
    pub current_password: String,

    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

// ============================================================================
// ADMIN DTOs
// ============================================================================

/// Create user request (admin)
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct CreateUserRequest {
    /// User email
    #[validate(email, length(max = 320))]
    pub email: String,

    /// User name
    #[validate(length(min = 1, max = 255))]
    pub name: String,

    /// Initial password (optional, will be generated if not provided)
    #[validate(length(min = 8, max = 128))]
    pub password: Option<String>,

    /// User roles
    pub roles: Vec<String>,

    /// Whether to send welcome email
    #[serde(default = "default_true")]
    pub send_welcome_email: bool,

    /// Whether email is pre-verified
    #[serde(default)]
    pub email_verified: bool,
}

/// Update user request (admin)
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct UpdateUserRequest {
    /// Updated name
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,

    /// Updated email
    #[validate(email, length(max = 320))]
    pub email: Option<String>,

    /// Updated status
    pub status: Option<String>,

    /// Updated roles
    pub roles: Option<Vec<String>>,
}

/// User list response (admin)
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserListResponse {
    /// List of users
    pub users: Vec<UserProfile>,

    /// Total number of users
    pub total_count: u64,

    /// Current page
    pub page: u32,

    /// Page size
    pub page_size: u32,

    /// Total pages
    pub total_pages: u32,
}

/// Assign role request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct AssignRoleRequest {
    /// User ID
    pub user_id: Uuid,

    /// Role name
    #[validate(length(min = 1, max = 100))]
    pub role: String,
}

/// Remove role request
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct RemoveRoleRequest {
    /// User ID
    pub user_id: Uuid,

    /// Role name
    #[validate(length(min = 1, max = 100))]
    pub role: String,
}

// ============================================================================
// SYSTEM DTOs
// ============================================================================

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Service status
    pub status: String,

    /// Service version
    pub version: String,

    /// Timestamp
    pub timestamp: DateTime<Utc>,

    /// Health check details
    pub checks: Vec<HealthCheck>,
}

/// Individual health check
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthCheck {
    /// Component name
    pub name: String,

    /// Health status
    pub status: String,

    /// Check duration in milliseconds
    pub duration_ms: u64,

    /// Additional details
    pub details: Option<String>,
}

/// Metrics response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetricsResponse {
    /// Active sessions count
    pub active_sessions: u64,

    /// Requests per minute
    pub requests_per_minute: u64,

    /// Average response time in milliseconds
    pub average_response_time_ms: f64,

    /// Error rate percentage
    pub error_rate: f64,

    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Version response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VersionResponse {
    /// Service version
    pub version: String,

    /// Build timestamp
    pub build_time: String,

    /// Git commit hash
    pub commit_hash: Option<String>,

    /// Build environment
    pub environment: String,
}

// ============================================================================
// PAGINATION DTOs
// ============================================================================

/// Pagination parameters
#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct PaginationParams {
    /// Page number (1-based)
    #[validate(range(min = 1))]
    #[serde(default = "default_page")]
    pub page: u32,

    /// Number of items per page
    #[validate(range(min = 1, max = 100))]
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

// ============================================================================
// VALIDATION FUNCTIONS
// ============================================================================

fn validate_terms_accepted(terms: &bool) -> Result<(), validator::ValidationError> {
    if *terms {
        Ok(())
    } else {
        Err(validator::ValidationError::new("terms_not_accepted"))
    }
}

fn validate_mfa_method(method: &str) -> Result<(), validator::ValidationError> {
    match method {
        "totp" | "sms" | "email" => Ok(()),
        _ => Err(validator::ValidationError::new("invalid_mfa_method")),
    }
}

// ============================================================================
// DEFAULT FUNCTIONS
// ============================================================================

fn default_true() -> bool {
    true
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    20
}
