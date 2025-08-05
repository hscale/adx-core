//! MFA repository trait definition
//!
//! Provides data access operations for multi-factor authentication including TOTP, backup codes,
//! and MFA configuration management.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use super::{MfaConfig, MfaType, BaseRepository};

/// Repository error for MFA operations
#[derive(Debug, thiserror::Error)]
pub enum MfaRepositoryError {
    #[error("MFA config not found for user: {user_id}")]
    ConfigNotFound { user_id: UserId },

    #[error("Backup code not found or already used")]
    BackupCodeNotFound,

    #[error("MFA attempt limit exceeded")]
    AttemptLimitExceeded,

    #[error("Database error: {0}")]
    Database(String),

    #[error("Redis error: {0}")]
    Redis(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Encryption error: {0}")]
    Encryption(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// MFA repository trait for multi-factor authentication operations
#[async_trait]
pub trait MfaRepository: BaseRepository<Error = MfaRepositoryError> + Send + Sync {
    /// Save MFA configuration for user
    async fn save_mfa_config(&self, config: CreateMfaConfigRequest) -> Result<MfaConfig, MfaRepositoryError>;

    /// Get MFA configuration for user
    async fn get_mfa_config(&self, user_id: UserId, tenant_id: TenantId) -> Result<Option<MfaConfig>, MfaRepositoryError>;

    /// Update MFA configuration
    async fn update_mfa_config(&self, user_id: UserId, tenant_id: TenantId, updates: UpdateMfaConfigRequest) -> Result<MfaConfig, MfaRepositoryError>;

    /// Delete MFA configuration (disable MFA)
    async fn delete_mfa_config(&self, user_id: UserId, tenant_id: TenantId) -> Result<(), MfaRepositoryError>;

    /// Store backup codes for user
    async fn store_backup_codes(&self, user_id: UserId, tenant_id: TenantId, codes: Vec<String>) -> Result<(), MfaRepositoryError>;

    /// Get unused backup codes for user
    async fn get_backup_codes(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<BackupCode>, MfaRepositoryError>;

    /// Mark backup code as used
    async fn mark_backup_code_used(&self, user_id: UserId, tenant_id: TenantId, code_hash: &str) -> Result<bool, MfaRepositoryError>;

    /// Get remaining backup codes count
    async fn get_backup_codes_count(&self, user_id: UserId, tenant_id: TenantId) -> Result<i32, MfaRepositoryError>;

    /// Store MFA attempt (for rate limiting and security)
    async fn store_mfa_attempt(&self, attempt: CreateMfaAttemptRequest) -> Result<MfaAttempt, MfaRepositoryError>;

    /// Get recent MFA attempts for user
    async fn get_recent_attempts(&self, user_id: UserId, tenant_id: TenantId, minutes: i32) -> Result<Vec<MfaAttempt>, MfaRepositoryError>;

    /// Cleanup old MFA attempts
    async fn cleanup_old_attempts(&self, older_than: DateTime<Utc>) -> Result<i64, MfaRepositoryError>;

    /// Check if user can attempt MFA (rate limiting)
    async fn can_attempt_mfa(&self, user_id: UserId, tenant_id: TenantId) -> Result<bool, MfaRepositoryError>;

    /// Get MFA statistics for tenant
    async fn get_mfa_statistics(&self, tenant_id: TenantId) -> Result<MfaStatistics, MfaRepositoryError>;

    /// Get users with MFA enabled
    async fn get_users_with_mfa(&self, tenant_id: TenantId) -> Result<Vec<UserId>, MfaRepositoryError>;

    /// Get users without MFA (for compliance reporting)
    async fn get_users_without_mfa(&self, tenant_id: TenantId) -> Result<Vec<UserId>, MfaRepositoryError>;

    /// Store trusted device
    async fn store_trusted_device(&self, device: CreateTrustedDeviceRequest) -> Result<TrustedDevice, MfaRepositoryError>;

    /// Get trusted devices for user
    async fn get_trusted_devices(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<TrustedDevice>, MfaRepositoryError>;

    /// Check if device is trusted
    async fn is_device_trusted(&self, user_id: UserId, tenant_id: TenantId, device_fingerprint: &str) -> Result<bool, MfaRepositoryError>;

    /// Remove trusted device
    async fn remove_trusted_device(&self, device_id: Uuid, user_id: UserId, tenant_id: TenantId) -> Result<(), MfaRepositoryError>;

    /// Cleanup expired trusted devices
    async fn cleanup_expired_trusted_devices(&self) -> Result<i64, MfaRepositoryError>;

    /// Get MFA recovery codes
    async fn get_recovery_codes(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<RecoveryCode>, MfaRepositoryError>;

    /// Generate and store recovery codes
    async fn generate_recovery_codes(&self, user_id: UserId, tenant_id: TenantId, count: i32) -> Result<Vec<String>, MfaRepositoryError>;

    /// Use recovery code
    async fn use_recovery_code(&self, user_id: UserId, tenant_id: TenantId, code: &str) -> Result<bool, MfaRepositoryError>;

    /// Store MFA setup session
    async fn store_mfa_setup_session(&self, session: CreateMfaSetupSessionRequest) -> Result<MfaSetupSession, MfaRepositoryError>;

    /// Get MFA setup session
    async fn get_mfa_setup_session(&self, session_id: Uuid, user_id: UserId) -> Result<Option<MfaSetupSession>, MfaRepositoryError>;

    /// Complete MFA setup session
    async fn complete_mfa_setup_session(&self, session_id: Uuid, user_id: UserId) -> Result<(), MfaRepositoryError>;

    /// Get MFA compliance report
    async fn get_compliance_report(&self, tenant_id: TenantId) -> Result<MfaComplianceReport, MfaRepositoryError>;

    /// Record MFA bypass event
    async fn record_mfa_bypass(&self, bypass: CreateMfaBypassRequest) -> Result<(), MfaRepositoryError>;

    /// Get MFA bypass events
    async fn get_mfa_bypasses(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<Vec<MfaBypass>, MfaRepositoryError>;

    /// Store emergency access codes
    async fn store_emergency_codes(&self, user_id: UserId, tenant_id: TenantId, codes: Vec<String>) -> Result<(), MfaRepositoryError>;

    /// Use emergency access code
    async fn use_emergency_code(&self, user_id: UserId, tenant_id: TenantId, code: &str) -> Result<bool, MfaRepositoryError>;

    /// Get MFA configuration history
    async fn get_config_history(&self, user_id: UserId, tenant_id: TenantId) -> Result<Vec<MfaConfigHistory>, MfaRepositoryError>;

    /// Batch update MFA settings
    async fn batch_update_mfa_settings(&self, updates: Vec<BatchMfaUpdate>) -> Result<Vec<MfaConfig>, MfaRepositoryError>;
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to create MFA configuration
#[derive(Debug, Clone)]
pub struct CreateMfaConfigRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub secret: String,
    pub backup_codes: Vec<String>,
    pub is_enabled: bool,
    pub created_by: Option<UserId>,
}

/// Request to update MFA configuration
#[derive(Debug, Clone)]
pub struct UpdateMfaConfigRequest {
    pub mfa_type: Option<MfaType>,
    pub secret: Option<String>,
    pub is_enabled: Option<bool>,
    pub updated_by: UserId,
}

/// Backup code entry
#[derive(Debug, Clone)]
pub struct BackupCode {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub code_hash: String,
    pub is_used: bool,
    pub created_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// Request to create MFA attempt record
#[derive(Debug, Clone)]
pub struct CreateMfaAttemptRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub success: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub failure_reason: Option<String>,
    pub device_fingerprint: Option<String>,
}

/// MFA attempt record
#[derive(Debug, Clone)]
pub struct MfaAttempt {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub success: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub failure_reason: Option<String>,
    pub device_fingerprint: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// MFA statistics for tenant
#[derive(Debug, Clone)]
pub struct MfaStatistics {
    pub tenant_id: TenantId,
    pub total_users: i64,
    pub users_with_mfa: i64,
    pub mfa_adoption_rate: f64,
    pub totp_users: i64,
    pub sms_users: i64,
    pub email_users: i64,
    pub successful_attempts_24h: i64,
    pub failed_attempts_24h: i64,
    pub backup_codes_used_24h: i64,
    pub trusted_devices_count: i64,
}

/// Request to create trusted device
#[derive(Debug, Clone)]
pub struct CreateTrustedDeviceRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub device_fingerprint: String,
    pub device_name: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub expires_at: DateTime<Utc>,
}

/// Trusted device record
#[derive(Debug, Clone)]
pub struct TrustedDevice {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub device_fingerprint: String,
    pub device_name: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_active: bool,
}

/// Recovery code entry
#[derive(Debug, Clone)]
pub struct RecoveryCode {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub code_hash: String,
    pub is_used: bool,
    pub created_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// Request to create MFA setup session
#[derive(Debug, Clone)]
pub struct CreateMfaSetupSessionRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub secret: String,
    pub qr_code_data: Option<String>,
    pub expires_at: DateTime<Utc>,
}

/// MFA setup session
#[derive(Debug, Clone)]
pub struct MfaSetupSession {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub mfa_type: MfaType,
    pub secret: String,
    pub qr_code_data: Option<String>,
    pub is_completed: bool,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// MFA compliance report
#[derive(Debug, Clone)]
pub struct MfaComplianceReport {
    pub tenant_id: TenantId,
    pub report_date: DateTime<Utc>,
    pub total_users: i64,
    pub compliant_users: i64,
    pub non_compliant_users: i64,
    pub compliance_percentage: f64,
    pub admin_users_with_mfa: i64,
    pub admin_users_without_mfa: i64,
    pub mfa_methods_breakdown: std::collections::HashMap<String, i64>,
    pub recommendations: Vec<String>,
}

/// Request to create MFA bypass record
#[derive(Debug, Clone)]
pub struct CreateMfaBypassRequest {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub bypass_reason: String,
    pub bypass_type: MfaBypassType,
    pub approved_by: UserId,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// MFA bypass record
#[derive(Debug, Clone)]
pub struct MfaBypass {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub bypass_reason: String,
    pub bypass_type: MfaBypassType,
    pub approved_by: UserId,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub used_at: Option<DateTime<Utc>>,
}

/// MFA bypass type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum MfaBypassType {
    Emergency,
    Administrative,
    Technical,
    Temporary,
}

/// MFA configuration history
#[derive(Debug, Clone)]
pub struct MfaConfigHistory {
    pub id: Uuid,
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub action: MfaConfigAction,
    pub old_config: Option<serde_json::Value>,
    pub new_config: Option<serde_json::Value>,
    pub changed_by: UserId,
    pub change_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// MFA configuration action enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum MfaConfigAction {
    Enabled,
    Disabled,
    SecretChanged,
    MethodChanged,
    BackupCodesGenerated,
    BackupCodeUsed,
    DeviceTrusted,
    DeviceRemoved,
}

/// Batch MFA update request
#[derive(Debug, Clone)]
pub struct BatchMfaUpdate {
    pub user_id: UserId,
    pub tenant_id: TenantId,
    pub updates: UpdateMfaConfigRequest,
}
