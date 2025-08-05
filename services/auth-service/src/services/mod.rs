//! Authentication Service Layer
//!
//! This module contains the business logic services for authentication, authorization,
//! and security operations. Services orchestrate repository operations, handle business
//! rules, and provide clean interfaces for the API layer.

use std::sync::Arc;

use crate::repositories::RepositoryFactory;
use adx_shared::types::{TenantId, UserId};

// Re-export all service implementations
pub use audit_service::*;
pub use authentication_service::*;
pub use authorization_service::*;
pub use mfa_service::*;
pub use permission_service::*;
pub use role_service::*;
pub use session_service::*;
pub use token_service::*;
pub use user_service::*;

mod audit_service;
mod authentication_service;
mod authorization_service;
mod mfa_service;
mod permission_service;
mod role_service;
mod session_service;
mod token_service;
mod user_service;

// ============================================================================
// SERVICE FACTORY AND DEPENDENCY INJECTION
// ============================================================================

/// Service factory that provides access to all authentication services
#[derive(Clone)]
pub struct ServiceFactory {
    repositories: Arc<RepositoryFactory>,
    config: Arc<ServiceConfig>,
}

impl ServiceFactory {
    /// Create new service factory with repositories and configuration
    pub fn new(repositories: Arc<RepositoryFactory>, config: ServiceConfig) -> Self {
        Self {
            repositories,
            config: Arc::new(config),
        }
    }

    /// Get authentication service
    pub fn authentication_service(&self) -> AuthenticationService {
        AuthenticationService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get authorization service
    pub fn authorization_service(&self) -> AuthorizationService {
        AuthorizationService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get session service
    pub fn session_service(&self) -> SessionService {
        SessionService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get token service
    pub fn token_service(&self) -> TokenService {
        TokenService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get MFA service
    pub fn mfa_service(&self) -> MfaService {
        MfaService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get audit service
    pub fn audit_service(&self) -> AuditService {
        AuditService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get user service
    pub fn user_service(&self) -> UserService {
        UserService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get role service
    pub fn role_service(&self) -> RoleService {
        RoleService::new(self.repositories.clone(), self.config.clone())
    }

    /// Get permission service
    pub fn permission_service(&self) -> PermissionService {
        PermissionService::new(self.repositories.clone(), self.config.clone())
    }
}

// ============================================================================
// SERVICE CONFIGURATION
// ============================================================================

/// Configuration for all authentication services
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// JWT configuration
    pub jwt: JwtConfig,

    /// Session configuration
    pub session: SessionConfig,

    /// Password policy configuration
    pub password: PasswordConfig,

    /// MFA configuration
    pub mfa: MfaConfig,

    /// Rate limiting configuration
    pub rate_limiting: RateLimitingConfig,

    /// Security configuration
    pub security: SecurityConfig,

    /// Cache configuration
    pub cache: CacheConfig,

    /// External integrations
    pub external: ExternalConfig,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            jwt: JwtConfig::default(),
            session: SessionConfig::default(),
            password: PasswordConfig::default(),
            mfa: MfaConfig::default(),
            rate_limiting: RateLimitingConfig::default(),
            security: SecurityConfig::default(),
            cache: CacheConfig::default(),
            external: ExternalConfig::default(),
        }
    }
}

/// JWT token configuration
#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiry_minutes: u32,
    pub refresh_token_expiry_days: u32,
    pub algorithm: String,
    pub issuer: String,
    pub audience: String,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: "your-secret-key".to_string(), // Should be from environment
            access_token_expiry_minutes: 15,
            refresh_token_expiry_days: 30,
            algorithm: "HS256".to_string(),
            issuer: "adx-core".to_string(),
            audience: "adx-core-users".to_string(),
        }
    }
}

/// Session management configuration
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub max_sessions_per_user: u32,
    pub session_timeout_minutes: u32,
    pub extend_session_on_activity: bool,
    pub force_logout_on_password_change: bool,
    pub track_device_fingerprints: bool,
    pub enable_concurrent_session_detection: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_sessions_per_user: 5,
            session_timeout_minutes: 60,
            extend_session_on_activity: true,
            force_logout_on_password_change: true,
            track_device_fingerprints: true,
            enable_concurrent_session_detection: true,
        }
    }
}

/// Password policy configuration
#[derive(Debug, Clone)]
pub struct PasswordConfig {
    pub min_length: u32,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special_chars: bool,
    pub password_history_count: u32,
    pub password_expiry_days: Option<u32>,
    pub lockout_attempts: u32,
    pub lockout_duration_minutes: u32,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        Self {
            min_length: 8,
            require_uppercase: true,
            require_lowercase: true,
            require_numbers: true,
            require_special_chars: true,
            password_history_count: 5,
            password_expiry_days: Some(90),
            lockout_attempts: 5,
            lockout_duration_minutes: 30,
        }
    }
}

/// Multi-factor authentication configuration
#[derive(Debug, Clone)]
pub struct MfaConfig {
    pub enforce_for_admins: bool,
    pub enforce_for_all_users: bool,
    pub totp_issuer: String,
    pub backup_codes_count: u32,
    pub allow_trusted_devices: bool,
    pub trusted_device_expiry_days: u32,
    pub sms_provider: Option<String>,
    pub email_provider: Option<String>,
}

impl Default for MfaConfig {
    fn default() -> Self {
        Self {
            enforce_for_admins: true,
            enforce_for_all_users: false,
            totp_issuer: "ADX Core".to_string(),
            backup_codes_count: 10,
            allow_trusted_devices: true,
            trusted_device_expiry_days: 30,
            sms_provider: None,
            email_provider: None,
        }
    }
}

/// Rate limiting configuration
#[derive(Debug, Clone)]
pub struct RateLimitingConfig {
    pub login_attempts_per_minute: u32,
    pub password_reset_attempts_per_hour: u32,
    pub mfa_attempts_per_minute: u32,
    pub api_calls_per_minute: u32,
    pub ip_whitelist: Vec<String>,
    pub enable_progressive_delays: bool,
}

impl Default for RateLimitingConfig {
    fn default() -> Self {
        Self {
            login_attempts_per_minute: 5,
            password_reset_attempts_per_hour: 3,
            mfa_attempts_per_minute: 10,
            api_calls_per_minute: 1000,
            ip_whitelist: vec![],
            enable_progressive_delays: true,
        }
    }
}

/// Security configuration
#[derive(Debug, Clone)]
pub struct SecurityConfig {
    pub enable_audit_logging: bool,
    pub enable_anomaly_detection: bool,
    pub enable_device_tracking: bool,
    pub enable_geo_blocking: bool,
    pub blocked_countries: Vec<String>,
    pub enable_bot_detection: bool,
    pub security_headers: bool,
    pub csrf_protection: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            enable_audit_logging: true,
            enable_anomaly_detection: true,
            enable_device_tracking: true,
            enable_geo_blocking: false,
            blocked_countries: vec![],
            enable_bot_detection: true,
            security_headers: true,
            csrf_protection: true,
        }
    }
}

/// Cache configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub enable_permission_cache: bool,
    pub permission_cache_ttl_minutes: u32,
    pub enable_user_cache: bool,
    pub user_cache_ttl_minutes: u32,
    pub enable_session_cache: bool,
    pub session_cache_ttl_minutes: u32,
    pub redis_prefix: String,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enable_permission_cache: true,
            permission_cache_ttl_minutes: 5,
            enable_user_cache: true,
            user_cache_ttl_minutes: 10,
            enable_session_cache: true,
            session_cache_ttl_minutes: 15,
            redis_prefix: "auth:".to_string(),
        }
    }
}

/// External integrations configuration
#[derive(Debug, Clone)]
pub struct ExternalConfig {
    pub email_service_url: Option<String>,
    pub sms_service_url: Option<String>,
    pub geolocation_service_url: Option<String>,
    pub notification_service_url: Option<String>,
    pub temporal_namespace: String,
    pub temporal_task_queue: String,
}

impl Default for ExternalConfig {
    fn default() -> Self {
        Self {
            email_service_url: None,
            sms_service_url: None,
            geolocation_service_url: None,
            notification_service_url: None,
            temporal_namespace: "default".to_string(),
            temporal_task_queue: "auth-service".to_string(),
        }
    }
}

// ============================================================================
// COMMON SERVICE TYPES AND TRAITS
// ============================================================================

/// Service result type with standardized error handling
pub type ServiceResult<T> = Result<T, ServiceError>;

/// Common service error type
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Authentication failed: {message}")]
    AuthenticationFailed { message: String },

    #[error("Authorization denied: {message}")]
    AuthorizationDenied { message: String },

    #[error("Validation error: {message}")]
    ValidationError { message: String },

    #[error("Rate limit exceeded: {message}")]
    RateLimitExceeded { message: String },

    #[error("MFA required")]
    MfaRequired,

    #[error("MFA verification failed")]
    MfaVerificationFailed,

    #[error("Account locked: {reason}")]
    AccountLocked { reason: String },

    #[error("Account suspended: {reason}")]
    AccountSuspended { reason: String },

    #[error("Token expired")]
    TokenExpired,

    #[error("Token invalid")]
    TokenInvalid,

    #[error("Session not found")]
    SessionNotFound,

    #[error("Session expired")]
    SessionExpired,

    #[error("User not found")]
    UserNotFound,

    #[error("Email already exists")]
    EmailAlreadyExists,

    #[error("Username already exists")]
    UsernameAlreadyExists,

    #[error("Password does not meet policy requirements")]
    PasswordPolicyViolation,

    #[error("Permission denied: {permission}")]
    PermissionDenied { permission: String },

    #[error("Role not found: {role}")]
    RoleNotFound { role: String },

    #[error("Tenant access denied")]
    TenantAccessDenied,

    #[error("External service error: {service}")]
    ExternalServiceError { service: String },

    #[error("Configuration error: {message}")]
    ConfigurationError { message: String },

    #[error("Database error: {message}")]
    DatabaseError { message: String },

    #[error("Cache error: {message}")]
    CacheError { message: String },

    #[error("Internal error: {message}")]
    InternalError { message: String },
}

impl ServiceError {
    /// Get HTTP status code for this error
    pub fn status_code(&self) -> u16 {
        match self {
            ServiceError::AuthenticationFailed { .. } => 401,
            ServiceError::AuthorizationDenied { .. } => 403,
            ServiceError::ValidationError { .. } => 400,
            ServiceError::RateLimitExceeded { .. } => 429,
            ServiceError::MfaRequired => 401,
            ServiceError::MfaVerificationFailed => 401,
            ServiceError::AccountLocked { .. } => 423,
            ServiceError::AccountSuspended { .. } => 403,
            ServiceError::TokenExpired => 401,
            ServiceError::TokenInvalid => 401,
            ServiceError::SessionNotFound => 401,
            ServiceError::SessionExpired => 401,
            ServiceError::UserNotFound => 404,
            ServiceError::EmailAlreadyExists => 409,
            ServiceError::UsernameAlreadyExists => 409,
            ServiceError::PasswordPolicyViolation => 400,
            ServiceError::PermissionDenied { .. } => 403,
            ServiceError::RoleNotFound { .. } => 404,
            ServiceError::TenantAccessDenied => 403,
            ServiceError::ExternalServiceError { .. } => 502,
            ServiceError::ConfigurationError { .. } => 500,
            ServiceError::DatabaseError { .. } => 500,
            ServiceError::CacheError { .. } => 500,
            ServiceError::InternalError { .. } => 500,
        }
    }

    /// Check if error is retriable
    pub fn is_retriable(&self) -> bool {
        matches!(
            self,
            ServiceError::ExternalServiceError { .. }
                | ServiceError::DatabaseError { .. }
                | ServiceError::CacheError { .. }
                | ServiceError::InternalError { .. }
        )
    }
}

/// Request context for service operations
#[derive(Debug, Clone)]
pub struct ServiceContext {
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
    pub session_id: Option<uuid::Uuid>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub correlation_id: uuid::Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl ServiceContext {
    /// Create new service context
    pub fn new(tenant_id: TenantId) -> Self {
        Self {
            tenant_id,
            user_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            correlation_id: uuid::Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
        }
    }

    /// Create context with authenticated user
    pub fn with_user(tenant_id: TenantId, user_id: UserId, session_id: Option<uuid::Uuid>) -> Self {
        Self {
            tenant_id,
            user_id: Some(user_id),
            session_id,
            ip_address: None,
            user_agent: None,
            correlation_id: uuid::Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
        }
    }

    /// Add request metadata
    pub fn with_request_info(
        mut self,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Self {
        self.ip_address = ip_address;
        self.user_agent = user_agent;
        self
    }
}
