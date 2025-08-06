//! ADX CORE - Invitation Model
//!
//! Handles user invitations to tenants with workflow integration

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, TenantScoped};
use crate::{impl_model, impl_tenant_scoped};

/// Invitation status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "invitation_status", rename_all = "lowercase")]
pub enum InvitationStatus {
    /// Invitation created but not yet sent
    Draft,
    /// Invitation sent and pending acceptance
    Sent,
    /// Invitation accepted by recipient
    Accepted,
    /// Invitation declined by recipient
    Declined,
    /// Invitation expired
    Expired,
    /// Invitation cancelled by sender
    Cancelled,
    /// Invitation failed to send
    Failed,
    /// Invitation is being processed
    Processing,
}

impl Default for InvitationStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// Invitation type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "invitation_type", rename_all = "lowercase")]
pub enum InvitationType {
    /// Direct user invitation with email
    Email,
    /// Link-based invitation that can be shared
    Link,
    /// SMS-based invitation
    Sms,
    /// In-app invitation notification
    InApp,
    /// Bulk invitation for multiple users
    Bulk,
}

impl Default for InvitationType {
    fn default() -> Self {
        Self::Email
    }
}

/// Core invitation entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Invitation {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID this invitation is for
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Email address of the invitee
    #[sqlx(rename = "email")]
    pub email: String,

    /// Phone number (for SMS invitations)
    #[sqlx(rename = "phone")]
    pub phone: Option<String>,

    /// Display name of the invitee
    #[sqlx(rename = "name")]
    pub name: Option<String>,

    /// User ID if the invitee already exists
    #[sqlx(rename = "user_id")]
    pub user_id: Option<Uuid>,

    /// User who sent the invitation
    #[sqlx(rename = "invited_by")]
    pub invited_by: Uuid,

    /// Invitation type
    #[sqlx(rename = "invitation_type")]
    pub invitation_type: InvitationType,

    /// Current status
    #[sqlx(rename = "status")]
    pub status: InvitationStatus,

    /// Role to be assigned when accepted
    #[sqlx(rename = "role_id")]
    pub role_id: Uuid,

    /// Additional roles to be assigned
    #[sqlx(
        rename = "additional_role_ids",
        try_from = "Option<sqlx::types::Json<Vec<Uuid>>>"
    )]
    pub additional_role_ids: Option<Vec<Uuid>>,

    /// Unique invitation token
    #[sqlx(rename = "token")]
    pub token: String,

    /// When the invitation was sent
    #[sqlx(rename = "sent_at")]
    pub sent_at: Option<DateTime<Utc>>,

    /// When the invitation expires
    #[sqlx(rename = "expires_at")]
    pub expires_at: DateTime<Utc>,

    /// When the invitation was accepted
    #[sqlx(rename = "accepted_at")]
    pub accepted_at: Option<DateTime<Utc>>,

    /// When the invitation was declined
    #[sqlx(rename = "declined_at")]
    pub declined_at: Option<DateTime<Utc>>,

    /// Decline reason
    #[sqlx(rename = "decline_reason")]
    pub decline_reason: Option<String>,

    /// Personal message from inviter
    #[sqlx(rename = "message")]
    pub message: Option<String>,

    /// Custom invitation data (JSON)
    #[sqlx(
        rename = "custom_data",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub custom_data: Option<HashMap<String, serde_json::Value>>,

    /// Number of reminder emails sent
    #[sqlx(rename = "reminder_count")]
    pub reminder_count: i32,

    /// Last reminder sent at
    #[sqlx(rename = "last_reminder_at")]
    pub last_reminder_at: Option<DateTime<Utc>>,

    /// Maximum number of uses (for link invitations)
    #[sqlx(rename = "max_uses")]
    pub max_uses: Option<i32>,

    /// Current use count
    #[sqlx(rename = "use_count")]
    pub use_count: i32,

    /// Invitation source/channel
    #[sqlx(rename = "source")]
    pub source: Option<String>,

    /// Campaign ID for tracking
    #[sqlx(rename = "campaign_id")]
    pub campaign_id: Option<String>,

    /// Referral code
    #[sqlx(rename = "referral_code")]
    pub referral_code: Option<String>,

    /// IP address when invitation was created
    #[sqlx(rename = "created_ip")]
    pub created_ip: Option<String>,

    /// IP address when invitation was accepted
    #[sqlx(rename = "accepted_ip")]
    pub accepted_ip: Option<String>,

    /// User agent when accepted
    #[sqlx(rename = "accepted_user_agent")]
    pub accepted_user_agent: Option<String>,

    /// Locale for invitation emails
    #[sqlx(rename = "locale")]
    pub locale: Option<String>,

    /// Timezone of the invitee
    #[sqlx(rename = "timezone")]
    pub timezone: Option<String>,

    /// Whether this invitation requires admin approval
    #[sqlx(rename = "requires_approval")]
    pub requires_approval: bool,

    /// Admin approval status
    #[sqlx(rename = "approval_status")]
    pub approval_status: Option<ApprovalStatus>,

    /// Admin who approved/rejected
    #[sqlx(rename = "approved_by")]
    pub approved_by: Option<Uuid>,

    /// Admin approval/rejection timestamp
    #[sqlx(rename = "approved_at")]
    pub approved_at: Option<DateTime<Utc>>,

    /// Approval/rejection reason
    #[sqlx(rename = "approval_reason")]
    pub approval_reason: Option<String>,
}

impl_model!(Invitation, Uuid);
impl_tenant_scoped!(Invitation);

impl Invitation {
    pub fn is_pending(&self) -> bool {
        matches!(self.status, InvitationStatus::Sent)
    }

    pub fn is_accepted(&self) -> bool {
        matches!(self.status, InvitationStatus::Accepted)
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at <= Utc::now() || matches!(self.status, InvitationStatus::Expired)
    }

    pub fn can_be_accepted(&self) -> bool {
        self.is_pending() && !self.is_expired() && self.is_approved()
    }

    pub fn can_be_cancelled(&self) -> bool {
        matches!(
            self.status,
            InvitationStatus::Draft | InvitationStatus::Sent
        )
    }

    pub fn can_send_reminder(&self) -> bool {
        self.is_pending() && !self.is_expired()
    }

    pub fn is_approved(&self) -> bool {
        if !self.requires_approval {
            return true;
        }
        matches!(self.approval_status, Some(ApprovalStatus::Approved))
    }

    pub fn can_be_used(&self) -> bool {
        if let Some(max_uses) = self.max_uses {
            self.use_count < max_uses
        } else {
            true
        }
    }

    pub fn remaining_uses(&self) -> Option<i32> {
        self.max_uses.map(|max| (max - self.use_count).max(0))
    }
}

/// Approval status for invitations requiring admin approval
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "approval_status", rename_all = "lowercase")]
pub enum ApprovalStatus {
    /// Pending approval
    Pending,
    /// Approved by admin
    Approved,
    /// Rejected by admin
    Rejected,
}

/// Invitation template for bulk invitations
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InvitationTemplate {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Template name
    #[sqlx(rename = "name")]
    pub name: String,

    /// Template description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Default role for invitations using this template
    #[sqlx(rename = "default_role_id")]
    pub default_role_id: Uuid,

    /// Default additional roles
    #[sqlx(
        rename = "default_additional_role_ids",
        try_from = "Option<sqlx::types::Json<Vec<Uuid>>>"
    )]
    pub default_additional_role_ids: Option<Vec<Uuid>>,

    /// Default message template
    #[sqlx(rename = "message_template")]
    pub message_template: Option<String>,

    /// Default expiration days
    #[sqlx(rename = "default_expiration_days")]
    pub default_expiration_days: i32,

    /// Whether invitations require approval
    #[sqlx(rename = "requires_approval")]
    pub requires_approval: bool,

    /// Template settings (JSON)
    #[sqlx(
        rename = "settings",
        try_from = "Option<sqlx::types::Json<InvitationTemplateSettings>>"
    )]
    pub settings: Option<InvitationTemplateSettings>,

    /// Whether template is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,
}

impl_model!(InvitationTemplate, Uuid);
impl_tenant_scoped!(InvitationTemplate);

/// Settings for invitation templates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationTemplateSettings {
    /// Allowed invitation types
    pub allowed_types: Vec<InvitationType>,
    /// Maximum uses per invitation
    pub max_uses_per_invitation: Option<i32>,
    /// Auto-send invitations
    pub auto_send: bool,
    /// Send reminder emails
    pub send_reminders: bool,
    /// Reminder schedule (days after sending)
    pub reminder_schedule: Vec<i32>,
    /// Custom email template
    pub email_template: Option<String>,
    /// Custom SMS template
    pub sms_template: Option<String>,
}

impl Default for InvitationTemplateSettings {
    fn default() -> Self {
        Self {
            allowed_types: vec![InvitationType::Email],
            max_uses_per_invitation: Some(1),
            auto_send: true,
            send_reminders: true,
            reminder_schedule: vec![3, 7, 14],
            email_template: None,
            sms_template: None,
        }
    }
}

/// Bulk invitation batch
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InvitationBatch {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Batch name
    #[sqlx(rename = "name")]
    pub name: String,

    /// User who created the batch
    #[sqlx(rename = "created_by")]
    pub created_by_user: Uuid,

    /// Template used for this batch
    #[sqlx(rename = "template_id")]
    pub template_id: Option<Uuid>,

    /// Total invitations in batch
    #[sqlx(rename = "total_invitations")]
    pub total_invitations: i32,

    /// Successfully sent invitations
    #[sqlx(rename = "sent_count")]
    pub sent_count: i32,

    /// Failed invitations
    #[sqlx(rename = "failed_count")]
    pub failed_count: i32,

    /// Accepted invitations
    #[sqlx(rename = "accepted_count")]
    pub accepted_count: i32,

    /// Declined invitations
    #[sqlx(rename = "declined_count")]
    pub declined_count: i32,

    /// Batch status
    #[sqlx(rename = "status")]
    pub status: BatchStatus,

    /// When batch processing started
    #[sqlx(rename = "started_at")]
    pub started_at: Option<DateTime<Utc>>,

    /// When batch processing completed
    #[sqlx(rename = "completed_at")]
    pub completed_at: Option<DateTime<Utc>>,

    /// Error message if batch failed
    #[sqlx(rename = "error_message")]
    pub error_message: Option<String>,

    /// Batch settings (JSON)
    #[sqlx(
        rename = "settings",
        try_from = "Option<sqlx::types::Json<BatchSettings>>"
    )]
    pub settings: Option<BatchSettings>,
}

impl_model!(InvitationBatch, Uuid);
impl_tenant_scoped!(InvitationBatch);

/// Batch processing status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "batch_status", rename_all = "lowercase")]
pub enum BatchStatus {
    /// Batch created but not started
    Pending,
    /// Batch is being processed
    Processing,
    /// Batch completed successfully
    Completed,
    /// Batch completed with some failures
    PartiallyCompleted,
    /// Batch failed
    Failed,
    /// Batch was cancelled
    Cancelled,
}

/// Settings for invitation batches
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchSettings {
    /// Rate limit for sending (invitations per minute)
    pub send_rate_limit: Option<u32>,
    /// Whether to continue on individual failures
    pub continue_on_failure: bool,
    /// Notification settings for batch completion
    pub completion_notifications: Vec<String>,
    /// Custom metadata for the batch
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Default for BatchSettings {
    fn default() -> Self {
        Self {
            send_rate_limit: Some(60), // 1 per second
            continue_on_failure: true,
            completion_notifications: Vec::new(),
            metadata: HashMap::new(),
        }
    }
}

/// Create invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateInvitationRequest {
    pub tenant_id: Uuid,

    #[validate(email)]
    pub email: String,

    #[validate(phone)]
    pub phone: Option<String>,

    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,

    pub invitation_type: InvitationType,
    pub role_id: Uuid,
    pub additional_role_ids: Option<Vec<Uuid>>,

    #[validate(length(max = 1000))]
    pub message: Option<String>,

    pub expires_in_days: Option<i32>,
    pub max_uses: Option<i32>,
    pub requires_approval: Option<bool>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub source: Option<String>,
    pub campaign_id: Option<String>,
    pub referral_code: Option<String>,
    pub custom_data: Option<HashMap<String, serde_json::Value>>,
}

/// Update invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateInvitationRequest {
    pub role_id: Option<Uuid>,
    pub additional_role_ids: Option<Vec<Uuid>>,

    #[validate(length(max = 1000))]
    pub message: Option<String>,

    pub expires_at: Option<DateTime<Utc>>,
    pub max_uses: Option<i32>,
    pub custom_data: Option<HashMap<String, serde_json::Value>>,
}

/// Accept invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AcceptInvitationRequest {
    pub token: String,
    pub user_info: Option<AcceptInvitationUserInfo>,
    pub terms_accepted: bool,
    pub marketing_consent: Option<bool>,
}

/// User information when accepting invitation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AcceptInvitationUserInfo {
    #[validate(length(min = 1, max = 100))]
    pub name: String,

    #[validate(length(min = 8))]
    pub password: String,

    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub avatar_url: Option<String>,
}

/// Decline invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DeclineInvitationRequest {
    pub token: String,

    #[validate(length(max = 500))]
    pub reason: Option<String>,
}

/// Bulk invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BulkInvitationRequest {
    pub tenant_id: Uuid,

    #[validate(length(min = 1, max = 100))]
    pub batch_name: String,

    pub template_id: Option<Uuid>,
    pub role_id: Uuid,
    pub additional_role_ids: Option<Vec<Uuid>>,

    #[validate(length(max = 1000))]
    pub message: Option<String>,

    pub expires_in_days: Option<i32>,
    pub requires_approval: Option<bool>,

    #[validate(length(min = 1, max = 1000))]
    pub invitations: Vec<BulkInvitationEntry>,

    pub settings: Option<BatchSettings>,
}

/// Individual entry in bulk invitation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BulkInvitationEntry {
    #[validate(email)]
    pub email: String,

    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,

    pub phone: Option<String>,
    pub role_id: Option<Uuid>, // Override batch default
    pub additional_role_ids: Option<Vec<Uuid>>,
    pub custom_data: Option<HashMap<String, serde_json::Value>>,
}

/// Invitation approval request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct InvitationApprovalRequest {
    pub approval_status: ApprovalStatus,

    #[validate(length(max = 500))]
    pub reason: Option<String>,
}

/// Invitation summary for listings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationSummary {
    pub id: Uuid,
    pub email: String,
    pub name: Option<String>,
    pub status: InvitationStatus,
    pub invitation_type: InvitationType,
    pub role_name: String,
    pub invited_by_name: String,
    pub sent_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub is_expired: bool,
}

/// Invitation details view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationDetails {
    pub invitation: Invitation,
    pub role_info: InvitationRoleInfo,
    pub inviter_info: InviterInfo,
    pub usage_stats: InvitationUsageStats,
}

/// Role information for invitation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationRoleInfo {
    pub primary_role: RoleInfo,
    pub additional_roles: Vec<RoleInfo>,
    pub permissions_summary: Vec<String>,
}

/// Basic role information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleInfo {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
}

/// Inviter information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviterInfo {
    pub user_id: Uuid,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

/// Invitation usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationUsageStats {
    pub view_count: u32,
    pub last_viewed_at: Option<DateTime<Utc>>,
    pub reminder_count: i32,
    pub last_reminder_at: Option<DateTime<Utc>>,
    pub use_count: i32,
    pub remaining_uses: Option<i32>,
}

/// Invitation statistics for tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationStats {
    pub tenant_id: Uuid,
    pub total_invitations: u64,
    pub pending_invitations: u64,
    pub accepted_invitations: u64,
    pub declined_invitations: u64,
    pub expired_invitations: u64,
    pub acceptance_rate: f64,
    pub average_acceptance_time_hours: Option<f64>,
    pub invitations_by_role: HashMap<String, u64>,
    pub recent_activity: RecentInvitationActivity,
}

/// Recent invitation activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentInvitationActivity {
    pub last_24h: InvitationActivityPeriod,
    pub last_7d: InvitationActivityPeriod,
    pub last_30d: InvitationActivityPeriod,
}

/// Invitation activity for a time period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitationActivityPeriod {
    pub sent: u64,
    pub accepted: u64,
    pub declined: u64,
    pub expired: u64,
}
