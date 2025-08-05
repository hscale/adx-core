//! Repository trait definitions for the authentication service
//!
//! This module defines the repository interfaces that the service layer depends on.
//! These traits provide a clean abstraction over data access operations.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};

// Re-export all repository traits
pub use audit_repository::*;
pub use mfa_repository::*;
pub use permission_repository::*;
pub use role_repository::*;
pub use session_repository::*;
pub use token_repository::*;
pub use user_repository::*;

mod audit_repository;
mod mfa_repository;
mod permission_repository;
mod role_repository;
mod session_repository;
mod token_repository;
mod user_repository;

// ============================================================================
// COMMON TYPES AND TRAITS
// ============================================================================

/// Base repository trait providing common functionality
#[async_trait]
pub trait BaseRepository {
    type Error: std::error::Error + Send + Sync + 'static;
    type Transaction;

    /// Get database connection
    fn get_db(&self) -> &sqlx::PgPool;

    /// Execute operation within a transaction
    async fn with_transaction<F, T>(&self, f: F) -> Result<T, Self::Error>
    where
        F: for<'a> FnOnce(&'a mut Self::Transaction) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, Self::Error>> + Send + 'a>> + Send,
        T: Send;

    /// Check if user has access to tenant
    async fn check_tenant_access(&self, user_id: UserId, tenant_id: TenantId) -> Result<bool, Self::Error>;
}

/// Repository factory for dependency injection
pub struct RepositoryFactory {
    db: sqlx::PgPool,
    redis: redis::Client,
}

impl RepositoryFactory {
    pub fn new(db: sqlx::PgPool, redis: redis::Client) -> Self {
        Self { db, redis }
    }

    pub fn db(&self) -> &sqlx::PgPool {
        &self.db
    }

    pub fn redis(&self) -> &redis::Client {
        &self.redis
    }
}

// ============================================================================
// COMMON DOMAIN MODELS
// ============================================================================

/// User status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_status", rename_all = "snake_case")]
pub enum UserStatus {
    PendingVerification,
    Active,
    Suspended,
    Locked,
    Deactivated,
}

/// User entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub email: String,
    pub password_hash: Option<String>, // None for SSO-only users
    pub name: String,
    pub status: UserStatus,
    pub tenant_id: TenantId,

    // MFA fields
    pub mfa_enabled: bool,
    pub mfa_secret: Option<String>,
    pub mfa_backup_codes: Vec<String>,

    // SSO fields
    pub sso_provider: Option<String>,
    pub sso_external_id: Option<String>,

    // Timestamps
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub email_verified_at: Option<DateTime<Utc>>,

    // Security tracking
    pub failed_login_attempts: i32,
    pub locked_until: Option<DateTime<Utc>>,
    pub password_changed_at: Option<DateTime<Utc>>,
}

/// Session entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_accessed_at: DateTime<Utc>,
    pub is_active: bool,
}

/// Role entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: TenantId,
    pub parent_role_id: Option<Uuid>,
    pub permissions: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Permission entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub resource: String,
    pub action: String,
    pub conditions: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Audit event entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
    pub event_type: String,
    pub resource: String,
    pub action: String,
    pub outcome: AuditOutcome,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Audit outcome enumeration
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_outcome", rename_all = "snake_case")]
pub enum AuditOutcome {
    Success,
    Failure,
    Error,
}

/// MFA configuration entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaConfig {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub secret: String,
    pub backup_codes: Vec<String>,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

/// MFA type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "mfa_type", rename_all = "snake_case")]
pub enum MfaType {
    Totp,
    Sms,
    Email,
}

/// Token blacklist entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistedToken {
    pub jti: Uuid,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub blacklisted_at: DateTime<Utc>,
    pub reason: Option<String>,
}

/// Password reset token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetToken {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// Email verification token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationToken {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub token_hash: String,
    pub token_type: VerificationTokenType,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// Verification token type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "verification_token_type", rename_all = "snake_case")]
pub enum VerificationTokenType {
    EmailVerification,
    PasswordReset,
    AccountActivation,
}

// ============================================================================
// QUERY PARAMETERS AND FILTERS
// ============================================================================

/// User search parameters
#[derive(Debug, Clone, Default)]
pub struct UserSearchParams {
    pub email: Option<String>,
    pub name: Option<String>,
    pub status: Option<UserStatus>,
    pub tenant_id: Option<TenantId>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Audit event search parameters
#[derive(Debug, Clone, Default)]
pub struct AuditSearchParams {
    pub user_id: Option<UserId>,
    pub tenant_id: Option<TenantId>,
    pub event_type: Option<String>,
    pub resource: Option<String>,
    pub action: Option<String>,
    pub outcome: Option<AuditOutcome>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Role search parameters
#[derive(Debug, Clone, Default)]
pub struct RoleSearchParams {
    pub name: Option<String>,
    pub tenant_id: Option<TenantId>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Permission search parameters
#[derive(Debug, Clone, Default)]
pub struct PermissionSearchParams {
    pub name: Option<String>,
    pub resource: Option<String>,
    pub action: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

// ============================================================================
// PAGINATION AND RESULTS
// ============================================================================

/// Paginated result wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total_count: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total_count: i64, page: i64, page_size: i64) -> Self {
        let total_pages = if total_count == 0 {
            0
        } else {
            (total_count + page_size - 1) / page_size
        };

        Self {
            items,
            total_count,
            page,
            page_size,
            total_pages,
        }
    }
}

/// User statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStatistics {
    pub total_users: i64,
    pub active_users: i64,
    pub pending_verification: i64,
    pub suspended_users: i64,
    pub locked_users: i64,
    pub mfa_enabled_users: i64,
    pub sso_users: i64,
    pub last_30_days_logins: i64,
}

/// Security statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityStatistics {
    pub failed_logins_last_hour: i64,
    pub failed_logins_last_24h: i64,
    pub suspicious_activities: i64,
    pub active_sessions: i64,
    pub mfa_bypasses: i64,
    pub password_resets_last_24h: i64,
}
