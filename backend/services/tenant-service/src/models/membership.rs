//! ADX CORE - Membership Model
//!
//! Handles user-tenant relationships, roles, and permissions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, TenantScoped, UserScoped};
use crate::{impl_model, impl_tenant_scoped, impl_user_scoped};

/// Membership status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "membership_status", rename_all = "lowercase")]
pub enum MembershipStatus {
    /// Invitation sent but not yet accepted
    Pending,
    /// Active membership
    Active,
    /// Temporarily suspended
    Suspended,
    /// Membership removed/revoked
    Revoked,
    /// User left the tenant
    Left,
}

impl Default for MembershipStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// Built-in role types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "role_type", rename_all = "lowercase")]
pub enum RoleType {
    /// System roles (cannot be modified)
    System,
    /// Default tenant roles
    Default,
    /// Custom tenant-specific roles
    Custom,
}

/// Core membership entity linking users to tenants
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Membership {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// User ID
    #[sqlx(rename = "user_id")]
    pub user_id: Uuid,

    /// Tenant ID
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Uuid,

    /// Current status
    #[sqlx(rename = "status")]
    pub status: MembershipStatus,

    /// Primary role ID
    #[sqlx(rename = "primary_role_id")]
    pub primary_role_id: Uuid,

    /// When the user joined the tenant
    #[sqlx(rename = "joined_at")]
    pub joined_at: DateTime<Utc>,

    /// When the user last accessed the tenant
    #[sqlx(rename = "last_access_at")]
    pub last_access_at: Option<DateTime<Utc>>,

    /// When the membership was suspended (if applicable)
    #[sqlx(rename = "suspended_at")]
    pub suspended_at: Option<DateTime<Utc>>,

    /// Suspension reason
    #[sqlx(rename = "suspension_reason")]
    pub suspension_reason: Option<String>,

    /// When the membership was revoked (if applicable)
    #[sqlx(rename = "revoked_at")]
    pub revoked_at: Option<DateTime<Utc>>,

    /// Revocation reason
    #[sqlx(rename = "revocation_reason")]
    pub revocation_reason: Option<String>,

    /// Custom member settings (JSON)
    #[sqlx(
        rename = "settings",
        try_from = "Option<sqlx::types::Json<MemberSettings>>"
    )]
    pub settings: Option<MemberSettings>,

    /// Additional member metadata (JSON)
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,

    /// Member notes/comments
    #[sqlx(rename = "notes")]
    pub notes: Option<String>,

    /// User who invited this member
    #[sqlx(rename = "invited_by")]
    pub invited_by: Option<Uuid>,

    /// Associated invitation ID
    #[sqlx(rename = "invitation_id")]
    pub invitation_id: Option<Uuid>,
}

impl_model!(Membership, Uuid);
impl_tenant_scoped!(Membership);
impl_user_scoped!(Membership);

impl Membership {
    pub fn is_active(&self) -> bool {
        matches!(self.status, MembershipStatus::Active)
    }

    pub fn is_pending(&self) -> bool {
        matches!(self.status, MembershipStatus::Pending)
    }

    pub fn is_suspended(&self) -> bool {
        matches!(self.status, MembershipStatus::Suspended)
    }

    pub fn can_access_tenant(&self) -> bool {
        matches!(self.status, MembershipStatus::Active)
    }
}

/// Role definition
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Role {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Tenant ID (None for system roles)
    #[sqlx(rename = "tenant_id")]
    pub tenant_id: Option<Uuid>,

    /// Unique role name within tenant
    #[sqlx(rename = "name")]
    pub name: String,

    /// Human-readable display name
    #[sqlx(rename = "display_name")]
    pub display_name: String,

    /// Role description
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Role type
    #[sqlx(rename = "role_type")]
    pub role_type: RoleType,

    /// Whether this role is the default for new members
    #[sqlx(rename = "is_default")]
    pub is_default: bool,

    /// Permissions associated with this role
    #[sqlx(
        rename = "permissions",
        try_from = "sqlx::types::Json<Vec<Permission>>"
    )]
    pub permissions: Vec<Permission>,

    /// Role hierarchy level (higher = more privileged)
    #[sqlx(rename = "hierarchy_level")]
    pub hierarchy_level: i32,

    /// Whether this role can be assigned by other roles
    #[sqlx(rename = "is_assignable")]
    pub is_assignable: bool,

    /// Maximum number of users that can have this role
    #[sqlx(rename = "max_assignments")]
    pub max_assignments: Option<u32>,

    /// Role color for UI display
    #[sqlx(rename = "color")]
    pub color: Option<String>,

    /// Role icon for UI display
    #[sqlx(rename = "icon")]
    pub icon: Option<String>,
}

impl_model!(Role, Uuid);

impl Role {
    pub fn is_system_role(&self) -> bool {
        matches!(self.role_type, RoleType::System)
    }

    pub fn can_be_modified(&self) -> bool {
        !self.is_system_role()
    }

    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|p| p.name == permission)
    }

    pub fn get_effective_permissions(&self) -> Vec<String> {
        self.permissions.iter().map(|p| p.name.clone()).collect()
    }
}

/// Permission definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    /// Permission name (e.g., "users.create")
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Resource this permission applies to
    pub resource: String,
    /// Action this permission allows
    pub action: String,
    /// Additional conditions or constraints
    pub conditions: Option<PermissionConditions>,
}

/// Permission conditions and constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionConditions {
    /// Only applies to specific resource IDs
    pub resource_ids: Option<Vec<String>>,
    /// Only applies during specific time windows
    pub time_constraints: Option<TimeConstraints>,
    /// Additional custom conditions
    pub custom_conditions: Option<HashMap<String, serde_json::Value>>,
}

/// Time-based constraints for permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConstraints {
    /// Days of week (0=Sunday, 6=Saturday)
    pub allowed_days: Option<Vec<u8>>,
    /// Time range during day (24-hour format)
    pub allowed_hours: Option<(u8, u8)>,
    /// Timezone for time constraints
    pub timezone: Option<String>,
}

/// Member-specific role assignment
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MemberRole {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Membership ID
    #[sqlx(rename = "membership_id")]
    pub membership_id: Uuid,

    /// Role ID
    #[sqlx(rename = "role_id")]
    pub role_id: Uuid,

    /// When this role was assigned
    #[sqlx(rename = "assigned_at")]
    pub assigned_at: DateTime<Utc>,

    /// Who assigned this role
    #[sqlx(rename = "assigned_by")]
    pub assigned_by: Uuid,

    /// When this role assignment expires (if applicable)
    #[sqlx(rename = "expires_at")]
    pub expires_at: Option<DateTime<Utc>>,

    /// Whether this role assignment is active
    #[sqlx(rename = "is_active")]
    pub is_active: bool,

    /// Role assignment notes
    #[sqlx(rename = "notes")]
    pub notes: Option<String>,
}

impl_model!(MemberRole, Uuid);

impl MemberRole {
    pub fn is_expired(&self) -> bool {
        self.expires_at.map_or(false, |exp| exp <= Utc::now())
    }

    pub fn is_effective(&self) -> bool {
        self.is_active && !self.is_expired()
    }
}

/// Member settings and preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberSettings {
    /// Notification preferences
    pub notifications: NotificationPreferences,
    /// UI preferences
    pub ui_preferences: UiPreferences,
    /// Access restrictions
    pub access_restrictions: AccessRestrictions,
    /// Custom member-specific settings
    pub custom_settings: HashMap<String, serde_json::Value>,
}

impl Default for MemberSettings {
    fn default() -> Self {
        Self {
            notifications: NotificationPreferences::default(),
            ui_preferences: UiPreferences::default(),
            access_restrictions: AccessRestrictions::default(),
            custom_settings: HashMap::new(),
        }
    }
}

/// Notification preferences for member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferences {
    pub email_enabled: bool,
    pub push_enabled: bool,
    pub sms_enabled: bool,
    pub digest_frequency: DigestFrequency,
    pub event_notifications: HashMap<String, bool>,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self {
            email_enabled: true,
            push_enabled: true,
            sms_enabled: false,
            digest_frequency: DigestFrequency::Daily,
            event_notifications: HashMap::new(),
        }
    }
}

/// Digest notification frequency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DigestFrequency {
    Immediate,
    Hourly,
    Daily,
    Weekly,
    Never,
}

/// UI preferences for member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiPreferences {
    pub theme: String,
    pub language: String,
    pub timezone: String,
    pub date_format: String,
    pub time_format: String,
    pub dashboard_layout: Option<serde_json::Value>,
    pub sidebar_collapsed: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            language: "en".to_string(),
            timezone: "UTC".to_string(),
            date_format: "YYYY-MM-DD".to_string(),
            time_format: "24h".to_string(),
            dashboard_layout: None,
            sidebar_collapsed: false,
        }
    }
}

/// Access restrictions for member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessRestrictions {
    /// Allowed IP addresses/ranges
    pub allowed_ips: Option<Vec<String>>,
    /// Allowed countries
    pub allowed_countries: Option<Vec<String>>,
    /// Time-based access restrictions
    pub time_restrictions: Option<TimeConstraints>,
    /// Device restrictions
    pub device_restrictions: Option<DeviceRestrictions>,
}

impl Default for AccessRestrictions {
    fn default() -> Self {
        Self {
            allowed_ips: None,
            allowed_countries: None,
            time_restrictions: None,
            device_restrictions: None,
        }
    }
}

/// Device-based access restrictions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRestrictions {
    /// Maximum number of concurrent sessions
    pub max_concurrent_sessions: Option<u32>,
    /// Allowed device types
    pub allowed_device_types: Option<Vec<String>>,
    /// Require device registration
    pub require_device_registration: bool,
}

/// Create membership request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateMembershipRequest {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub primary_role_id: Uuid,
    pub additional_role_ids: Option<Vec<Uuid>>,
    pub settings: Option<MemberSettings>,
    pub notes: Option<String>,
    pub invited_by: Option<Uuid>,
    pub invitation_id: Option<Uuid>,
}

/// Update membership request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateMembershipRequest {
    pub status: Option<MembershipStatus>,
    pub primary_role_id: Option<Uuid>,
    pub settings: Option<MemberSettings>,
    pub notes: Option<String>,
    pub suspension_reason: Option<String>,
    pub revocation_reason: Option<String>,
}

/// Update member roles request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateMemberRolesRequest {
    pub primary_role_id: Option<Uuid>,
    pub additional_role_ids: Vec<Uuid>,
    pub role_assignments: Vec<RoleAssignmentRequest>,
}

/// Role assignment request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct RoleAssignmentRequest {
    pub role_id: Uuid,
    pub expires_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

/// Create role request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateRoleRequest {
    pub tenant_id: Option<Uuid>,

    #[validate(length(min = 1, max = 50))]
    pub name: String,

    #[validate(length(min = 1, max = 100))]
    pub display_name: String,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub role_type: RoleType,
    pub is_default: Option<bool>,
    pub permissions: Vec<Permission>,
    pub hierarchy_level: Option<i32>,
    pub is_assignable: Option<bool>,
    pub max_assignments: Option<u32>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

/// Update role request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateRoleRequest {
    #[validate(length(min = 1, max = 100))]
    pub display_name: Option<String>,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub is_default: Option<bool>,
    pub permissions: Option<Vec<Permission>>,
    pub hierarchy_level: Option<i32>,
    pub is_assignable: Option<bool>,
    pub max_assignments: Option<u32>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

/// Member summary for listings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberSummary {
    pub membership_id: Uuid,
    pub user_id: Uuid,
    pub user_email: String,
    pub user_name: String,
    pub status: MembershipStatus,
    pub primary_role_name: String,
    pub additional_roles: Vec<String>,
    pub joined_at: DateTime<Utc>,
    pub last_access_at: Option<DateTime<Utc>>,
}

/// Member detailed view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberDetails {
    pub membership: Membership,
    pub user_info: MemberUserInfo,
    pub roles: Vec<MemberRoleDetails>,
    pub permissions: Vec<String>,
    pub activity_summary: MemberActivitySummary,
}

/// User information for member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberUserInfo {
    pub user_id: Uuid,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
}

/// Role details for member
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberRoleDetails {
    pub role: Role,
    pub assignment: MemberRole,
    pub is_primary: bool,
}

/// Member activity summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberActivitySummary {
    pub last_login: Option<DateTime<Utc>>,
    pub login_count: u64,
    pub last_action: Option<DateTime<Utc>>,
    pub actions_count: u64,
    pub workflows_created: u64,
    pub files_uploaded: u64,
}

/// Bulk member operation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BulkMemberOperation {
    pub operation: BulkOperation,
    pub member_ids: Vec<Uuid>,
    pub parameters: Option<serde_json::Value>,
}

/// Bulk operation types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BulkOperation {
    UpdateStatus,
    AssignRole,
    RemoveRole,
    UpdateSettings,
    Delete,
}

/// Member invitation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberStats {
    pub tenant_id: Uuid,
    pub total_members: u64,
    pub active_members: u64,
    pub pending_members: u64,
    pub suspended_members: u64,
    pub members_by_role: HashMap<String, u64>,
    pub recent_joins: u64,
    pub recent_activity: u64,
}
