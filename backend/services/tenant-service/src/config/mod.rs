//! ADX CORE - Tenant Service Configuration
//!
//! Configuration management for the tenant service including database,
//! temporal, redis, and service-specific settings.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;

pub mod database;
pub mod redis;
pub mod server;
pub mod temporal;

pub use database::DatabaseConfig;
pub use redis::RedisConfig;
pub use server::ServerConfig;
pub use temporal::TemporalConfig;

/// Main configuration structure for the tenant service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration
    pub server: ServerConfig,
    /// Database configuration
    pub database: DatabaseConfig,
    /// Redis configuration
    pub redis: RedisConfig,
    /// Temporal configuration
    pub temporal: TemporalConfig,
    /// Email service configuration
    pub email: EmailConfig,
    /// Security configuration
    pub security: SecurityConfig,
    /// Rate limiting configuration
    pub rate_limiting: RateLimitingConfig,
    /// Billing configuration
    pub billing: BillingConfig,
    /// Audit configuration
    pub audit: AuditConfig,
    /// Storage configuration
    pub storage: StorageConfig,
    /// Notification configuration
    pub notifications: NotificationConfig,
    /// Feature flags
    pub features: FeatureFlags,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        Ok(Config {
            server: ServerConfig::from_env()?,
            database: DatabaseConfig::from_env()?,
            redis: RedisConfig::from_env()?,
            temporal: TemporalConfig::from_env()?,
            email: EmailConfig::from_env()?,
            security: SecurityConfig::from_env()?,
            rate_limiting: RateLimitingConfig::from_env()?,
            billing: BillingConfig::from_env()?,
            audit: AuditConfig::from_env()?,
            storage: StorageConfig::from_env()?,
            notifications: NotificationConfig::from_env()?,
            features: FeatureFlags::from_env()?,
        })
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<()> {
        self.server.validate()?;
        self.database.validate()?;
        self.redis.validate()?;
        self.temporal.validate()?;
        self.email.validate()?;
        self.security.validate()?;
        self.billing.validate()?;
        self.storage.validate()?;
        Ok(())
    }
}

/// Email service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    /// SMTP server host
    pub smtp_host: String,
    /// SMTP server port
    pub smtp_port: u16,
    /// SMTP username
    pub smtp_username: String,
    /// SMTP password
    pub smtp_password: String,
    /// Whether to use TLS
    pub use_tls: bool,
    /// Default from email address
    pub from_email: String,
    /// Default from name
    pub from_name: String,
    /// Template directory path
    pub template_dir: String,
    /// Rate limit (emails per minute)
    pub rate_limit: u32,
    /// Retry attempts for failed emails
    pub retry_attempts: u8,
    /// Timeout in seconds
    pub timeout_seconds: u32,
}

impl EmailConfig {
    pub fn from_env() -> Result<Self> {
        Ok(EmailConfig {
            smtp_host: env::var("SMTP_HOST").unwrap_or_else(|_| "localhost".to_string()),
            smtp_port: env::var("SMTP_PORT")
                .unwrap_or_else(|_| "587".to_string())
                .parse()?,
            smtp_username: env::var("SMTP_USERNAME").unwrap_or_default(),
            smtp_password: env::var("SMTP_PASSWORD").unwrap_or_default(),
            use_tls: env::var("SMTP_USE_TLS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            from_email: env::var("EMAIL_FROM_ADDRESS")
                .unwrap_or_else(|_| "noreply@adx-core.com".to_string()),
            from_name: env::var("EMAIL_FROM_NAME").unwrap_or_else(|_| "ADX CORE".to_string()),
            template_dir: env::var("EMAIL_TEMPLATE_DIR")
                .unwrap_or_else(|_| "templates/email".to_string()),
            rate_limit: env::var("EMAIL_RATE_LIMIT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            retry_attempts: env::var("EMAIL_RETRY_ATTEMPTS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            timeout_seconds: env::var("EMAIL_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.smtp_host.is_empty() {
            anyhow::bail!("SMTP host cannot be empty");
        }
        if self.from_email.is_empty() {
            anyhow::bail!("From email cannot be empty");
        }
        Ok(())
    }
}

/// Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// JWT secret key
    pub jwt_secret: String,
    /// JWT expiration time in seconds
    pub jwt_expiration: u64,
    /// Encryption key for sensitive data
    pub encryption_key: String,
    /// Password minimum length
    pub password_min_length: u8,
    /// Session timeout in seconds
    pub session_timeout: u64,
    /// Maximum login attempts
    pub max_login_attempts: u8,
    /// Login attempt window in seconds
    pub login_attempt_window: u64,
    /// Account lockout duration in seconds
    pub account_lockout_duration: u64,
    /// Whether to require email verification
    pub require_email_verification: bool,
    /// Whether to enable MFA
    pub enable_mfa: bool,
    /// CORS allowed origins
    pub cors_allowed_origins: Vec<String>,
    /// Trusted proxy IPs
    pub trusted_proxies: Vec<String>,
}

impl SecurityConfig {
    pub fn from_env() -> Result<Self> {
        let cors_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "*".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        let trusted_proxies = env::var("TRUSTED_PROXIES")
            .unwrap_or_default()
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string())
            .collect();

        Ok(SecurityConfig {
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "your-secret-key".to_string()),
            jwt_expiration: env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()?,
            encryption_key: env::var("ENCRYPTION_KEY")
                .unwrap_or_else(|_| "your-encryption-key".to_string()),
            password_min_length: env::var("PASSWORD_MIN_LENGTH")
                .unwrap_or_else(|_| "8".to_string())
                .parse()?,
            session_timeout: env::var("SESSION_TIMEOUT")
                .unwrap_or_else(|_| "28800".to_string())
                .parse()?, // 8 hours
            max_login_attempts: env::var("MAX_LOGIN_ATTEMPTS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            login_attempt_window: env::var("LOGIN_ATTEMPT_WINDOW")
                .unwrap_or_else(|_| "900".to_string())
                .parse()?, // 15 minutes
            account_lockout_duration: env::var("ACCOUNT_LOCKOUT_DURATION")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()?, // 1 hour
            require_email_verification: env::var("REQUIRE_EMAIL_VERIFICATION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_mfa: env::var("ENABLE_MFA")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            cors_allowed_origins: cors_origins,
            trusted_proxies,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.jwt_secret.len() < 32 {
            anyhow::bail!("JWT secret must be at least 32 characters long");
        }
        if self.encryption_key.len() < 32 {
            anyhow::bail!("Encryption key must be at least 32 characters long");
        }
        Ok(())
    }
}

/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitingConfig {
    /// Global rate limit (requests per minute)
    pub global_rate_limit: u32,
    /// Per-user rate limit (requests per minute)
    pub user_rate_limit: u32,
    /// Per-tenant rate limit (requests per minute)
    pub tenant_rate_limit: u32,
    /// API rate limit (requests per minute)
    pub api_rate_limit: u32,
    /// Authentication rate limit (attempts per minute)
    pub auth_rate_limit: u32,
    /// Rate limit window in seconds
    pub rate_limit_window: u64,
    /// Burst allowance
    pub burst_allowance: u32,
}

impl RateLimitingConfig {
    pub fn from_env() -> Result<Self> {
        Ok(RateLimitingConfig {
            global_rate_limit: env::var("GLOBAL_RATE_LIMIT")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()?,
            user_rate_limit: env::var("USER_RATE_LIMIT")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            tenant_rate_limit: env::var("TENANT_RATE_LIMIT")
                .unwrap_or_else(|_| "500".to_string())
                .parse()?,
            api_rate_limit: env::var("API_RATE_LIMIT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            auth_rate_limit: env::var("AUTH_RATE_LIMIT")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
            rate_limit_window: env::var("RATE_LIMIT_WINDOW")
                .unwrap_or_else(|_| "60".to_string())
                .parse()?,
            burst_allowance: env::var("BURST_ALLOWANCE")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
        })
    }
}

/// Billing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingConfig {
    /// Stripe secret key
    pub stripe_secret_key: String,
    /// Stripe webhook secret
    pub stripe_webhook_secret: String,
    /// Default currency
    pub default_currency: String,
    /// Trial period in days
    pub default_trial_days: u32,
    /// Grace period in days for overdue payments
    pub grace_period_days: u32,
    /// Billing webhook URL
    pub webhook_url: String,
    /// Invoice generation enabled
    pub invoice_generation_enabled: bool,
    /// Auto-collect payments
    pub auto_collect_payments: bool,
    /// Payment retry attempts
    pub payment_retry_attempts: u8,
    /// Payment retry delay in hours
    pub payment_retry_delay_hours: u32,
}

impl BillingConfig {
    pub fn from_env() -> Result<Self> {
        Ok(BillingConfig {
            stripe_secret_key: env::var("STRIPE_SECRET_KEY").unwrap_or_default(),
            stripe_webhook_secret: env::var("STRIPE_WEBHOOK_SECRET").unwrap_or_default(),
            default_currency: env::var("DEFAULT_CURRENCY").unwrap_or_else(|_| "USD".to_string()),
            default_trial_days: env::var("DEFAULT_TRIAL_DAYS")
                .unwrap_or_else(|_| "14".to_string())
                .parse()?,
            grace_period_days: env::var("GRACE_PERIOD_DAYS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            webhook_url: env::var("BILLING_WEBHOOK_URL")
                .unwrap_or_else(|_| "https://api.adx-core.com/webhooks/stripe".to_string()),
            invoice_generation_enabled: env::var("INVOICE_GENERATION_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            auto_collect_payments: env::var("AUTO_COLLECT_PAYMENTS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            payment_retry_attempts: env::var("PAYMENT_RETRY_ATTEMPTS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()?,
            payment_retry_delay_hours: env::var("PAYMENT_RETRY_DELAY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()?,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.stripe_secret_key.is_empty() {
            anyhow::bail!("Stripe secret key is required");
        }
        Ok(())
    }
}

/// Audit configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditConfig {
    /// Whether audit logging is enabled
    pub enabled: bool,
    /// Audit log retention in days
    pub retention_days: u32,
    /// Log sensitive operations
    pub log_sensitive_operations: bool,
    /// Log all database operations
    pub log_database_operations: bool,
    /// Log API requests
    pub log_api_requests: bool,
    /// Async audit logging
    pub async_logging: bool,
    /// Batch size for async logging
    pub batch_size: u32,
    /// Flush interval in seconds
    pub flush_interval: u32,
    /// Compliance frameworks to track
    pub compliance_frameworks: Vec<String>,
}

impl AuditConfig {
    pub fn from_env() -> Result<Self> {
        let frameworks = env::var("COMPLIANCE_FRAMEWORKS")
            .unwrap_or_else(|_| "GDPR,SOX,HIPAA".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        Ok(AuditConfig {
            enabled: env::var("AUDIT_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            retention_days: env::var("AUDIT_RETENTION_DAYS")
                .unwrap_or_else(|_| "365".to_string())
                .parse()?,
            log_sensitive_operations: env::var("AUDIT_LOG_SENSITIVE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            log_database_operations: env::var("AUDIT_LOG_DATABASE")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            log_api_requests: env::var("AUDIT_LOG_API")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            async_logging: env::var("AUDIT_ASYNC")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            batch_size: env::var("AUDIT_BATCH_SIZE")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            flush_interval: env::var("AUDIT_FLUSH_INTERVAL")
                .unwrap_or_else(|_| "30".to_string())
                .parse()?,
            compliance_frameworks: frameworks,
        })
    }
}

/// Storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    /// Storage provider (local, s3, gcs, azure)
    pub provider: String,
    /// S3 bucket name
    pub s3_bucket: String,
    /// S3 region
    pub s3_region: String,
    /// S3 access key
    pub s3_access_key: String,
    /// S3 secret key
    pub s3_secret_key: String,
    /// S3 endpoint (for S3-compatible services)
    pub s3_endpoint: Option<String>,
    /// Local storage path
    pub local_path: String,
    /// Maximum file size in MB
    pub max_file_size_mb: u64,
    /// Allowed file types
    pub allowed_file_types: Vec<String>,
    /// Virus scanning enabled
    pub virus_scanning_enabled: bool,
}

impl StorageConfig {
    pub fn from_env() -> Result<Self> {
        let allowed_types = env::var("ALLOWED_FILE_TYPES")
            .unwrap_or_else(|_| "jpg,jpeg,png,gif,pdf,doc,docx,xls,xlsx,txt,csv".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        Ok(StorageConfig {
            provider: env::var("STORAGE_PROVIDER").unwrap_or_else(|_| "local".to_string()),
            s3_bucket: env::var("S3_BUCKET").unwrap_or_default(),
            s3_region: env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
            s3_access_key: env::var("S3_ACCESS_KEY").unwrap_or_default(),
            s3_secret_key: env::var("S3_SECRET_KEY").unwrap_or_default(),
            s3_endpoint: env::var("S3_ENDPOINT").ok(),
            local_path: env::var("LOCAL_STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string()),
            max_file_size_mb: env::var("MAX_FILE_SIZE_MB")
                .unwrap_or_else(|_| "100".to_string())
                .parse()?,
            allowed_file_types: allowed_types,
            virus_scanning_enabled: env::var("VIRUS_SCANNING_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
        })
    }
}

/// Notification configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    /// Whether notifications are enabled
    pub enabled: bool,
    /// Slack webhook URL
    pub slack_webhook_url: Option<String>,
    /// Discord webhook URL
    pub discord_webhook_url: Option<String>,
    /// Microsoft Teams webhook URL
    pub teams_webhook_url: Option<String>,
    /// SMS provider (twilio, aws)
    pub sms_provider: Option<String>,
    /// Twilio account SID
    pub twilio_account_sid: Option<String>,
    /// Twilio auth token
    pub twilio_auth_token: Option<String>,
    /// Twilio phone number
    pub twilio_phone_number: Option<String>,
    /// Push notification service key
    pub push_service_key: Option<String>,
    /// Default notification channels
    pub default_channels: Vec<String>,
}

impl NotificationConfig {
    pub fn from_env() -> Result<Self> {
        let default_channels = env::var("DEFAULT_NOTIFICATION_CHANNELS")
            .unwrap_or_else(|_| "email".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        Ok(NotificationConfig {
            enabled: env::var("NOTIFICATIONS_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            slack_webhook_url: env::var("SLACK_WEBHOOK_URL").ok(),
            discord_webhook_url: env::var("DISCORD_WEBHOOK_URL").ok(),
            teams_webhook_url: env::var("TEAMS_WEBHOOK_URL").ok(),
            sms_provider: env::var("SMS_PROVIDER").ok(),
            twilio_account_sid: env::var("TWILIO_ACCOUNT_SID").ok(),
            twilio_auth_token: env::var("TWILIO_AUTH_TOKEN").ok(),
            twilio_phone_number: env::var("TWILIO_PHONE_NUMBER").ok(),
            push_service_key: env::var("PUSH_SERVICE_KEY").ok(),
            default_channels,
        })
    }
}

/// Feature flags configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlags {
    /// Enable user self-registration
    pub enable_self_registration: bool,
    /// Enable invitation system
    pub enable_invitations: bool,
    /// Enable billing system
    pub enable_billing: bool,
    /// Enable audit logging
    pub enable_audit_logging: bool,
    /// Enable real-time notifications
    pub enable_realtime_notifications: bool,
    /// Enable webhooks
    pub enable_webhooks: bool,
    /// Enable API rate limiting
    pub enable_rate_limiting: bool,
    /// Enable tenant isolation
    pub enable_tenant_isolation: bool,
    /// Enable advanced security features
    pub enable_advanced_security: bool,
    /// Enable compliance features
    pub enable_compliance: bool,
    /// Enable experimental features
    pub enable_experimental: bool,
}

impl FeatureFlags {
    pub fn from_env() -> Result<Self> {
        Ok(FeatureFlags {
            enable_self_registration: env::var("ENABLE_SELF_REGISTRATION")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
            enable_invitations: env::var("ENABLE_INVITATIONS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_billing: env::var("ENABLE_BILLING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_audit_logging: env::var("ENABLE_AUDIT_LOGGING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_realtime_notifications: env::var("ENABLE_REALTIME_NOTIFICATIONS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_webhooks: env::var("ENABLE_WEBHOOKS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_rate_limiting: env::var("ENABLE_RATE_LIMITING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_tenant_isolation: env::var("ENABLE_TENANT_ISOLATION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_advanced_security: env::var("ENABLE_ADVANCED_SECURITY")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_compliance: env::var("ENABLE_COMPLIANCE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enable_experimental: env::var("ENABLE_EXPERIMENTAL")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
        })
    }
}
