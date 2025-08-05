//! User repository trait definition
//!
//! Provides data access operations for user management with multi-tenant support.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use super::{User, UserSearchParams, UserStatistics, PaginatedResult, BaseRepository};

/// Repository error for user operations
#[derive(Debug, thiserror::Error)]
pub enum UserRepositoryError {
    #[error("User not found: {user_id}")]
    UserNotFound { user_id: UserId },

    #[error("Email already exists: {email}")]
    EmailAlreadyExists { email: String },

    #[error("Username already exists: {username}")]
    UsernameAlreadyExists { username: String },

    #[error("Database error: {0}")]
    Database(String),

    #[error("Tenant access denied")]
    TenantAccessDenied,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// User repository trait for data access operations
#[async_trait]
pub trait UserRepository: BaseRepository<Error = UserRepositoryError> + Send + Sync {
    /// Create a new user
    async fn create(&self, user: CreateUserRequest) -> Result<User, UserRepositoryError>;

    /// Get user by ID with tenant validation
    async fn get_by_id(&self, user_id: UserId, tenant_id: TenantId) -> Result<Option<User>, UserRepositoryError>;

    /// Get user by email within tenant
    async fn get_by_email(&self, email: &str, tenant_id: TenantId) -> Result<Option<User>, UserRepositoryError>;

    /// Get user by username within tenant
    async fn get_by_username(&self, username: &str, tenant_id: TenantId) -> Result<Option<User>, UserRepositoryError>;

    /// Update user information
    async fn update(&self, user_id: UserId, updates: UpdateUserRequest) -> Result<User, UserRepositoryError>;

    /// Soft delete user (set status to deactivated)
    async fn delete(&self, user_id: UserId, tenant_id: TenantId) -> Result<(), UserRepositoryError>;

    /// Hard delete user (permanent removal)
    async fn hard_delete(&self, user_id: UserId, tenant_id: TenantId) -> Result<(), UserRepositoryError>;

    /// Check if email exists within tenant
    async fn exists_by_email(&self, email: &str, tenant_id: TenantId) -> Result<bool, UserRepositoryError>;

    /// Check if username exists within tenant
    async fn exists_by_username(&self, username: &str, tenant_id: TenantId) -> Result<bool, UserRepositoryError>;

    /// Search users with filters and pagination
    async fn search_users(&self, params: UserSearchParams) -> Result<PaginatedResult<User>, UserRepositoryError>;

    /// Get user statistics for tenant
    async fn get_user_statistics(&self, tenant_id: TenantId) -> Result<UserStatistics, UserRepositoryError>;

    /// Get user password history
    async fn get_password_history(&self, user_id: UserId, limit: i32) -> Result<Vec<PasswordHistoryEntry>, UserRepositoryError>;

    /// Add password to history
    async fn add_password_history(&self, user_id: UserId, password_hash: &str) -> Result<(), UserRepositoryError>;

    /// Assign role to user
    async fn assign_role(&self, user_id: UserId, role_id: Uuid, tenant_id: TenantId) -> Result<(), UserRepositoryError>;

    /// Remove role from user
    async fn remove_role(&self, user_id: UserId, role_id: Uuid, tenant_id: TenantId) -> Result<(), UserRepositoryError>;

    /// Check if user has specific role
    async fn has_role(&self, user_id: UserId, role_name: &str, tenant_id: TenantId) -> Result<bool, UserRepositoryError>;

    /// Get all roles for user
    async fn get_user_roles(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<String>, UserRepositoryError>;

    /// Get all permissions for user (from roles)
    async fn get_user_permissions(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<String>, UserRepositoryError>;

    /// Check if user has specific permission
    async fn has_permission(&self, user_id: UserId, permission: &str, tenant_id: TenantId) -> Result<bool, UserRepositoryError>;

    /// Update last login timestamp
    async fn update_last_login(&self, user_id: UserId, ip_address: Option<String>) -> Result<(), UserRepositoryError>;

    /// Increment failed login attempts
    async fn increment_failed_attempts(&self, user_id: UserId) -> Result<i32, UserRepositoryError>;

    /// Reset failed login attempts
    async fn reset_failed_attempts(&self, user_id: UserId) -> Result<(), UserRepositoryError>;

    /// Lock user account
    async fn lock_account(&self, user_id: UserId, locked_until: Option<DateTime<Utc>>, reason: Option<String>) -> Result<(), UserRepositoryError>;

    /// Unlock user account
    async fn unlock_account(&self, user_id: UserId) -> Result<(), UserRepositoryError>;

    /// Update user status
    async fn update_status(&self, user_id: UserId, status: super::UserStatus) -> Result<(), UserRepositoryError>;

    /// Verify user email
    async fn verify_email(&self, user_id: UserId) -> Result<(), UserRepositoryError>;

    /// Update user password
    async fn update_password(&self, user_id: UserId, password_hash: &str) -> Result<(), UserRepositoryError>;

    /// Enable/disable MFA for user
    async fn update_mfa_status(&self, user_id: UserId, enabled: bool, secret: Option<String>) -> Result<(), UserRepositoryError>;

    /// Set MFA backup codes
    async fn set_mfa_backup_codes(&self, user_id: UserId, codes: Vec<String>) -> Result<(), UserRepositoryError>;

    /// Use MFA backup code
    async fn use_mfa_backup_code(&self, user_id: UserId, code: &str) -> Result<bool, UserRepositoryError>;

    /// Get users by tenant for bulk operations
    async fn get_users_by_tenant(&self, tenant_id: TenantId, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<User>, UserRepositoryError>;

    /// Batch update users
    async fn batch_update_users(&self, updates: Vec<BatchUserUpdate>) -> Result<Vec<User>, UserRepositoryError>;

    /// Get users pending verification
    async fn get_pending_verification(&self, tenant_id: TenantId, older_than: DateTime<Utc>) -> Result<Vec<User>, UserRepositoryError>;

    /// Get inactive users
    async fn get_inactive_users(&self, tenant_id: TenantId, inactive_since: DateTime<Utc>) -> Result<Vec<User>, UserRepositoryError>;
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to create a new user
#[derive(Debug, Clone)]
pub struct CreateUserRequest {
    pub email: String,
    pub password_hash: Option<String>,
    pub name: String,
    pub tenant_id: TenantId,
    pub sso_provider: Option<String>,
    pub sso_external_id: Option<String>,
    pub status: super::UserStatus,
    pub email_verified: bool,
}

/// Request to update user information
#[derive(Debug, Clone, Default)]
pub struct UpdateUserRequest {
    pub email: Option<String>,
    pub name: Option<String>,
    pub status: Option<super::UserStatus>,
    pub sso_provider: Option<String>,
    pub sso_external_id: Option<String>,
    pub tenant_id: TenantId,
}

/// Password history entry
#[derive(Debug, Clone)]
pub struct PasswordHistoryEntry {
    pub id: Uuid,
    pub user_id: UserId,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

/// Batch user update request
#[derive(Debug, Clone)]
pub struct BatchUserUpdate {
    pub user_id: UserId,
    pub updates: UpdateUserRequest,
}

/// User role assignment
#[derive(Debug, Clone)]
pub struct UserRoleAssignment {
    pub user_id: UserId,
    pub role_id: Uuid,
    pub tenant_id: TenantId,
    pub assigned_at: DateTime<Utc>,
    pub assigned_by: Option<UserId>,
}

/// User activity summary
#[derive(Debug, Clone)]
pub struct UserActivity {
    pub user_id: UserId,
    pub last_login_at: Option<DateTime<Utc>>,
    pub login_count_30d: i64,
    pub failed_attempts_24h: i32,
    pub active_sessions: i32,
}
