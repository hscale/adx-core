//! Token repository trait definition
//!
//! Provides data access operations for token management, blacklisting, and lifecycle operations.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use super::{BlacklistedToken, ResetToken, VerificationToken, VerificationTokenType, BaseRepository};

/// Repository error for token operations
#[derive(Debug, thiserror::Error)]
pub enum TokenRepositoryError {
    #[error("Token not found: {token_id}")]
    TokenNotFound { token_id: String },

    #[error("Token expired: {token_id}")]
    TokenExpired { token_id: String },

    #[error("Token already used: {token_id}")]
    TokenAlreadyUsed { token_id: String },

    #[error("Database error: {0}")]
    Database(String),

    #[error("Redis error: {0}")]
    Redis(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Token repository trait for token lifecycle management
#[async_trait]
pub trait TokenRepository: BaseRepository<Error = TokenRepositoryError> + Send + Sync {
    /// Blacklist a JWT token
    async fn blacklist_token(&self, request: BlacklistTokenRequest) -> Result<(), TokenRepositoryError>;

    /// Check if token is blacklisted
    async fn is_blacklisted(&self, jti: Uuid) -> Result<bool, TokenRepositoryError>;

    /// Check if token hash is blacklisted
    async fn is_token_hash_blacklisted(&self, token_hash: &str) -> Result<bool, TokenRepositoryError>;

    /// Cleanup expired blacklisted tokens
    async fn cleanup_expired_tokens(&self) -> Result<i64, TokenRepositoryError>;

    /// Get blacklisted tokens count
    async fn get_blacklisted_count(&self, tenant_id: TenantId) -> Result<i64, TokenRepositoryError>;

    /// Store password reset token
    async fn store_reset_token(&self, request: CreateResetTokenRequest) -> Result<ResetToken, TokenRepositoryError>;

    /// Get password reset token
    async fn get_reset_token(&self, token_hash: &str) -> Result<Option<ResetToken>, TokenRepositoryError>;

    /// Validate reset token and return user info
    async fn validate_reset_token(&self, token_hash: &str) -> Result<Option<TokenValidationResult>, TokenRepositoryError>;

    /// Mark reset token as used
    async fn mark_reset_token_used(&self, token_hash: &str, used_by: Option<UserId>) -> Result<(), TokenRepositoryError>;

    /// Cleanup expired reset tokens
    async fn cleanup_expired_reset_tokens(&self) -> Result<i64, TokenRepositoryError>;

    /// Store email verification token
    async fn store_verification_token(&self, request: CreateVerificationTokenRequest) -> Result<VerificationToken, TokenRepositoryError>;

    /// Get verification token
    async fn get_verification_token(&self, token_hash: &str) -> Result<Option<VerificationToken>, TokenRepositoryError>;

    /// Validate verification token
    async fn validate_verification_token(&self, token_hash: &str, token_type: VerificationTokenType) -> Result<Option<TokenValidationResult>, TokenRepositoryError>;

    /// Remove verification token (mark as used)
    async fn remove_verification_token(&self, token_hash: &str) -> Result<(), TokenRepositoryError>;

    /// Cleanup expired verification tokens
    async fn cleanup_expired_verification_tokens(&self) -> Result<i64, TokenRepositoryError>;

    /// Get active reset tokens for user
    async fn get_user_reset_tokens(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<ResetToken>, TokenRepositoryError>;

    /// Get active verification tokens for user
    async fn get_user_verification_tokens(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<VerificationToken>, TokenRepositoryError>;

    /// Revoke all tokens for user
    async fn revoke_user_tokens(&self, user_id: UserId, tenant_id: TenantId, reason: Option<String>) -> Result<i64, TokenRepositoryError>;

    /// Revoke all reset tokens for user
    async fn revoke_user_reset_tokens(&self, user_id: UserId, tenant_id: TenantId) -> Result<i64, TokenRepositoryError>;

    /// Revoke all verification tokens for user
    async fn revoke_user_verification_tokens(&self, user_id: UserId, tenant_id: TenantId) -> Result<i64, TokenRepositoryError>;

    /// Store refresh token metadata
    async fn store_refresh_token(&self, request: CreateRefreshTokenRequest) -> Result<RefreshTokenMetadata, TokenRepositoryError>;

    /// Get refresh token metadata
    async fn get_refresh_token(&self, token_hash: &str) -> Result<Option<RefreshTokenMetadata>, TokenRepositoryError>;

    /// Invalidate refresh token
    async fn invalidate_refresh_token(&self, token_hash: &str) -> Result<(), TokenRepositoryError>;

    /// Cleanup expired refresh tokens
    async fn cleanup_expired_refresh_tokens(&self) -> Result<i64, TokenRepositoryError>;

    /// Get token usage statistics
    async fn get_token_statistics(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<TokenStatistics, TokenRepositoryError>;

    /// Get security token events
    async fn get_token_security_events(&self, tenant_id: TenantId, from_date: DateTime<Utc>) -> Result<Vec<TokenSecurityEvent>, TokenRepositoryError>;

    /// Record token security event
    async fn record_token_security_event(&self, event: CreateTokenSecurityEventRequest) -> Result<(), TokenRepositoryError>;

    /// Get suspicious token activity
    async fn get_suspicious_token_activity(&self, tenant_id: TenantId, hours_back: i32) -> Result<Vec<SuspiciousTokenActivity>, TokenRepositoryError>;

    /// Batch blacklist tokens
    async fn batch_blacklist_tokens(&self, requests: Vec<BlacklistTokenRequest>) -> Result<i64, TokenRepositoryError>;

    /// Get token blacklist summary
    async fn get_blacklist_summary(&self, tenant_id: TenantId) -> Result<BlacklistSummary, TokenRepositoryError>;

    /// Export token audit data
    async fn export_token_audit(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<TokenAuditExport, TokenRepositoryError>;

    /// Get token rotation recommendations
    async fn get_rotation_recommendations(&self, tenant_id: TenantId) -> Result<Vec<TokenRotationRecommendation>, TokenRepositoryError>;
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to blacklist a token
#[derive(Debug, Clone)]
pub struct BlacklistTokenRequest {
    pub jti: Uuid,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub reason: Option<String>,
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
}

/// Request to create a password reset token
#[derive(Debug, Clone)]
pub struct CreateResetTokenRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub created_by: Option<UserId>,
}

/// Request to create a verification token
#[derive(Debug, Clone)]
pub struct CreateVerificationTokenRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub token_type: VerificationTokenType,
    pub expires_at: DateTime<Utc>,
    pub created_by: Option<UserId>,
}

/// Request to create refresh token metadata
#[derive(Debug, Clone)]
pub struct CreateRefreshTokenRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
}

/// Token validation result
#[derive(Debug, Clone)]
pub struct TokenValidationResult {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub is_valid: bool,
    pub is_expired: bool,
    pub is_used: bool,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// Refresh token metadata
#[derive(Debug, Clone)]
pub struct RefreshTokenMetadata {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub is_active: bool,
}

/// Token statistics
#[derive(Debug, Clone)]
pub struct TokenStatistics {
    pub tenant_id: TenantId,
    pub total_issued: i64,
    pub total_blacklisted: i64,
    pub active_tokens: i64,
    pub expired_tokens: i64,
    pub reset_tokens_issued: i64,
    pub verification_tokens_issued: i64,
    pub refresh_tokens_active: i64,
    pub average_token_lifetime_hours: f64,
    pub token_types_breakdown: std::collections::HashMap<String, i64>,
}

/// Token security event
#[derive(Debug, Clone)]
pub struct TokenSecurityEvent {
    pub id: Uuid,
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
    pub event_type: TokenSecurityEventType,
    pub severity: TokenSecuritySeverity,
    pub description: String,
    pub token_jti: Option<Uuid>,
    pub token_hash: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Token security event type
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum TokenSecurityEventType {
    TokenBlacklisted,
    ExpiredTokenUsed,
    InvalidTokenAccess,
    TokenReplay,
    SuspiciousTokenActivity,
    MassTokenRevocation,
    TokenLeakDetected,
    UnauthorizedTokenAccess,
}

/// Token security severity
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum TokenSecuritySeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Request to create token security event
#[derive(Debug, Clone)]
pub struct CreateTokenSecurityEventRequest {
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
    pub event_type: TokenSecurityEventType,
    pub severity: TokenSecuritySeverity,
    pub description: String,
    pub token_jti: Option<Uuid>,
    pub token_hash: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

/// Suspicious token activity
#[derive(Debug, Clone)]
pub struct SuspiciousTokenActivity {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub activity_type: SuspiciousActivityType,
    pub description: String,
    pub occurrence_count: i64,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub risk_score: f64,
    pub indicators: Vec<String>,
}

/// Suspicious activity type
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SuspiciousActivityType {
    HighTokenUsage,
    RapidTokenRotation,
    UnusualTokenLifetime,
    MultipleResetRequests,
    TokenFromUnknownLocation,
    ConcurrentTokenUsage,
    ExpiredTokenAttempts,
}

/// Token blacklist summary
#[derive(Debug, Clone)]
pub struct BlacklistSummary {
    pub tenant_id: TenantId,
    pub total_blacklisted: i64,
    pub blacklisted_today: i64,
    pub blacklisted_this_week: i64,
    pub most_common_reasons: Vec<BlacklistReason>,
    pub users_with_blacklisted_tokens: i64,
}

/// Blacklist reason statistics
#[derive(Debug, Clone)]
pub struct BlacklistReason {
    pub reason: String,
    pub count: i64,
    pub percentage: f64,
}

/// Token audit export
#[derive(Debug, Clone)]
pub struct TokenAuditExport {
    pub export_id: Uuid,
    pub tenant_id: TenantId,
    pub from_date: DateTime<Utc>,
    pub to_date: DateTime<Utc>,
    pub total_records: i64,
    pub file_path: String,
    pub file_size_bytes: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Token rotation recommendation
#[derive(Debug, Clone)]
pub struct TokenRotationRecommendation {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub recommendation_type: RotationRecommendationType,
    pub priority: RotationPriority,
    pub reason: String,
    pub current_token_age_days: i64,
    pub security_score: f64,
    pub recommended_action: String,
}

/// Token rotation recommendation type
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum RotationRecommendationType {
    ImmediateRotation,
    ScheduledRotation,
    SecurityRotation,
    PolicyRotation,
}

/// Rotation priority
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum RotationPriority {
    Low,
    Medium,
    High,
    Critical,
}
