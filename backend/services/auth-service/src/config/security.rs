//! Security configuration for ADX CORE Authentication Service
//!
//! This module handles security-specific configuration including:
//! - Password policies
//! - Security headers
//! - Rate limiting settings
//! - Encryption settings
//! - Audit logging configuration

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Security configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityConfig {
    /// Password policy configuration
    pub password_policy: PasswordPolicy,

    /// Security headers configuration
    pub security_headers: SecurityHeaders,

    /// Session security configuration
    pub session_security: SessionSecurity,

    /// Encryption configuration
    pub encryption: EncryptionConfig,

    /// Audit logging configuration
    pub audit_logging: AuditLogging,

    /// Account lockout configuration
    pub account_lockout: AccountLockout,

    /// Two-factor authentication configuration
    pub two_factor_auth: TwoFactorAuthConfig,

    /// IP whitelist/blacklist configuration
    pub ip_filtering: IpFiltering,

    /// Device tracking configuration
    pub device_tracking: DeviceTracking,
}

/// Password policy configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PasswordPolicy {
    /// Minimum password length
    pub min_length: usize,

    /// Maximum password length
    pub max_length: usize,

    /// Require uppercase letters
    pub require_uppercase: bool,

    /// Require lowercase letters
    pub require_lowercase: bool,

    /// Require numeric characters
    pub require_numeric: bool,

    /// Require special characters
    pub require_special_chars: bool,

    /// Forbidden characters
    pub forbidden_chars: Vec<char>,

    /// Minimum password strength score (0-4, using zxcvbn)
    pub min_strength_score: u8,

    /// Password history length (prevent reuse)
    pub history_length: usize,

    /// Password expiration period
    pub expiration_days: Option<u32>,

    /// Warning days before expiration
    pub expiration_warning_days: u32,

    /// Common password blacklist check
    pub check_common_passwords: bool,

    /// Check against user information (name, email, etc.)
    pub check_user_info: bool,
}

/// Security headers configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecurityHeaders {
    /// Enable strict transport security
    pub enable_hsts: bool,

    /// HSTS max age in seconds
    pub hsts_max_age: u32,

    /// Include HSTS subdomains
    pub hsts_include_subdomains: bool,

    /// HSTS preload
    pub hsts_preload: bool,

    /// Content Security Policy
    pub content_security_policy: Option<String>,

    /// X-Frame-Options
    pub x_frame_options: String,

    /// X-Content-Type-Options
    pub x_content_type_options: String,

    /// X-XSS-Protection
    pub x_xss_protection: String,

    /// Referrer Policy
    pub referrer_policy: String,

    /// Permissions Policy
    pub permissions_policy: Option<String>,
}

/// Session security configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SessionSecurity {
    /// Session cookie name
    pub cookie_name: String,

    /// Session cookie domain
    pub cookie_domain: Option<String>,

    /// Session cookie path
    pub cookie_path: String,

    /// Session cookie secure flag
    pub cookie_secure: bool,

    /// Session cookie HTTP-only flag
    pub cookie_http_only: bool,

    /// Session cookie SameSite attribute
    pub cookie_same_site: SameSitePolicy,

    /// Session timeout
    pub session_timeout: Duration,

    /// Idle session timeout
    pub idle_timeout: Duration,

    /// Maximum concurrent sessions per user
    pub max_concurrent_sessions: u32,

    /// Enable session regeneration on privilege change
    pub regenerate_on_privilege_change: bool,

    /// Session fixation protection
    pub enable_fixation_protection: bool,
}

/// SameSite cookie policy
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum SameSitePolicy {
    Strict,
    Lax,
    None,
}

/// Encryption configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EncryptionConfig {
    /// Encryption algorithm for sensitive data
    pub algorithm: String,

    /// Key derivation function
    pub key_derivation: KeyDerivationConfig,

    /// Encryption key rotation period
    pub key_rotation_period: Duration,

    /// Number of previous keys to keep for decryption
    pub key_history_length: usize,

    /// Enable encryption at rest
    pub encrypt_at_rest: bool,

    /// Fields to encrypt in database
    pub encrypted_fields: Vec<String>,
}

/// Key derivation configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct KeyDerivationConfig {
    /// Key derivation algorithm (PBKDF2, Argon2, scrypt)
    pub algorithm: String,

    /// Number of iterations (for PBKDF2)
    pub iterations: Option<u32>,

    /// Memory cost (for Argon2)
    pub memory_cost: Option<u32>,

    /// Time cost (for Argon2)
    pub time_cost: Option<u32>,

    /// Parallelism (for Argon2)
    pub parallelism: Option<u32>,

    /// Salt length in bytes
    pub salt_length: usize,
}

/// Audit logging configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuditLogging {
    /// Enable audit logging
    pub enabled: bool,

    /// Log successful authentication attempts
    pub log_successful_auth: bool,

    /// Log failed authentication attempts
    pub log_failed_auth: bool,

    /// Log password changes
    pub log_password_changes: bool,

    /// Log permission changes
    pub log_permission_changes: bool,

    /// Log session events
    pub log_session_events: bool,

    /// Log rate limiting events
    pub log_rate_limiting: bool,

    /// Log data access events
    pub log_data_access: bool,

    /// Audit log retention period
    pub retention_period: Duration,

    /// Audit log format (JSON, CEF, etc.)
    pub log_format: String,

    /// Include request metadata
    pub include_request_metadata: bool,

    /// Include response metadata
    pub include_response_metadata: bool,

    /// Sensitive fields to redact
    pub redacted_fields: Vec<String>,
}

/// Account lockout configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AccountLockout {
    /// Enable account lockout
    pub enabled: bool,

    /// Maximum failed login attempts before lockout
    pub max_failed_attempts: u32,

    /// Lockout duration
    pub lockout_duration: Duration,

    /// Reset failed attempts counter after
    pub reset_attempts_after: Duration,

    /// Progressive lockout (increase duration with each lockout)
    pub progressive_lockout: bool,

    /// Maximum lockout duration for progressive lockout
    pub max_lockout_duration: Duration,

    /// Notify user of lockout
    pub notify_on_lockout: bool,

    /// Notify admin of lockout
    pub notify_admin_on_lockout: bool,
}

/// Two-factor authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TwoFactorAuthConfig {
    /// Enable 2FA requirement for all users
    pub required_for_all: bool,

    /// Enable 2FA requirement for admin users
    pub required_for_admin: bool,

    /// Grace period for 2FA setup
    pub setup_grace_period: Duration,

    /// TOTP settings
    pub totp: TotpConfig,

    /// SMS settings
    pub sms: SmsConfig,

    /// Email settings
    pub email: EmailConfig,

    /// Backup codes settings
    pub backup_codes: BackupCodesConfig,
}

/// TOTP configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TotpConfig {
    /// Enable TOTP
    pub enabled: bool,

    /// TOTP issuer name
    pub issuer: String,

    /// TOTP period in seconds
    pub period: u32,

    /// TOTP digits
    pub digits: u32,

    /// TOTP algorithm
    pub algorithm: String,

    /// Window size for validation
    pub window: u32,
}

/// SMS 2FA configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SmsConfig {
    /// Enable SMS 2FA
    pub enabled: bool,

    /// SMS code length
    pub code_length: u32,

    /// SMS code expiration
    pub code_expiration: Duration,

    /// Maximum SMS attempts per period
    pub max_attempts_per_period: u32,

    /// SMS rate limiting period
    pub rate_limit_period: Duration,
}

/// Email 2FA configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmailConfig {
    /// Enable email 2FA
    pub enabled: bool,

    /// Email code length
    pub code_length: u32,

    /// Email code expiration
    pub code_expiration: Duration,

    /// Maximum email attempts per period
    pub max_attempts_per_period: u32,

    /// Email rate limiting period
    pub rate_limit_period: Duration,
}

/// Backup codes configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BackupCodesConfig {
    /// Enable backup codes
    pub enabled: bool,

    /// Number of backup codes to generate
    pub count: u32,

    /// Backup code length
    pub code_length: u32,

    /// Allow regeneration of backup codes
    pub allow_regeneration: bool,
}

/// IP filtering configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IpFiltering {
    /// Enable IP filtering
    pub enabled: bool,

    /// IP whitelist
    pub whitelist: Vec<String>,

    /// IP blacklist
    pub blacklist: Vec<String>,

    /// Enable geolocation blocking
    pub enable_geolocation_blocking: bool,

    /// Blocked countries
    pub blocked_countries: Vec<String>,

    /// Enable VPN/Proxy detection
    pub block_vpn_proxy: bool,

    /// Enable suspicious IP detection
    pub enable_suspicious_ip_detection: bool,
}

/// Device tracking configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceTracking {
    /// Enable device tracking
    pub enabled: bool,

    /// Device fingerprinting
    pub enable_fingerprinting: bool,

    /// Require device verification for new devices
    pub require_verification_for_new_devices: bool,

    /// Device trust duration
    pub device_trust_duration: Duration,

    /// Maximum trusted devices per user
    pub max_trusted_devices: u32,

    /// Notify on new device login
    pub notify_on_new_device: bool,
}

impl SecurityConfig {
    /// Create a new security configuration with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate security configuration
    pub fn validate(&self) -> Result<()> {
        // Validate password policy
        self.password_policy.validate()?;

        // Validate account lockout
        if self.account_lockout.enabled {
            if self.account_lockout.max_failed_attempts == 0 {
                anyhow::bail!("Maximum failed attempts must be greater than 0");
            }

            if self.account_lockout.lockout_duration.as_secs() == 0 {
                anyhow::bail!("Lockout duration must be greater than 0");
            }
        }

        // Validate 2FA configuration
        if self.two_factor_auth.totp.enabled {
            if self.two_factor_auth.totp.period == 0 {
                anyhow::bail!("TOTP period must be greater than 0");
            }

            if self.two_factor_auth.totp.digits == 0 {
                anyhow::bail!("TOTP digits must be greater than 0");
            }
        }

        // Validate session security
        if self.session_security.session_timeout.as_secs() == 0 {
            anyhow::bail!("Session timeout must be greater than 0");
        }

        if self.session_security.max_concurrent_sessions == 0 {
            anyhow::bail!("Maximum concurrent sessions must be greater than 0");
        }

        Ok(())
    }

    /// Get HSTS header value
    pub fn get_hsts_header(&self) -> Option<String> {
        if !self.security_headers.enable_hsts {
            return None;
        }

        let mut header = format!("max-age={}", self.security_headers.hsts_max_age);

        if self.security_headers.hsts_include_subdomains {
            header.push_str("; includeSubDomains");
        }

        if self.security_headers.hsts_preload {
            header.push_str("; preload");
        }

        Some(header)
    }
}

impl PasswordPolicy {
    /// Validate password policy configuration
    pub fn validate(&self) -> Result<()> {
        if self.min_length == 0 {
            anyhow::bail!("Minimum password length must be greater than 0");
        }

        if self.max_length <= self.min_length {
            anyhow::bail!("Maximum password length must be greater than minimum length");
        }

        if self.min_strength_score > 4 {
            anyhow::bail!("Minimum strength score must be between 0 and 4");
        }

        Ok(())
    }
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            password_policy: PasswordPolicy::default(),
            security_headers: SecurityHeaders::default(),
            session_security: SessionSecurity::default(),
            encryption: EncryptionConfig::default(),
            audit_logging: AuditLogging::default(),
            account_lockout: AccountLockout::default(),
            two_factor_auth: TwoFactorAuthConfig::default(),
            ip_filtering: IpFiltering::default(),
            device_tracking: DeviceTracking::default(),
        }
    }
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 8,
            max_length: 128,
            require_uppercase: true,
            require_lowercase: true,
            require_numeric: true,
            require_special_chars: true,
            forbidden_chars: vec![],
            min_strength_score: 2,
            history_length: 5,
            expiration_days: None,
            expiration_warning_days: 7,
            check_common_passwords: true,
            check_user_info: true,
        }
    }
}

impl Default for SecurityHeaders {
    fn default() -> Self {
        Self {
            enable_hsts: true,
            hsts_max_age: 31536000, // 1 year
            hsts_include_subdomains: true,
            hsts_preload: false,
            content_security_policy: Some("default-src 'self'".to_string()),
            x_frame_options: "DENY".to_string(),
            x_content_type_options: "nosniff".to_string(),
            x_xss_protection: "1; mode=block".to_string(),
            referrer_policy: "strict-origin-when-cross-origin".to_string(),
            permissions_policy: None,
        }
    }
}

impl Default for SessionSecurity {
    fn default() -> Self {
        Self {
            cookie_name: "adx_session".to_string(),
            cookie_domain: None,
            cookie_path: "/".to_string(),
            cookie_secure: true,
            cookie_http_only: true,
            cookie_same_site: SameSitePolicy::Strict,
            session_timeout: Duration::from_secs(3600), // 1 hour
            idle_timeout: Duration::from_secs(1800),    // 30 minutes
            max_concurrent_sessions: 5,
            regenerate_on_privilege_change: true,
            enable_fixation_protection: true,
        }
    }
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            algorithm: "AES-256-GCM".to_string(),
            key_derivation: KeyDerivationConfig::default(),
            key_rotation_period: Duration::from_secs(86400 * 90), // 90 days
            key_history_length: 3,
            encrypt_at_rest: true,
            encrypted_fields: vec![
                "password_hash".to_string(),
                "email".to_string(),
                "phone".to_string(),
            ],
        }
    }
}

impl Default for KeyDerivationConfig {
    fn default() -> Self {
        Self {
            algorithm: "Argon2id".to_string(),
            iterations: None,
            memory_cost: Some(65536), // 64 MB
            time_cost: Some(2),
            parallelism: Some(1),
            salt_length: 32,
        }
    }
}

impl Default for AuditLogging {
    fn default() -> Self {
        Self {
            enabled: true,
            log_successful_auth: true,
            log_failed_auth: true,
            log_password_changes: true,
            log_permission_changes: true,
            log_session_events: true,
            log_rate_limiting: true,
            log_data_access: false,
            retention_period: Duration::from_secs(86400 * 365), // 1 year
            log_format: "JSON".to_string(),
            include_request_metadata: true,
            include_response_metadata: false,
            redacted_fields: vec![
                "password".to_string(),
                "token".to_string(),
                "secret".to_string(),
            ],
        }
    }
}

impl Default for AccountLockout {
    fn default() -> Self {
        Self {
            enabled: true,
            max_failed_attempts: 5,
            lockout_duration: Duration::from_secs(900), // 15 minutes
            reset_attempts_after: Duration::from_secs(3600), // 1 hour
            progressive_lockout: true,
            max_lockout_duration: Duration::from_secs(86400), // 24 hours
            notify_on_lockout: true,
            notify_admin_on_lockout: false,
        }
    }
}

impl Default for TwoFactorAuthConfig {
    fn default() -> Self {
        Self {
            required_for_all: false,
            required_for_admin: true,
            setup_grace_period: Duration::from_secs(86400 * 7), // 7 days
            totp: TotpConfig::default(),
            sms: SmsConfig::default(),
            email: EmailConfig::default(),
            backup_codes: BackupCodesConfig::default(),
        }
    }
}

impl Default for TotpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            issuer: "ADX CORE".to_string(),
            period: 30,
            digits: 6,
            algorithm: "SHA1".to_string(),
            window: 1,
        }
    }
}

impl Default for SmsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            code_length: 6,
            code_expiration: Duration::from_secs(300), // 5 minutes
            max_attempts_per_period: 3,
            rate_limit_period: Duration::from_secs(3600), // 1 hour
        }
    }
}

impl Default for EmailConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            code_length: 6,
            code_expiration: Duration::from_secs(600), // 10 minutes
            max_attempts_per_period: 3,
            rate_limit_period: Duration::from_secs(3600), // 1 hour
        }
    }
}

impl Default for BackupCodesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            count: 10,
            code_length: 8,
            allow_regeneration: true,
        }
    }
}

impl Default for IpFiltering {
    fn default() -> Self {
        Self {
            enabled: false,
            whitelist: vec![],
            blacklist: vec![],
            enable_geolocation_blocking: false,
            blocked_countries: vec![],
            block_vpn_proxy: false,
            enable_suspicious_ip_detection: false,
        }
    }
}

impl Default for DeviceTracking {
    fn default() -> Self {
        Self {
            enabled: true,
            enable_fingerprinting: true,
            require_verification_for_new_devices: true,
            device_trust_duration: Duration::from_secs(86400 * 30), // 30 days
            max_trusted_devices: 10,
            notify_on_new_device: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_config_default() {
        let config = SecurityConfig::default();
        assert!(config.validate().is_ok());
        assert!(config.password_policy.min_length > 0);
        assert!(config.account_lockout.enabled);
    }

    #[test]
    fn test_password_policy_validation() {
        let mut policy = PasswordPolicy::default();

        // Test invalid min length
        policy.min_length = 0;
        assert!(policy.validate().is_err());

        // Test invalid max length
        policy.min_length = 8;
        policy.max_length = 4;
        assert!(policy.validate().is_err());

        // Test invalid strength score
        policy.max_length = 128;
        policy.min_strength_score = 5;
        assert!(policy.validate().is_err());
    }

    #[test]
    fn test_hsts_header_generation() {
        let config = SecurityConfig::default();
        let header = config.get_hsts_header().unwrap();
        assert!(header.contains("max-age="));
        assert!(header.contains("includeSubDomains"));
    }

    #[test]
    fn test_account_lockout_validation() {
        let mut config = SecurityConfig::default();

        // Test invalid max attempts
        config.account_lockout.max_failed_attempts = 0;
        assert!(config.validate().is_err());

        // Test invalid lockout duration
        config.account_lockout.max_failed_attempts = 5;
        config.account_lockout.lockout_duration = Duration::from_secs(0);
        assert!(config.validate().is_err());
    }
}
