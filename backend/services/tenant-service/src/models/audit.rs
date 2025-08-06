//! ADX CORE - Audit Model
//!
//! Comprehensive audit logging for tenant operations and compliance

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, TenantScoped};
use crate::{impl_model, impl_tenant_scoped};

/// Audit event severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_severity", rename_all = "lowercase")]
pub enum AuditSeverity {
    /// Informational events
    Info,
    /// Warning events
    Warning,
    /// Error events
    Error,
    /// Critical security events
    Critical,
}

impl Default for AuditSeverity {
    fn default() -> Self {
        Self::Info
    }
}

/// Audit event categories
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_category", rename_all = "lowercase")]
pub enum AuditCategory {
    /// Authentication events
    Authentication,
    /// Authorization events
    Authorization,
    /// User management events
    UserManagement,
    /// Tenant management events
    TenantManagement,
    /// Billing events
    Billing,
    /// Data access events
    DataAccess,
    /// System events
    System,
    /// Security events
    Security,
    /// Compliance events
    Compliance,
    /// Workflow events
    Workflow,
    /// File operations
    FileOperations,
    /// API access
    ApiAccess,
    /// Configuration changes
    Configuration,
    /// Integration events
    Integration,
}

/// Audit event actions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_action", rename_all = "lowercase")]
pub enum AuditAction {
    Create,
    Read,
    Update,
    Delete,
    Login,
    Logout,
    Access,
    Denied,
    Failed,
    Success,
    Export,
    Import,
    Download,
    Upload,
    Share,
    Revoke,
    Approve,
    Reject,
    Cancel,
    Suspend,
    Activate,
    Deactivate,
    Reset,
    Change,
    Execute,
    Complete,
    Error,
}

/// Core audit log entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID (None for system-wide events)
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// User who performed the action
    #[sqlx(rename = "user_id")]
    pub user_id: Option<Uuid>,

    /// Session ID
    #[sqlx(rename = "session_id")]
    pub session_id: Option<String>,

    /// Request ID for tracing
    #[sqlx(rename = "request_id")]
    pub request_id: Option<String>,

    /// Event category
    #[sqlx(rename = "category")]
    pub category: AuditCategory,

    /// Action performed
    #[sqlx(rename = "action")]
    pub action: AuditAction,

    /// Resource type affected
    #[sqlx(rename = "resource_type")]
    pub resource_type: String,

    /// Resource ID affected
    #[sqlx(rename = "resource_id")]
    pub resource_id: Option<String>,

    /// Event description
    #[sqlx(rename = "description")]
    pub description: String,

    /// Event severity
    #[sqlx(rename = "severity")]
    pub severity: AuditSeverity,

    /// IP address of the actor
    #[sqlx(rename = "ip_address")]
    pub ip_address: Option<String>,

    /// User agent
    #[sqlx(rename = "user_agent")]
    pub user_agent: Option<String>,

    /// Geographic location (country code)
    #[sqlx(rename = "location")]
    pub location: Option<String>,

    /// Changes made (before/after values)
    #[sqlx(
        rename = "changes",
        try_from = "Option<sqlx::types::Json<AuditChanges>>"
    )]
    pub changes: Option<AuditChanges>,

    /// Additional event metadata
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,

    /// Event outcome (success/failure)
    #[sqlx(rename = "outcome")]
    pub outcome: AuditOutcome,

    /// Error code if failed
    #[sqlx(rename = "error_code")]
    pub error_code: Option<String>,

    /// Error message if failed
    #[sqlx(rename = "error_message")]
    pub error_message: Option<String>,

    /// Processing time in milliseconds
    #[sqlx(rename = "processing_time_ms")]
    pub processing_time_ms: Option<i64>,

    /// Tags for categorization
    #[sqlx(rename = "tags", try_from = "Option<sqlx::types::Json<Vec<String>>>")]
    pub tags: Option<Vec<String>>,

    /// Whether this event requires attention
    #[sqlx(rename = "requires_attention")]
    pub requires_attention: bool,

    /// Whether this event has been reviewed
    #[sqlx(rename = "reviewed")]
    pub reviewed: bool,

    /// Who reviewed this event
    #[sqlx(rename = "reviewed_by")]
    pub reviewed_by: Option<Uuid>,

    /// When this event was reviewed
    #[sqlx(rename = "reviewed_at")]
    pub reviewed_at: Option<DateTime<Utc>>,

    /// Review notes
    #[sqlx(rename = "review_notes")]
    pub review_notes: Option<String>,

    /// Event expiration date (for data retention)
    #[sqlx(rename = "expires_at")]
    pub expires_at: Option<DateTime<Utc>>,

    /// Whether event is archived
    #[sqlx(rename = "archived")]
    pub archived: bool,

    /// Compliance flags
    #[sqlx(
        rename = "compliance_flags",
        try_from = "Option<sqlx::types::Json<Vec<String>>>"
    )]
    pub compliance_flags: Option<Vec<String>>,
}

impl_model!(AuditLog, Uuid);

impl TenantScoped for AuditLog {
    fn tenant_id(&self) -> &Uuid {
        self.tenant_id.as_ref().unwrap_or(&Uuid::nil())
    }
}

impl AuditLog {
    pub fn is_security_event(&self) -> bool {
        matches!(
            self.category,
            AuditCategory::Security | AuditCategory::Authentication | AuditCategory::Authorization
        )
    }

    pub fn is_high_severity(&self) -> bool {
        matches!(
            self.severity,
            AuditSeverity::Error | AuditSeverity::Critical
        )
    }

    pub fn is_failed_event(&self) -> bool {
        matches!(self.outcome, AuditOutcome::Failure | AuditOutcome::Error)
    }

    pub fn needs_review(&self) -> bool {
        self.requires_attention && !self.reviewed
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.map_or(false, |exp| exp <= Utc::now())
    }

    pub fn has_compliance_flag(&self, flag: &str) -> bool {
        self.compliance_flags
            .as_ref()
            .map_or(false, |flags| flags.contains(&flag.to_string()))
    }
}

/// Audit event outcome
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_outcome", rename_all = "lowercase")]
pub enum AuditOutcome {
    Success,
    Failure,
    Error,
    Partial,
    Pending,
}

impl Default for AuditOutcome {
    fn default() -> Self {
        Self::Success
    }
}

/// Change tracking for audit events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditChanges {
    /// Fields that were changed
    pub changed_fields: Vec<String>,
    /// Before values
    pub before: Option<HashMap<String, serde_json::Value>>,
    /// After values
    pub after: Option<HashMap<String, serde_json::Value>>,
    /// Change summary
    pub summary: Option<String>,
}

/// Security event details
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SecurityEvent {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Related audit log ID
    #[sqlx(rename = "audit_log_id")]
    pub audit_log_id: Uuid,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// Event type
    #[sqlx(rename = "event_type")]
    pub event_type: SecurityEventType,

    /// Threat level
    #[sqlx(rename = "threat_level")]
    pub threat_level: ThreatLevel,

    /// Detection method
    #[sqlx(rename = "detection_method")]
    pub detection_method: String,

    /// Risk score (0-100)
    #[sqlx(rename = "risk_score")]
    pub risk_score: i32,

    /// Whether this is a false positive
    #[sqlx(rename = "false_positive")]
    pub false_positive: bool,

    /// Mitigation actions taken
    #[sqlx(
        rename = "mitigation_actions",
        try_from = "Option<sqlx::types::Json<Vec<String>>>"
    )]
    pub mitigation_actions: Option<Vec<String>>,

    /// Whether incident was resolved
    #[sqlx(rename = "resolved")]
    pub resolved: bool,

    /// Resolution timestamp
    #[sqlx(rename = "resolved_at")]
    pub resolved_at: Option<DateTime<Utc>>,

    /// Who resolved the incident
    #[sqlx(rename = "resolved_by")]
    pub resolved_by: Option<Uuid>,

    /// Resolution notes
    #[sqlx(rename = "resolution_notes")]
    pub resolution_notes: Option<String>,

    /// Additional security context
    #[sqlx(
        rename = "security_context",
        try_from = "Option<sqlx::types::Json<SecurityContext>>"
    )]
    pub security_context: Option<SecurityContext>,
}

impl_model!(SecurityEvent, Uuid);

/// Security event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "security_event_type", rename_all = "lowercase")]
pub enum SecurityEventType {
    SuspiciousLogin,
    BruteForceAttempt,
    UnauthorizedAccess,
    DataExfiltration,
    PrivilegeEscalation,
    MaliciousActivity,
    PolicyViolation,
    AnomalousActivity,
    IntrusionAttempt,
    ComplianceViolation,
}

/// Threat level classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "threat_level", rename_all = "lowercase")]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Security context for events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityContext {
    /// Device fingerprint
    pub device_fingerprint: Option<String>,
    /// Browser details
    pub browser_info: Option<BrowserInfo>,
    /// Network information
    pub network_info: Option<NetworkInfo>,
    /// Authentication factors used
    pub auth_factors: Vec<String>,
    /// Previous login patterns
    pub behavioral_analysis: Option<BehavioralAnalysis>,
}

/// Browser information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserInfo {
    pub name: String,
    pub version: String,
    pub os: String,
    pub platform: String,
    pub mobile: bool,
}

/// Network information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub ip_address: String,
    pub isp: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub vpn_detected: bool,
    pub tor_detected: bool,
    pub proxy_detected: bool,
}

/// Behavioral analysis data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehavioralAnalysis {
    pub typical_login_times: Vec<String>,
    pub typical_locations: Vec<String>,
    pub device_history: Vec<String>,
    pub activity_patterns: HashMap<String, f64>,
    pub anomaly_score: f64,
}

/// Compliance audit trail
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ComplianceAudit {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Compliance framework (GDPR, SOX, HIPAA, etc.)
    #[sqlx(rename = "framework")]
    pub framework: String,

    /// Audit period start
    #[sqlx(rename = "audit_period_start")]
    pub audit_period_start: DateTime<Utc>,

    /// Audit period end
    #[sqlx(rename = "audit_period_end")]
    pub audit_period_end: DateTime<Utc>,

    /// Audit status
    #[sqlx(rename = "status")]
    pub status: ComplianceAuditStatus,

    /// Compliance score (0-100)
    #[sqlx(rename = "compliance_score")]
    pub compliance_score: Option<i32>,

    /// Number of violations found
    #[sqlx(rename = "violations_count")]
    pub violations_count: i32,

    /// Critical violations
    #[sqlx(rename = "critical_violations")]
    pub critical_violations: i32,

    /// Audit findings
    #[sqlx(
        rename = "findings",
        try_from = "Option<sqlx::types::Json<Vec<ComplianceFinding>>>"
    )]
    pub findings: Option<Vec<ComplianceFinding>>,

    /// Remediation actions
    #[sqlx(
        rename = "remediation_actions",
        try_from = "Option<sqlx::types::Json<Vec<RemediationAction>>>"
    )]
    pub remediation_actions: Option<Vec<RemediationAction>>,

    /// Who conducted the audit
    #[sqlx(rename = "auditor_id")]
    pub auditor_id: Option<Uuid>,

    /// External auditor information
    #[sqlx(rename = "external_auditor")]
    pub external_auditor: Option<String>,

    /// Audit report URL
    #[sqlx(rename = "report_url")]
    pub report_url: Option<String>,

    /// Whether audit passed
    #[sqlx(rename = "passed")]
    pub passed: bool,

    /// Next audit date
    #[sqlx(rename = "next_audit_date")]
    pub next_audit_date: Option<DateTime<Utc>>,
}

impl_model!(ComplianceAudit, Uuid);
impl_tenant_scoped!(ComplianceAudit);

/// Compliance audit status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "compliance_audit_status", rename_all = "lowercase")]
pub enum ComplianceAuditStatus {
    Planned,
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

/// Compliance finding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceFinding {
    pub id: String,
    pub title: String,
    pub description: String,
    pub severity: ComplianceSeverity,
    pub control_id: String,
    pub requirement: String,
    pub evidence: Vec<String>,
    pub remediation_required: bool,
    pub due_date: Option<DateTime<Utc>>,
}

/// Compliance severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplianceSeverity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

/// Remediation action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationAction {
    pub id: String,
    pub title: String,
    pub description: String,
    pub priority: RemediationPriority,
    pub assigned_to: Option<Uuid>,
    pub due_date: Option<DateTime<Utc>>,
    pub status: RemediationStatus,
    pub completed_at: Option<DateTime<Utc>>,
    pub verification_required: bool,
}

/// Remediation priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemediationPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Remediation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemediationStatus {
    Open,
    InProgress,
    Completed,
    Verified,
    Deferred,
    NotApplicable,
}

/// Create audit log request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateAuditLogRequest {
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub request_id: Option<String>,
    pub category: AuditCategory,
    pub action: AuditAction,

    #[validate(length(min = 1, max = 100))]
    pub resource_type: String,

    pub resource_id: Option<String>,

    #[validate(length(min = 1, max = 1000))]
    pub description: String,

    pub severity: Option<AuditSeverity>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub location: Option<String>,
    pub changes: Option<AuditChanges>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    pub outcome: Option<AuditOutcome>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub processing_time_ms: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub requires_attention: Option<bool>,
    pub compliance_flags: Option<Vec<String>>,
}

/// Audit query parameters
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AuditQueryParams {
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub category: Option<AuditCategory>,
    pub action: Option<AuditAction>,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub severity: Option<AuditSeverity>,
    pub outcome: Option<AuditOutcome>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub requires_attention: Option<bool>,
    pub reviewed: Option<bool>,
    pub archived: Option<bool>,
    pub tags: Option<Vec<String>>,
    pub compliance_flags: Option<Vec<String>>,
    pub search: Option<String>,
}

/// Audit statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStats {
    pub tenant_id: Option<Uuid>,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_events: u64,
    pub events_by_category: HashMap<AuditCategory, u64>,
    pub events_by_severity: HashMap<AuditSeverity, u64>,
    pub events_by_outcome: HashMap<AuditOutcome, u64>,
    pub security_events: u64,
    pub failed_events: u64,
    pub events_requiring_attention: u64,
    pub unreviewed_events: u64,
    pub top_users: Vec<UserAuditSummary>,
    pub top_resources: Vec<ResourceAuditSummary>,
    pub compliance_score: Option<f64>,
}

/// User audit summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAuditSummary {
    pub user_id: Uuid,
    pub user_name: String,
    pub event_count: u64,
    pub failed_events: u64,
    pub last_activity: DateTime<Utc>,
}

/// Resource audit summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceAuditSummary {
    pub resource_type: String,
    pub resource_id: String,
    pub event_count: u64,
    pub last_activity: DateTime<Utc>,
}

/// Audit export request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AuditExportRequest {
    pub tenant_id: Option<Uuid>,
    pub format: AuditExportFormat,
    pub filters: AuditQueryParams,
    pub include_metadata: bool,
    pub include_changes: bool,
    pub compress: bool,
}

/// Audit export formats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditExportFormat {
    Csv,
    Json,
    Xml,
    Pdf,
}

/// Audit retention policy
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditRetentionPolicy {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID (None for global policy)
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// Policy name
    #[sqlx(rename = "name")]
    pub name: String,

    /// Retention period in days
    #[sqlx(rename = "retention_days")]
    pub retention_days: i32,

    /// Categories this policy applies to
    #[sqlx(
        rename = "categories",
        try_from = "Option<sqlx::types::Json<Vec<AuditCategory>>>"
    )]
    pub categories: Option<Vec<AuditCategory>>,

    /// Severities this policy applies to
    #[sqlx(
        rename = "severities",
        try_from = "Option<sqlx::types::Json<Vec<AuditSeverity>>>"
    )]
    pub severities: Option<Vec<AuditSeverity>>,

    /// Whether to archive before deletion
    #[sqlx(rename = "archive_before_deletion")]
    pub archive_before_deletion: bool,

    /// Archive storage location
    #[sqlx(rename = "archive_location")]
    pub archive_location: Option<String>,

    /// Whether policy is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Legal hold flag
    #[sqlx(rename = "legal_hold")]
    pub legal_hold: bool,

    /// Compliance requirements
    #[sqlx(
        rename = "compliance_requirements",
        try_from = "Option<sqlx::types::Json<Vec<String>>>"
    )]
    pub compliance_requirements: Option<Vec<String>>,
}

impl_model!(AuditRetentionPolicy, Uuid);
