//! ADX CORE - Tenant Model
//!
//! Comprehensive tenant data structures for multi-tenant platform management

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::models::{EntityMetadata, Model, ValidationResult};
use crate::{impl_model, impl_tenant_scoped};

/// Tenant status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "tenant_status", rename_all = "lowercase")]
pub enum TenantStatus {
    /// Tenant is being created/provisioned
    Provisioning,
    /// Tenant is active and operational
    Active,
    /// Tenant is temporarily suspended
    Suspended,
    /// Tenant is in the process of being deleted
    Deleting,
    /// Tenant has been deleted
    Deleted,
    /// Tenant trial has expired
    TrialExpired,
    /// Tenant payment is overdue
    PaymentOverdue,
}

impl Default for TenantStatus {
    fn default() -> Self {
        Self::Provisioning
    }
}

/// Tenant subscription tier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "subscription_tier", rename_all = "lowercase")]
pub enum SubscriptionTier {
    /// Free tier with basic features
    Free,
    /// Starter tier for small teams
    Starter,
    /// Professional tier for growing businesses
    Professional,
    /// Enterprise tier for large organizations
    Enterprise,
    /// Custom tier with specific requirements
    Custom,
}

impl Default for SubscriptionTier {
    fn default() -> Self {
        Self::Free
    }
}

/// Tenant region for data residency
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "tenant_region", rename_all = "lowercase")]
pub enum TenantRegion {
    /// United States
    Us,
    /// European Union
    Eu,
    /// Asia Pacific
    Apac,
    /// Canada
    Canada,
    /// United Kingdom
    Uk,
    /// Australia
    Australia,
    /// Custom region
    Custom(String),
}

impl Default for TenantRegion {
    fn default() -> Self {
        Self::Us
    }
}

/// Core tenant entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tenant {
    #[serde(flatten)]
    pub metadata: EntityMetadata,

    /// Unique tenant slug for URLs and identification
    #[sqlx(rename = "slug")]
    pub slug: String,

    /// Display name of the tenant organization
    #[sqlx(rename = "name")]
    pub name: String,

    /// Optional description of the tenant
    #[sqlx(rename = "description")]
    pub description: Option<String>,

    /// Current status of the tenant
    #[sqlx(rename = "status")]
    pub status: TenantStatus,

    /// Subscription tier
    #[sqlx(rename = "subscription_tier")]
    pub subscription_tier: SubscriptionTier,

    /// Data residency region
    #[sqlx(rename = "region")]
    pub region: TenantRegion,

    /// Primary domain for the tenant (optional)
    #[sqlx(rename = "domain")]
    pub domain: Option<String>,

    /// Logo URL
    #[sqlx(rename = "logo_url")]
    pub logo_url: Option<String>,

    /// Website URL
    #[sqlx(rename = "website_url")]
    pub website_url: Option<String>,

    /// Primary contact email
    #[sqlx(rename = "contact_email")]
    pub contact_email: String,

    /// Phone number
    #[sqlx(rename = "phone")]
    pub phone: Option<String>,

    /// Address information (JSON)
    #[sqlx(rename = "address", try_from = "Option<sqlx::types::Json<Address>>")]
    pub address: Option<Address>,

    /// Billing information reference
    #[sqlx(rename = "billing_customer_id")]
    pub billing_customer_id: Option<String>,

    /// Trial end date (if applicable)
    #[sqlx(rename = "trial_ends_at")]
    pub trial_ends_at: Option<DateTime<Utc>>,

    /// Subscription end date
    #[sqlx(rename = "subscription_ends_at")]
    pub subscription_ends_at: Option<DateTime<Utc>>,

    /// Tenant-specific settings (JSON)
    #[sqlx(
        rename = "settings",
        try_from = "Option<sqlx::types::Json<TenantSettings>>"
    )]
    pub settings: Option<TenantSettings>,

    /// Custom metadata (JSON)
    #[sqlx(
        rename = "metadata_json",
        try_from = "Option<sqlx::types::Json<HashMap<String, serde_json::Value>>>"
    )]
    pub metadata_json: Option<HashMap<String, serde_json::Value>>,

    /// Resource limits (JSON)
    #[sqlx(
        rename = "limits",
        try_from = "Option<sqlx::types::Json<TenantLimits>>"
    )]
    pub limits: Option<TenantLimits>,

    /// Feature flags (JSON)
    #[sqlx(
        rename = "features",
        try_from = "Option<sqlx::types::Json<TenantFeatures>>"
    )]
    pub features: Option<TenantFeatures>,

    /// Timezone
    #[sqlx(rename = "timezone")]
    pub timezone: Option<String>,

    /// Locale/language
    #[sqlx(rename = "locale")]
    pub locale: Option<String>,

    /// Parent tenant ID (for sub-tenants)
    #[sqlx(rename = "parent_tenant_id")]
    pub parent_tenant_id: Option<Uuid>,

    /// Deletion scheduled date
    #[sqlx(rename = "deleted_at")]
    pub deleted_at: Option<DateTime<Utc>>,

    /// Last activity timestamp
    #[sqlx(rename = "last_activity_at")]
    pub last_activity_at: Option<DateTime<Utc>>,
}

impl_model!(Tenant, Uuid);

impl Tenant {
    pub fn id(&self) -> Uuid {
        self.metadata.id
    }

    pub fn is_active(&self) -> bool {
        matches!(self.status, TenantStatus::Active)
    }

    pub fn is_trial(&self) -> bool {
        self.trial_ends_at.is_some() && self.trial_ends_at.map_or(false, |end| end > Utc::now())
    }

    pub fn is_trial_expired(&self) -> bool {
        self.trial_ends_at.map_or(false, |end| end <= Utc::now())
    }

    pub fn is_subscription_active(&self) -> bool {
        self.subscription_ends_at
            .map_or(true, |end| end > Utc::now())
    }

    pub fn can_access_feature(&self, feature: &str) -> bool {
        self.features
            .as_ref()
            .and_then(|f| f.enabled_features.get(feature))
            .copied()
            .unwrap_or(false)
    }

    pub fn get_limit(&self, resource: &str) -> Option<u64> {
        self.limits.as_ref().and_then(|l| l.get_limit(resource))
    }
}

/// Address information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub street: String,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
}

/// Tenant-specific settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantSettings {
    /// Allow user self-registration
    pub allow_user_registration: bool,
    /// Require email verification
    pub require_email_verification: bool,
    /// Enable two-factor authentication
    pub enable_2fa: bool,
    /// Require 2FA for all users
    pub require_2fa: bool,
    /// Session timeout in minutes
    pub session_timeout_minutes: u32,
    /// Password policy settings
    pub password_policy: PasswordPolicy,
    /// Branding settings
    pub branding: BrandingSettings,
    /// Integration settings
    pub integrations: IntegrationSettings,
    /// Notification settings
    pub notifications: NotificationSettings,
    /// Data retention settings
    pub data_retention: DataRetentionSettings,
}

impl Default for TenantSettings {
    fn default() -> Self {
        Self {
            allow_user_registration: false,
            require_email_verification: true,
            enable_2fa: true,
            require_2fa: false,
            session_timeout_minutes: 480, // 8 hours
            password_policy: PasswordPolicy::default(),
            branding: BrandingSettings::default(),
            integrations: IntegrationSettings::default(),
            notifications: NotificationSettings::default(),
            data_retention: DataRetentionSettings::default(),
        }
    }
}

/// Password policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordPolicy {
    pub min_length: u8,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special_chars: bool,
    pub max_age_days: Option<u32>,
    pub history_count: u8,
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 8,
            require_uppercase: true,
            require_lowercase: true,
            require_numbers: true,
            require_special_chars: true,
            max_age_days: Some(90),
            history_count: 5,
        }
    }
}

/// Branding settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandingSettings {
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub logo_url: Option<String>,
    pub favicon_url: Option<String>,
    pub custom_css: Option<String>,
    pub email_header_logo: Option<String>,
    pub email_footer_text: Option<String>,
}

impl Default for BrandingSettings {
    fn default() -> Self {
        Self {
            primary_color: None,
            secondary_color: None,
            logo_url: None,
            favicon_url: None,
            custom_css: None,
            email_header_logo: None,
            email_footer_text: None,
        }
    }
}

/// Integration settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationSettings {
    pub sso_enabled: bool,
    pub saml_settings: Option<SamlSettings>,
    pub oauth_providers: Vec<OAuthProvider>,
    pub webhook_settings: WebhookSettings,
    pub api_settings: ApiSettings,
}

impl Default for IntegrationSettings {
    fn default() -> Self {
        Self {
            sso_enabled: false,
            saml_settings: None,
            oauth_providers: Vec::new(),
            webhook_settings: WebhookSettings::default(),
            api_settings: ApiSettings::default(),
        }
    }
}

/// SAML configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamlSettings {
    pub entity_id: String,
    pub sso_url: String,
    pub x509_cert: String,
    pub auto_provision_users: bool,
    pub default_role: String,
}

/// OAuth provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthProvider {
    pub provider: String,
    pub client_id: String,
    pub client_secret: String, // This should be encrypted
    pub enabled: bool,
    pub auto_provision_users: bool,
    pub default_role: String,
}

/// Webhook settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookSettings {
    pub enabled: bool,
    pub endpoints: Vec<WebhookEndpoint>,
    pub retry_attempts: u8,
    pub timeout_seconds: u32,
}

impl Default for WebhookSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoints: Vec::new(),
            retry_attempts: 3,
            timeout_seconds: 30,
        }
    }
}

/// Webhook endpoint configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEndpoint {
    pub url: String,
    pub events: Vec<String>,
    pub secret: String, // This should be encrypted
    pub enabled: bool,
}

/// API settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSettings {
    pub rate_limit_enabled: bool,
    pub rate_limit_requests_per_minute: u32,
    pub api_key_required: bool,
    pub cors_enabled: bool,
    pub cors_origins: Vec<String>,
}

impl Default for ApiSettings {
    fn default() -> Self {
        Self {
            rate_limit_enabled: true,
            rate_limit_requests_per_minute: 1000,
            api_key_required: false,
            cors_enabled: true,
            cors_origins: vec!["*".to_string()],
        }
    }
}

/// Notification settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub email_enabled: bool,
    pub sms_enabled: bool,
    pub in_app_enabled: bool,
    pub webhook_enabled: bool,
    pub email_templates: HashMap<String, String>,
    pub default_from_email: Option<String>,
    pub default_from_name: Option<String>,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            email_enabled: true,
            sms_enabled: false,
            in_app_enabled: true,
            webhook_enabled: false,
            email_templates: HashMap::new(),
            default_from_email: None,
            default_from_name: None,
        }
    }
}

/// Data retention settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataRetentionSettings {
    pub audit_logs_retention_days: u32,
    pub user_activity_retention_days: u32,
    pub file_retention_days: Option<u32>,
    pub workflow_history_retention_days: u32,
    pub auto_delete_inactive_users_days: Option<u32>,
}

impl Default for DataRetentionSettings {
    fn default() -> Self {
        Self {
            audit_logs_retention_days: 365,
            user_activity_retention_days: 90,
            file_retention_days: None,
            workflow_history_retention_days: 180,
            auto_delete_inactive_users_days: None,
        }
    }
}

/// Tenant resource limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantLimits {
    pub max_users: Option<u64>,
    pub max_storage_gb: Option<u64>,
    pub max_api_requests_per_hour: Option<u64>,
    pub max_workflows_per_month: Option<u64>,
    pub max_file_size_mb: Option<u64>,
    pub max_files_per_user: Option<u64>,
    pub custom_limits: HashMap<String, u64>,
}

impl TenantLimits {
    pub fn get_limit(&self, resource: &str) -> Option<u64> {
        match resource {
            "users" => self.max_users,
            "storage_gb" => self.max_storage_gb,
            "api_requests_per_hour" => self.max_api_requests_per_hour,
            "workflows_per_month" => self.max_workflows_per_month,
            "file_size_mb" => self.max_file_size_mb,
            "files_per_user" => self.max_files_per_user,
            _ => self.custom_limits.get(resource).copied(),
        }
    }
}

impl Default for TenantLimits {
    fn default() -> Self {
        Self {
            max_users: Some(10),
            max_storage_gb: Some(1),
            max_api_requests_per_hour: Some(1000),
            max_workflows_per_month: Some(100),
            max_file_size_mb: Some(10),
            max_files_per_user: Some(100),
            custom_limits: HashMap::new(),
        }
    }
}

/// Tenant feature flags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantFeatures {
    pub enabled_features: HashMap<String, bool>,
    pub feature_limits: HashMap<String, u64>,
}

impl Default for TenantFeatures {
    fn default() -> Self {
        let mut enabled_features = HashMap::new();
        enabled_features.insert("basic_workflows".to_string(), true);
        enabled_features.insert("file_management".to_string(), true);
        enabled_features.insert("user_management".to_string(), true);
        enabled_features.insert("api_access".to_string(), true);

        Self {
            enabled_features,
            feature_limits: HashMap::new(),
        }
    }
}

/// Create tenant request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTenantRequest {
    #[validate(length(min = 2, max = 50))]
    pub slug: String,

    #[validate(length(min = 1, max = 100))]
    pub name: String,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub subscription_tier: Option<SubscriptionTier>,
    pub region: Option<TenantRegion>,

    #[validate(url)]
    pub domain: Option<String>,

    #[validate(email)]
    pub contact_email: String,

    #[validate(phone)]
    pub phone: Option<String>,

    pub address: Option<Address>,
    pub settings: Option<TenantSettings>,
    pub limits: Option<TenantLimits>,
    pub features: Option<TenantFeatures>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub parent_tenant_id: Option<Uuid>,
}

/// Update tenant request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTenantRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,

    #[validate(length(max = 500))]
    pub description: Option<String>,

    pub status: Option<TenantStatus>,
    pub subscription_tier: Option<SubscriptionTier>,

    #[validate(url)]
    pub domain: Option<String>,

    #[validate(url)]
    pub logo_url: Option<String>,

    #[validate(url)]
    pub website_url: Option<String>,

    #[validate(email)]
    pub contact_email: Option<String>,

    #[validate(phone)]
    pub phone: Option<String>,

    pub address: Option<Address>,
    pub settings: Option<TenantSettings>,
    pub limits: Option<TenantLimits>,
    pub features: Option<TenantFeatures>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
}

/// Tenant usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantUsage {
    pub tenant_id: Uuid,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub user_count: u64,
    pub active_user_count: u64,
    pub storage_used_gb: f64,
    pub api_requests: u64,
    pub workflows_executed: u64,
    pub files_stored: u64,
    pub bandwidth_gb: f64,
    pub compute_hours: f64,
    pub custom_metrics: HashMap<String, f64>,
}

/// Tenant summary for listings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantSummary {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: TenantStatus,
    pub subscription_tier: SubscriptionTier,
    pub region: TenantRegion,
    pub user_count: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub last_activity_at: Option<DateTime<Utc>>,
}

/// Tenant activity event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantActivity {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub event_type: String,
    pub event_data: serde_json::Value,
    pub user_id: Option<Uuid>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Tenant provisioning status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvisioningStatus {
    pub tenant_id: Uuid,
    pub status: TenantStatus,
    pub progress_percentage: u8,
    pub current_step: String,
    pub steps_completed: Vec<String>,
    pub steps_remaining: Vec<String>,
    pub error_message: Option<String>,
    pub estimated_completion: Option<DateTime<Utc>>,
}
