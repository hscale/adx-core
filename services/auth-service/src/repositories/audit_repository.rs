//! Audit repository trait definition
//!
//! Provides data access operations for security audit logging and compliance tracking.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use super::{AuditEvent, AuditOutcome, AuditSearchParams, SecurityStatistics, PaginatedResult, BaseRepository};

/// Repository error for audit operations
#[derive(Debug, thiserror::Error)]
pub enum AuditRepositoryError {
    #[error("Audit event not found: {event_id}")]
    EventNotFound { event_id: Uuid },

    #[error("Database error: {0}")]
    Database(String),

    #[error("Tenant access denied")]
    TenantAccessDenied,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Archive error: {0}")]
    Archive(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Audit repository trait for security logging and compliance
#[async_trait]
pub trait AuditRepository: BaseRepository<Error = AuditRepositoryError> + Send + Sync {
    /// Log a security or business event
    async fn log_event(&self, event: CreateAuditEventRequest) -> Result<AuditEvent, AuditRepositoryError>;

    /// Batch log multiple events (for performance)
    async fn batch_log_events(&self, events: Vec<CreateAuditEventRequest>) -> Result<Vec<AuditEvent>, AuditRepositoryError>;

    /// Get audit events with pagination
    async fn get_events(&self, tenant_id: TenantId, limit: i32, offset: i32) -> Result<PaginatedResult<AuditEvent>, AuditRepositoryError>;

    /// Search audit events with filters
    async fn search_events(&self, params: AuditSearchParams) -> Result<PaginatedResult<AuditEvent>, AuditRepositoryError>;

    /// Get audit events for specific user
    async fn get_user_events(&self, user_id: UserId, tenant_id: TenantId, limit: Option<i32>, offset: Option<i32>) -> Result<PaginatedResult<AuditEvent>, AuditRepositoryError>;

    /// Get security statistics for dashboard
    async fn get_security_statistics(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<SecurityStatistics, AuditRepositoryError>;

    /// Get failed login attempts statistics
    async fn get_failed_login_stats(&self, tenant_id: TenantId, time_window: chrono::Duration) -> Result<FailedLoginStats, AuditRepositoryError>;

    /// Get security events by type
    async fn get_events_by_type(&self, tenant_id: TenantId, event_type: &str, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<Vec<AuditEvent>, AuditRepositoryError>;

    /// Get events by IP address for security monitoring
    async fn get_events_by_ip(&self, ip_address: &str, tenant_id: TenantId, from_date: DateTime<Utc>) -> Result<Vec<AuditEvent>, AuditRepositoryError>;

    /// Get authentication timeline for user
    async fn get_auth_timeline(&self, user_id: UserId, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<Vec<AuthTimelineEvent>, AuditRepositoryError>;

    /// Get compliance report data
    async fn get_compliance_report(&self, tenant_id: TenantId, report_type: ComplianceReportType, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<ComplianceReport, AuditRepositoryError>;

    /// Archive old audit events
    async fn archive_events(&self, tenant_id: TenantId, older_than: DateTime<Utc>) -> Result<ArchiveResult, AuditRepositoryError>;

    /// Get event counts by outcome
    async fn get_outcome_statistics(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<HashMap<AuditOutcome, i64>, AuditRepositoryError>;

    /// Get hourly event distribution
    async fn get_hourly_distribution(&self, tenant_id: TenantId, event_type: Option<String>, date: chrono::NaiveDate) -> Result<HashMap<i32, i64>, AuditRepositoryError>;

    /// Get top users by activity
    async fn get_top_users_by_activity(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>, limit: i32) -> Result<Vec<UserActivitySummary>, AuditRepositoryError>;

    /// Get suspicious activity patterns
    async fn get_suspicious_patterns(&self, tenant_id: TenantId, from_date: DateTime<Utc>) -> Result<Vec<SuspiciousPattern>, AuditRepositoryError>;

    /// Get data access audit trail
    async fn get_data_access_trail(&self, tenant_id: TenantId, resource_id: &str, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<Vec<DataAccessEvent>, AuditRepositoryError>;

    /// Get permission changes audit
    async fn get_permission_changes(&self, tenant_id: TenantId, from_date: DateTime<Utc>, to_date: DateTime<Utc>) -> Result<Vec<PermissionChangeEvent>, AuditRepositoryError>;

    /// Get login anomalies
    async fn get_login_anomalies(&self, tenant_id: TenantId, from_date: DateTime<Utc>) -> Result<Vec<LoginAnomaly>, AuditRepositoryError>;

    /// Create audit retention policy
    async fn create_retention_policy(&self, policy: AuditRetentionPolicy) -> Result<(), AuditRepositoryError>;

    /// Get events requiring investigation
    async fn get_events_requiring_investigation(&self, tenant_id: TenantId) -> Result<Vec<AuditEvent>, AuditRepositoryError>;

    /// Mark event as investigated
    async fn mark_event_investigated(&self, event_id: Uuid, investigated_by: UserId, notes: Option<String>) -> Result<(), AuditRepositoryError>;

    /// Get audit trail for specific session
    async fn get_session_audit_trail(&self, session_id: Uuid, tenant_id: TenantId) -> Result<Vec<AuditEvent>, AuditRepositoryError>;

    /// Get regulatory compliance status
    async fn get_compliance_status(&self, tenant_id: TenantId) -> Result<ComplianceStatus, AuditRepositoryError>;

    /// Export audit data for compliance
    async fn export_audit_data(&self, export_request: AuditExportRequest) -> Result<AuditExport, AuditRepositoryError>;

    /// Get real-time security alerts
    async fn get_security_alerts(&self, tenant_id: TenantId, severity_threshold: AlertSeverity) -> Result<Vec<SecurityAlert>, AuditRepositoryError>;
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to create a new audit event
#[derive(Debug, Clone)]
pub struct CreateAuditEventRequest {
    pub tenant_id: TenantId,
    pub user_id: Option<UserId>,
    pub event_type: String,
    pub resource: String,
    pub action: String,
    pub outcome: AuditOutcome,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub session_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
    pub severity: Option<AlertSeverity>,
    pub correlation_id: Option<Uuid>,
}

/// Failed login statistics
#[derive(Debug, Clone)]
pub struct FailedLoginStats {
    pub total_attempts: i64,
    pub unique_users: i64,
    pub unique_ips: i64,
    pub blocked_accounts: i64,
    pub top_failing_ips: Vec<FailingIpStats>,
    pub time_distribution: HashMap<i32, i64>, // hour -> count
}

/// Failing IP statistics
#[derive(Debug, Clone)]
pub struct FailingIpStats {
    pub ip_address: String,
    pub attempt_count: i64,
    pub unique_users: i64,
    pub location: Option<String>,
}

/// Authentication timeline event
#[derive(Debug, Clone)]
pub struct AuthTimelineEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub outcome: AuditOutcome,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub details: Option<serde_json::Value>,
}

/// Compliance report type enumeration
#[derive(Debug, Clone)]
pub enum ComplianceReportType {
    DataAccess,
    AuthenticationHistory,
    PermissionChanges,
    SecurityIncidents,
    UserActivity,
    AdminActions,
}

/// Compliance report
#[derive(Debug, Clone)]
pub struct ComplianceReport {
    pub report_type: ComplianceReportType,
    pub tenant_id: TenantId,
    pub from_date: DateTime<Utc>,
    pub to_date: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
    pub total_events: i64,
    pub summary: serde_json::Value,
    pub events: Vec<AuditEvent>,
}

/// Archive operation result
#[derive(Debug, Clone)]
pub struct ArchiveResult {
    pub events_archived: i64,
    pub archive_location: String,
    pub archive_date: DateTime<Utc>,
    pub retention_period_days: i32,
}

/// User activity summary
#[derive(Debug, Clone)]
pub struct UserActivitySummary {
    pub user_id: UserId,
    pub user_email: String,
    pub total_events: i64,
    pub login_events: i64,
    pub data_access_events: i64,
    pub admin_events: i64,
    pub last_activity: DateTime<Utc>,
    pub risk_score: f64,
}

/// Suspicious activity pattern
#[derive(Debug, Clone)]
pub struct SuspiciousPattern {
    pub pattern_type: SuspiciousPatternType,
    pub description: String,
    pub severity: AlertSeverity,
    pub first_detected: DateTime<Utc>,
    pub event_count: i64,
    pub affected_users: Vec<UserId>,
    pub indicators: Vec<String>,
    pub metadata: serde_json::Value,
}

/// Suspicious pattern type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SuspiciousPatternType {
    UnusualLoginTimes,
    MultipleFailedLogins,
    UnusualLocations,
    MassDataAccess,
    PrivilegeEscalation,
    AccountEnumeration,
    BruteForceAttack,
    DataExfiltration,
}

/// Data access event
#[derive(Debug, Clone)]
pub struct DataAccessEvent {
    pub timestamp: DateTime<Utc>,
    pub user_id: UserId,
    pub resource_id: String,
    pub resource_type: String,
    pub action: String,
    pub outcome: AuditOutcome,
    pub data_classification: Option<String>,
    pub bytes_accessed: Option<i64>,
    pub metadata: Option<serde_json::Value>,
}

/// Permission change event
#[derive(Debug, Clone)]
pub struct PermissionChangeEvent {
    pub timestamp: DateTime<Utc>,
    pub changed_by: UserId,
    pub target_user: UserId,
    pub change_type: PermissionChangeType,
    pub old_permissions: Vec<String>,
    pub new_permissions: Vec<String>,
    pub reason: Option<String>,
}

/// Permission change type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum PermissionChangeType {
    RoleAssigned,
    RoleRemoved,
    PermissionGranted,
    PermissionRevoked,
    RoleModified,
}

/// Login anomaly detection
#[derive(Debug, Clone)]
pub struct LoginAnomaly {
    pub user_id: UserId,
    pub anomaly_type: LoginAnomalyType,
    pub severity: AlertSeverity,
    pub detection_time: DateTime<Utc>,
    pub confidence_score: f64,
    pub details: serde_json::Value,
    pub baseline_comparison: Option<serde_json::Value>,
}

/// Login anomaly type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum LoginAnomalyType {
    UnusualTimeOfDay,
    NewLocation,
    NewDevice,
    VelocityAnomaly,
    FrequencyAnomaly,
    GeographicalImpossibility,
}

/// Audit retention policy
#[derive(Debug, Clone)]
pub struct AuditRetentionPolicy {
    pub tenant_id: TenantId,
    pub event_type: Option<String>,
    pub retention_days: i32,
    pub archive_after_days: Option<i32>,
    pub auto_delete_after_days: Option<i32>,
    pub compliance_requirements: Vec<String>,
    pub created_by: UserId,
}

/// Compliance status
#[derive(Debug, Clone)]
pub struct ComplianceStatus {
    pub tenant_id: TenantId,
    pub last_audit_date: Option<DateTime<Utc>>,
    pub compliance_score: f64,
    pub requirements_met: Vec<String>,
    pub requirements_pending: Vec<String>,
    pub violations: Vec<ComplianceViolation>,
    pub recommendations: Vec<String>,
}

/// Compliance violation
#[derive(Debug, Clone)]
pub struct ComplianceViolation {
    pub violation_type: String,
    pub severity: AlertSeverity,
    pub description: String,
    pub first_detected: DateTime<Utc>,
    pub event_count: i64,
    pub remediation_required: bool,
}

/// Audit export request
#[derive(Debug, Clone)]
pub struct AuditExportRequest {
    pub tenant_id: TenantId,
    pub from_date: DateTime<Utc>,
    pub to_date: DateTime<Utc>,
    pub event_types: Option<Vec<String>>,
    pub user_ids: Option<Vec<UserId>>,
    pub format: ExportFormat,
    pub include_metadata: bool,
    pub requested_by: UserId,
}

/// Export format enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ExportFormat {
    Json,
    Csv,
    Excel,
    Pdf,
}

/// Audit export result
#[derive(Debug, Clone)]
pub struct AuditExport {
    pub export_id: Uuid,
    pub file_path: String,
    pub file_size_bytes: i64,
    pub event_count: i64,
    pub format: ExportFormat,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub checksum: String,
}

/// Security alert
#[derive(Debug, Clone)]
pub struct SecurityAlert {
    pub id: Uuid,
    pub tenant_id: TenantId,
    pub alert_type: SecurityAlertType,
    pub severity: AlertSeverity,
    pub title: String,
    pub description: String,
    pub triggered_at: DateTime<Utc>,
    pub user_id: Option<UserId>,
    pub ip_address: Option<String>,
    pub event_count: i64,
    pub is_acknowledged: bool,
    pub acknowledged_by: Option<UserId>,
    pub metadata: serde_json::Value,
}

/// Security alert type enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SecurityAlertType {
    SuspiciousLogin,
    BruteForceAttack,
    AccountLockout,
    UnauthorizedAccess,
    DataBreach,
    PrivilegeEscalation,
    MaliciousActivity,
    SystemAnomaly,
}

/// Alert severity enumeration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}
