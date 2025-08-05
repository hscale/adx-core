//! Session repository trait definition
//!
//! Provides data access operations for session management with Redis caching and multi-tenant support.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use super::{Session, BaseRepository};

/// Repository error for session operations
#[derive(Debug, thiserror::Error)]
pub enum SessionRepositoryError {
    #[error("Session not found: {session_id}")]
    SessionNotFound { session_id: Uuid },

    #[error("Session expired: {session_id}")]
    SessionExpired { session_id: Uuid },

    #[error("Database error: {0}")]
    Database(String),

    #[error("Redis error: {0}")]
    Redis(String),

    #[error("Tenant access denied")]
    TenantAccessDenied,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Session limit exceeded for user")]
    SessionLimitExceeded,

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Session repository trait for data access operations
#[async_trait]
pub trait SessionRepository: BaseRepository<Error = SessionRepositoryError> + Send + Sync {
    /// Create a new session
    async fn create(&self, session: CreateSessionRequest) -> Result<Session, SessionRepositoryError>;

    /// Get session by ID with tenant validation
    async fn get_by_id(&self, session_id: Uuid, tenant_id: TenantId) -> Result<Option<Session>, SessionRepositoryError>;

    /// Get session by token hash
    async fn get_by_token(&self, token_hash: &str, tenant_id: TenantId) -> Result<Option<Session>, SessionRepositoryError>;

    /// Update session information
    async fn update(&self, session_id: Uuid, updates: UpdateSessionRequest) -> Result<Session, SessionRepositoryError>;

    /// Delete session (logout)
    async fn delete(&self, session_id: Uuid, tenant_id: TenantId) -> Result<(), SessionRepositoryError>;

    /// Get all active sessions for a user
    async fn get_user_sessions(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Delete all sessions for a user
    async fn delete_user_sessions(&self, user_id: UserId, tenant_id: TenantId) -> Result<i32, SessionRepositoryError>;

    /// Delete specific sessions for a user (keeping some)
    async fn delete_user_sessions_except(&self, user_id: UserId, tenant_id: TenantId, keep_session_ids: Vec<Uuid>) -> Result<i32, SessionRepositoryError>;

    /// Get count of active sessions for a user
    async fn get_active_sessions_count(&self, user_id: UserId, tenant_id: TenantId) -> Result<i32, SessionRepositoryError>;

    /// Cleanup expired sessions
    async fn cleanup_expired_sessions(&self) -> Result<i32, SessionRepositoryError>;

    /// Check if session exists and is active
    async fn exists(&self, session_id: Uuid, tenant_id: TenantId) -> Result<bool, SessionRepositoryError>;

    /// Update last accessed timestamp
    async fn touch_session(&self, session_id: Uuid) -> Result<(), SessionRepositoryError>;

    /// Extend session expiration
    async fn extend_session(&self, session_id: Uuid, new_expiry: DateTime<Utc>) -> Result<(), SessionRepositoryError>;

    /// Get session activity for user
    async fn get_session_activity(&self, user_id: UserId, tenant_id: TenantId, limit: Option<i32>) -> Result<Vec<SessionActivity>, SessionRepositoryError>;

    /// Get sessions by IP address (security monitoring)
    async fn get_sessions_by_ip(&self, ip_address: &str, tenant_id: TenantId, since: DateTime<Utc>) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Get concurrent sessions statistics
    async fn get_concurrent_sessions_stats(&self, tenant_id: TenantId) -> Result<ConcurrentSessionStats, SessionRepositoryError>;

    /// Force expire sessions by criteria
    async fn force_expire_sessions(&self, criteria: SessionExpiryCriteria) -> Result<i32, SessionRepositoryError>;

    /// Get sessions requiring refresh
    async fn get_sessions_requiring_refresh(&self, before: DateTime<Utc>) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Batch update session information
    async fn batch_update_sessions(&self, updates: Vec<BatchSessionUpdate>) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Get session details with user info
    async fn get_session_with_user(&self, session_id: Uuid, tenant_id: TenantId) -> Result<Option<SessionWithUser>, SessionRepositoryError>;

    /// Store session data in cache
    async fn cache_session_data(&self, session_id: Uuid, data: SessionCacheData, ttl_seconds: u64) -> Result<(), SessionRepositoryError>;

    /// Get session data from cache
    async fn get_cached_session_data(&self, session_id: Uuid) -> Result<Option<SessionCacheData>, SessionRepositoryError>;

    /// Remove session data from cache
    async fn remove_cached_session_data(&self, session_id: Uuid) -> Result<(), SessionRepositoryError>;

    /// Get active sessions for tenant
    async fn get_tenant_active_sessions(&self, tenant_id: TenantId) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Get session security events
    async fn get_session_security_events(&self, session_id: Uuid) -> Result<Vec<SessionSecurityEvent>, SessionRepositoryError>;

    /// Record session security event
    async fn record_security_event(&self, event: CreateSecurityEventRequest) -> Result<(), SessionRepositoryError>;

    /// Validate session token
    async fn validate_session_token(&self, token_hash: &str, tenant_id: TenantId) -> Result<Option<SessionValidationResult>, SessionRepositoryError>;

    /// Get sessions by user agent pattern (bot detection)
    async fn get_sessions_by_user_agent_pattern(&self, pattern: &str, tenant_id: TenantId) -> Result<Vec<Session>, SessionRepositoryError>;

    /// Update session security score
    async fn update_session_security_score(&self, session_id: Uuid, score: f64, factors: Vec<String>) -> Result<(), SessionRepositoryError>;
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to create a new session
#[derive(Debug, Clone)]
pub struct CreateSessionRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub device_fingerprint: Option<String>,
    pub location: Option<SessionLocation>,
}

/// Request to update session information
#[derive(Debug, Clone, Default)]
pub struct UpdateSessionRequest {
    pub last_accessed_at: Option<DateTime<Utc>>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub is_active: Option<bool>,
    pub security_score: Option<f64>,
    pub tenant_id: TenantId,
}

/// Session activity record
#[derive(Debug, Clone)]
pub struct SessionActivity {
    pub session_id: Uuid,
    pub user_id: UserId,
    pub activity_type: SessionActivityType,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub details: Option<serde_json::Value>,
}

/// Session activity type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SessionActivityType {
    Login,
    Logout,
    TokenRefresh,
    AccessDenied,
    Timeout,
    ForceLogout,
    SecurityEvent,
}

/// Concurrent sessions statistics
#[derive(Debug, Clone)]
pub struct ConcurrentSessionStats {
    pub tenant_id: TenantId,
    pub active_sessions: i64,
    pub unique_users: i64,
    pub peak_concurrent: i64,
    pub average_session_duration_minutes: f64,
    pub sessions_by_hour: HashMap<i32, i64>,
}

/// Session expiry criteria
#[derive(Debug, Clone)]
pub struct SessionExpiryCriteria {
    pub tenant_id: Option<TenantId>,
    pub user_id: Option<UserId>,
    pub ip_address: Option<String>,
    pub older_than: Option<DateTime<Utc>>,
    pub inactive_since: Option<DateTime<Utc>>,
    pub security_score_below: Option<f64>,
}

/// Batch session update request
#[derive(Debug, Clone)]
pub struct BatchSessionUpdate {
    pub session_id: Uuid,
    pub updates: UpdateSessionRequest,
}

/// Session with user information
#[derive(Debug, Clone)]
pub struct SessionWithUser {
    pub session: Session,
    pub user_email: String,
    pub user_name: String,
    pub user_roles: Vec<String>,
}

/// Session cache data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionCacheData {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Session security event
#[derive(Debug, Clone)]
pub struct SessionSecurityEvent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub event_type: SecurityEventType,
    pub severity: SecurityEventSeverity,
    pub description: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
}

/// Security event type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SecurityEventType {
    SuspiciousLogin,
    MultipleFailedAttempts,
    UnusualLocation,
    DeviceFingerprint,
    BotDetection,
    SessionHijacking,
    TokenTheft,
    RateLimitExceeded,
}

/// Security event severity enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SecurityEventSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Request to create security event
#[derive(Debug, Clone)]
pub struct CreateSecurityEventRequest {
    pub session_id: Uuid,
    pub event_type: SecurityEventType,
    pub severity: SecurityEventSeverity,
    pub description: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

/// Session validation result
#[derive(Debug, Clone)]
pub struct SessionValidationResult {
    pub session: Session,
    pub is_valid: bool,
    pub validation_errors: Vec<String>,
    pub security_score: f64,
    pub requires_refresh: bool,
}

/// Session location information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionLocation {
    pub country: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
}
