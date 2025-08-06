//! Tenant management types for multi-tenant architecture

use crate::{common::AdxError, EntityId, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

/// Tenant entity representing an organization or workspace
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tenant {
    /// Unique tenant identifier
    pub id: EntityId,
    /// Tenant name (display name)
    pub name: String,
    /// Tenant slug (URL-friendly identifier)
    pub slug: String,
    /// Tenant domain (optional custom domain)
    pub domain: Option<String>,
    /// Tenant description
    pub description: Option<String>,
    /// Tenant logo URL
    pub logo_url: Option<String>,
    /// Tenant settings
    pub settings: TenantSettings,
    /// Subscription information
    pub subscription: Option<Subscription>,
    /// Whether the tenant is active
    pub is_active: bool,
    /// Tenant creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// Tenant deletion timestamp (soft delete)
    pub deleted_at: Option<Timestamp>,
    /// Who created this tenant
    pub created_by: Option<EntityId>,
}

/// Tenant creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTenantRequest {
    /// Tenant name
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    /// Tenant slug
    #[validate(length(min = 3, max = 50), regex = "^[a-z0-9-]+$")]
    pub slug: String,
    /// Tenant description
    #[validate(length(max = 500))]
    pub description: Option<String>,
    /// Tenant domain
    #[validate(length(max = 255))]
    pub domain: Option<String>,
    /// Initial owner email
    #[validate(email)]
    pub owner_email: String,
    /// Initial owner password
    #[validate(length(min = 8, max = 128))]
    pub owner_password: String,
    /// Initial owner display name
    #[validate(length(min = 1, max = 100))]
    pub owner_display_name: String,
}

/// Tenant update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTenantRequest {
    /// Tenant name
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    /// Tenant description
    #[validate(length(max = 500))]
    pub description: Option<String>,
    /// Tenant domain
    #[validate(length(max = 255))]
    pub domain: Option<String>,
    /// Tenant logo URL
    pub logo_url: Option<String>,
    /// Tenant settings
    pub settings: Option<TenantSettings>,
    /// Whether the tenant is active
    pub is_active: Option<bool>,
}

/// Tenant settings configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TenantSettings {
    /// General settings
    pub general: GeneralSettings,
    /// Security settings
    pub security: SecuritySettings,
    /// Feature flags
    pub features: FeatureFlags,
    /// Workflow settings
    pub workflow: WorkflowSettings,
    /// File storage settings
    pub storage: StorageSettings,
    /// Integration settings
    pub integrations: IntegrationSettings,
    /// Custom settings (extensible)
    pub custom: HashMap<String, serde_json::Value>,
}

impl Default for TenantSettings {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            security: SecuritySettings::default(),
            features: FeatureFlags::default(),
            workflow: WorkflowSettings::default(),
            storage: StorageSettings::default(),
            integrations: IntegrationSettings::default(),
            custom: HashMap::new(),
        }
    }
}

/// General tenant settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeneralSettings {
    /// Default timezone for the tenant
    pub timezone: String,
    /// Default language for the tenant
    pub language: String,
    /// Date format preference
    pub date_format: String,
    /// Time format preference (12h/24h)
    pub time_format: String,
    /// Currency code
    pub currency: String,
    /// Allow user registration
    pub allow_user_registration: bool,
    /// Require email verification
    pub require_email_verification: bool,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            timezone: "UTC".to_string(),
            language: "en".to_string(),
            date_format: "YYYY-MM-DD".to_string(),
            time_format: "24h".to_string(),
            currency: "USD".to_string(),
            allow_user_registration: true,
            require_email_verification: true,
        }
    }
}

/// Security settings for the tenant
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SecuritySettings {
    /// Require MFA for all users
    pub require_mfa: bool,
    /// Password minimum length
    pub password_min_length: u8,
    /// Require password complexity
    pub password_require_complexity: bool,
    /// Session timeout in minutes
    pub session_timeout_minutes: u32,
    /// Maximum failed login attempts
    pub max_failed_login_attempts: u8,
    /// Account lockout duration in minutes
    pub account_lockout_minutes: u32,
    /// Allowed IP ranges (CIDR notation)
    pub allowed_ip_ranges: Vec<String>,
    /// Require HTTPS
    pub require_https: bool,
    /// Enable audit logging
    pub enable_audit_logging: bool,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            require_mfa: false,
            password_min_length: 8,
            password_require_complexity: true,
            session_timeout_minutes: 480, // 8 hours
            max_failed_login_attempts: 5,
            account_lockout_minutes: 15,
            allowed_ip_ranges: vec![],
            require_https: true,
            enable_audit_logging: true,
        }
    }
}

/// Feature flags for the tenant
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FeatureFlags {
    /// Workflow execution enabled
    pub workflows_enabled: bool,
    /// File management enabled
    pub files_enabled: bool,
    /// Plugin marketplace enabled
    pub plugins_enabled: bool,
    /// Analytics enabled
    pub analytics_enabled: bool,
    /// API access enabled
    pub api_enabled: bool,
    /// Webhooks enabled
    pub webhooks_enabled: bool,
    /// Advanced reporting enabled
    pub advanced_reporting: bool,
    /// Custom branding enabled
    pub custom_branding: bool,
    /// SSO enabled
    pub sso_enabled: bool,
    /// SCIM provisioning enabled
    pub scim_enabled: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            workflows_enabled: true,
            files_enabled: true,
            plugins_enabled: false,
            analytics_enabled: true,
            api_enabled: true,
            webhooks_enabled: false,
            advanced_reporting: false,
            custom_branding: false,
            sso_enabled: false,
            scim_enabled: false,
        }
    }
}

/// Workflow-specific settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowSettings {
    /// Maximum concurrent workflows
    pub max_concurrent_workflows: u32,
    /// Default workflow timeout in hours
    pub default_timeout_hours: u32,
    /// Maximum workflow execution time in hours
    pub max_execution_time_hours: u32,
    /// Enable workflow scheduling
    pub scheduling_enabled: bool,
    /// Workflow retention days
    pub retention_days: u32,
}

impl Default for WorkflowSettings {
    fn default() -> Self {
        Self {
            max_concurrent_workflows: 100,
            default_timeout_hours: 24,
            max_execution_time_hours: 168, // 7 days
            scheduling_enabled: true,
            retention_days: 90,
        }
    }
}

/// Storage settings for files
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StorageSettings {
    /// Maximum file size in bytes
    pub max_file_size_bytes: u64,
    /// Total storage quota in bytes
    pub storage_quota_bytes: u64,
    /// Allowed file types
    pub allowed_file_types: Vec<String>,
    /// File retention days
    pub retention_days: u32,
    /// Enable virus scanning
    pub virus_scanning_enabled: bool,
    /// Storage provider
    pub provider: StorageProvider,
}

impl Default for StorageSettings {
    fn default() -> Self {
        Self {
            max_file_size_bytes: 100 * 1024 * 1024,       // 100MB
            storage_quota_bytes: 10 * 1024 * 1024 * 1024, // 10GB
            allowed_file_types: vec![
                "pdf".to_string(),
                "doc".to_string(),
                "docx".to_string(),
                "txt".to_string(),
                "jpg".to_string(),
                "png".to_string(),
            ],
            retention_days: 365,
            virus_scanning_enabled: true,
            provider: StorageProvider::Local,
        }
    }
}

/// Storage provider options
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum StorageProvider {
    /// Local filesystem storage
    Local,
    /// Amazon S3
    S3,
    /// Google Cloud Storage
    Gcs,
    /// Azure Blob Storage
    Azure,
}

/// Integration settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IntegrationSettings {
    /// Webhook endpoints
    pub webhooks: Vec<WebhookConfig>,
    /// OAuth applications
    pub oauth_apps: Vec<OAuthAppConfig>,
    /// SAML configuration
    pub saml_config: Option<SamlConfig>,
    /// API rate limits
    pub api_rate_limits: ApiRateLimits,
}

impl Default for IntegrationSettings {
    fn default() -> Self {
        Self {
            webhooks: vec![],
            oauth_apps: vec![],
            saml_config: None,
            api_rate_limits: ApiRateLimits::default(),
        }
    }
}

/// Webhook configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookConfig {
    /// Webhook URL
    pub url: String,
    /// Events to subscribe to
    pub events: Vec<String>,
    /// Secret for signature verification
    pub secret: Option<String>,
    /// Whether the webhook is active
    pub is_active: bool,
}

/// OAuth application configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OAuthAppConfig {
    /// Application name
    pub name: String,
    /// Client ID
    pub client_id: String,
    /// Redirect URIs
    pub redirect_uris: Vec<String>,
    /// OAuth scopes
    pub scopes: Vec<String>,
    /// Whether the app is active
    pub is_active: bool,
}

/// SAML configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SamlConfig {
    /// Identity provider URL
    pub idp_url: String,
    /// Identity provider certificate
    pub idp_certificate: String,
    /// Service provider entity ID
    pub sp_entity_id: String,
    /// Assertion consumer service URL
    pub acs_url: String,
    /// Single logout URL
    pub slo_url: Option<String>,
}

/// API rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiRateLimits {
    /// Requests per minute
    pub requests_per_minute: u32,
    /// Burst capacity
    pub burst_capacity: u32,
}

impl Default for ApiRateLimits {
    fn default() -> Self {
        Self {
            requests_per_minute: 1000,
            burst_capacity: 100,
        }
    }
}

/// Subscription information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Subscription {
    /// Unique subscription identifier
    pub id: EntityId,
    /// Subscription plan
    pub plan: SubscriptionPlan,
    /// Subscription status
    pub status: SubscriptionStatus,
    /// Current billing period start
    pub current_period_start: Timestamp,
    /// Current billing period end
    pub current_period_end: Timestamp,
    /// Trial end date (if applicable)
    pub trial_end: Option<Timestamp>,
    /// External subscription ID (from payment provider)
    pub external_subscription_id: Option<String>,
    /// Subscription creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
}

/// Subscription plans
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionPlan {
    /// Free tier
    Free,
    /// Basic paid plan
    Basic,
    /// Professional plan
    Professional,
    /// Enterprise plan
    Enterprise,
    /// Custom enterprise plan
    Custom,
}

/// Subscription status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    /// Active subscription
    Active,
    /// Trialing subscription
    Trialing,
    /// Past due
    PastDue,
    /// Canceled
    Canceled,
    /// Unpaid
    Unpaid,
}

/// Tenant membership (user's relationship to a tenant)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TenantMembership {
    /// Unique membership identifier
    pub id: EntityId,
    /// User ID
    pub user_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User's role in the tenant
    pub role: MembershipRole,
    /// Membership status
    pub status: MembershipStatus,
    /// Invitation token (for pending invitations)
    pub invitation_token: Option<String>,
    /// Who invited this user
    pub invited_by: Option<EntityId>,
    /// Membership creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// When the invitation expires
    pub invitation_expires_at: Option<Timestamp>,
}

/// Membership roles within a tenant
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MembershipRole {
    /// Tenant owner (full access)
    Owner,
    /// Tenant administrator
    Admin,
    /// Regular member
    Member,
    /// Guest user (limited access)
    Guest,
}

/// Membership status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    /// Active membership
    Active,
    /// Pending invitation
    Pending,
    /// Suspended membership
    Suspended,
    /// Invitation expired
    Expired,
}

/// Invitation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct InviteUserRequest {
    /// Email address to invite
    #[validate(email)]
    pub email: String,
    /// Role to assign
    pub role: MembershipRole,
    /// Custom invitation message
    #[validate(length(max = 500))]
    pub message: Option<String>,
}

/// Invitation acceptance request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AcceptInvitationRequest {
    /// Invitation token
    pub token: String,
    /// User's display name
    #[validate(length(min = 1, max = 100))]
    pub display_name: String,
    /// User's password (for new users)
    #[validate(length(min = 8, max = 128))]
    pub password: Option<String>,
}

/// Tenant usage statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TenantUsage {
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Number of active users
    pub active_users: u32,
    /// Number of workflows executed this month
    pub workflows_executed: u32,
    /// Storage used in bytes
    pub storage_used_bytes: u64,
    /// API requests this month
    pub api_requests: u32,
    /// Last calculated timestamp
    pub calculated_at: Timestamp,
}

/// Tenant errors specific to tenant operations
#[derive(Debug, Clone, PartialEq)]
pub enum TenantError {
    /// Tenant not found
    TenantNotFound,
    /// Tenant slug already exists
    SlugAlreadyExists,
    /// Domain already exists
    DomainAlreadyExists,
    /// Subscription required
    SubscriptionRequired,
    /// Feature not available in current plan
    FeatureNotAvailable,
    /// Usage limit exceeded
    UsageLimitExceeded,
    /// User already member of tenant
    UserAlreadyMember,
    /// Invitation already exists
    InvitationAlreadyExists,
    /// Invitation expired
    InvitationExpired,
    /// Cannot leave tenant as owner
    CannotLeaveAsOwner,
    /// Invalid tenant settings
    InvalidSettings(String),
}

impl From<TenantError> for AdxError {
    fn from(tenant_error: TenantError) -> Self {
        match tenant_error {
            TenantError::TenantNotFound => AdxError::NotFound {
                resource_type: "Tenant".to_string(),
                resource_id: "unknown".to_string(),
            },
            TenantError::SlugAlreadyExists => AdxError::Conflict {
                message: "Tenant slug already exists".to_string(),
            },
            TenantError::DomainAlreadyExists => AdxError::Conflict {
                message: "Domain already exists".to_string(),
            },
            TenantError::SubscriptionRequired => AdxError::Authorization {
                message: "Active subscription required".to_string(),
            },
            TenantError::FeatureNotAvailable => AdxError::Authorization {
                message: "Feature not available in current subscription plan".to_string(),
            },
            TenantError::UsageLimitExceeded => AdxError::RateLimit {
                message: "Usage limit exceeded for current subscription plan".to_string(),
            },
            TenantError::UserAlreadyMember => AdxError::Conflict {
                message: "User is already a member of this tenant".to_string(),
            },
            TenantError::InvitationAlreadyExists => AdxError::Conflict {
                message: "Invitation already exists for this user".to_string(),
            },
            TenantError::InvitationExpired => AdxError::Validation {
                message: "Invitation has expired".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            TenantError::CannotLeaveAsOwner => AdxError::Validation {
                message: "Cannot leave tenant as the owner. Transfer ownership first".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            TenantError::InvalidSettings(msg) => AdxError::Validation {
                message: format!("Invalid tenant settings: {}", msg),
                field_errors: std::collections::HashMap::new(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_settings_default() {
        let settings = TenantSettings::default();
        assert_eq!(settings.general.timezone, "UTC");
        assert_eq!(settings.security.password_min_length, 8);
        assert!(settings.features.workflows_enabled);
        assert!(!settings.features.plugins_enabled);
    }

    #[test]
    fn test_membership_role_serialization() {
        let role = MembershipRole::Admin;
        let serialized = serde_json::to_string(&role).unwrap();
        assert_eq!(serialized, "\"admin\"");

        let deserialized: MembershipRole = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, MembershipRole::Admin);
    }

    #[test]
    fn test_tenant_error_conversion() {
        let tenant_error = TenantError::SlugAlreadyExists;
        let adx_error: AdxError = tenant_error.into();

        match adx_error {
            AdxError::Conflict { message } => {
                assert_eq!(message, "Tenant slug already exists");
            }
            _ => panic!("Expected Conflict error"),
        }
    }

    #[test]
    fn test_subscription_plan_serialization() {
        let plan = SubscriptionPlan::Professional;
        let serialized = serde_json::to_string(&plan).unwrap();
        assert_eq!(serialized, "\"professional\"");
    }

    #[test]
    fn test_storage_settings_default() {
        let settings = StorageSettings::default();
        assert_eq!(settings.max_file_size_bytes, 100 * 1024 * 1024);
        assert_eq!(settings.provider, StorageProvider::Local);
        assert!(settings.virus_scanning_enabled);
    }
}
