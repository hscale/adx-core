//! User model for ADX CORE Authentication Service
//!
//! This module defines the User entity and related data structures for user management,
//! including user profiles, preferences, and authentication-related information.

use super::{EntityMetadata, Status, VerificationStatus};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use uuid::Uuid;
use validator::{Validate, ValidationError};

/// User entity representing a user in the system
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    /// User metadata (ID, tenant_id, timestamps, etc.)
    #[sqlx(flatten)]
    pub metadata: EntityMetadata,

    /// User's email address (unique within tenant)
    pub email: String,

    /// User's username (optional, unique within tenant if set)
    pub username: Option<String>,

    /// Password hash (stored securely using Argon2)
    pub password_hash: String,

    /// User's first name
    pub first_name: Option<String>,

    /// User's last name
    pub last_name: Option<String>,

    /// User's display name
    pub display_name: Option<String>,

    /// User's phone number
    pub phone: Option<String>,

    /// User's avatar URL
    pub avatar_url: Option<String>,

    /// User's preferred language
    pub language: Option<String>,

    /// User's timezone
    pub timezone: Option<String>,

    /// User status
    pub status: Status,

    /// Email verification status
    pub email_verified: VerificationStatus,

    /// Phone verification status
    pub phone_verified: VerificationStatus,

    /// Whether 2FA is enabled
    pub two_factor_enabled: bool,

    /// Whether user is locked out
    pub is_locked: bool,

    /// Lock expiration time
    pub locked_until: Option<DateTime<Utc>>,

    /// Failed login attempts count
    pub failed_login_attempts: i32,

    /// Last successful login timestamp
    pub last_login_at: Option<DateTime<Utc>>,

    /// Last login IP address
    pub last_login_ip: Option<String>,

    /// Password last changed timestamp
    pub password_changed_at: Option<DateTime<Utc>>,

    /// Whether password must be changed on next login
    pub must_change_password: bool,

    /// User preferences as JSON
    pub preferences: Option<serde_json::Value>,

    /// Additional user metadata as JSON
    pub metadata_json: Option<serde_json::Value>,

    /// Terms acceptance timestamp
    pub terms_accepted_at: Option<DateTime<Utc>>,

    /// Privacy policy acceptance timestamp
    pub privacy_accepted_at: Option<DateTime<Utc>>,
}

/// User profile for public display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    /// User ID
    pub id: Uuid,

    /// User's email address
    pub email: String,

    /// User's username
    pub username: Option<String>,

    /// User's first name
    pub first_name: Option<String>,

    /// User's last name
    pub last_name: Option<String>,

    /// User's display name
    pub display_name: Option<String>,

    /// User's avatar URL
    pub avatar_url: Option<String>,

    /// User's preferred language
    pub language: Option<String>,

    /// User's timezone
    pub timezone: Option<String>,

    /// User status
    pub status: Status,

    /// Whether email is verified
    pub email_verified: bool,

    /// Whether phone is verified
    pub phone_verified: bool,

    /// Whether 2FA is enabled
    pub two_factor_enabled: bool,

    /// Last login timestamp
    pub last_login_at: Option<DateTime<Utc>>,

    /// Account creation timestamp
    pub created_at: DateTime<Utc>,
}

/// User creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateUserRequest {
    /// User's email address
    #[validate(email)]
    pub email: String,

    /// User's username (optional)
    #[validate(length(min = 3, max = 50))]
    pub username: Option<String>,

    /// User's password
    #[validate(length(min = 8, max = 128))]
    pub password: String,

    /// User's first name
    #[validate(length(max = 100))]
    pub first_name: Option<String>,

    /// User's last name
    #[validate(length(max = 100))]
    pub last_name: Option<String>,

    /// User's display name
    #[validate(length(max = 100))]
    pub display_name: Option<String>,

    /// User's phone number
    #[validate(phone)]
    pub phone: Option<String>,

    /// User's preferred language
    pub language: Option<String>,

    /// User's timezone
    pub timezone: Option<String>,

    /// Send welcome email
    pub send_welcome_email: Option<bool>,

    /// Auto-verify email (admin only)
    pub auto_verify_email: Option<bool>,

    /// Initial user roles
    pub roles: Option<Vec<String>>,

    /// Additional metadata
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// User update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateUserRequest {
    /// User's username (optional)
    #[validate(length(min = 3, max = 50))]
    pub username: Option<String>,

    /// User's first name
    #[validate(length(max = 100))]
    pub first_name: Option<String>,

    /// User's last name
    #[validate(length(max = 100))]
    pub last_name: Option<String>,

    /// User's display name
    #[validate(length(max = 100))]
    pub display_name: Option<String>,

    /// User's phone number
    #[validate(phone)]
    pub phone: Option<String>,

    /// User's avatar URL
    #[validate(url)]
    pub avatar_url: Option<String>,

    /// User's preferred language
    pub language: Option<String>,

    /// User's timezone
    pub timezone: Option<String>,

    /// User preferences
    pub preferences: Option<serde_json::Value>,

    /// Additional metadata
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// Password change request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    /// Current password
    pub current_password: String,

    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,

    /// Confirm new password
    pub confirm_password: String,
}

/// Password reset request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PasswordResetRequest {
    /// User's email address
    #[validate(email)]
    pub email: String,

    /// Reset callback URL
    #[validate(url)]
    pub callback_url: Option<String>,
}

/// Password reset confirmation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PasswordResetConfirmation {
    /// Reset token
    pub token: String,

    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,

    /// Confirm new password
    pub confirm_password: String,
}

/// Email verification request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct EmailVerificationRequest {
    /// User's email address
    #[validate(email)]
    pub email: String,

    /// Verification callback URL
    #[validate(url)]
    pub callback_url: Option<String>,
}

/// Email verification confirmation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailVerificationConfirmation {
    /// Verification token
    pub token: String,
}

/// User preferences structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    /// Theme preference (light, dark, auto)
    pub theme: Option<String>,

    /// Email notification preferences
    pub email_notifications: EmailNotificationPreferences,

    /// Privacy preferences
    pub privacy: PrivacyPreferences,

    /// Accessibility preferences
    pub accessibility: AccessibilityPreferences,

    /// Custom preferences
    pub custom: HashMap<String, serde_json::Value>,
}

/// Email notification preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailNotificationPreferences {
    /// Account security notifications
    pub security: bool,

    /// Product updates
    pub product_updates: bool,

    /// Marketing communications
    pub marketing: bool,

    /// System maintenance notifications
    pub maintenance: bool,

    /// Digest frequency (never, daily, weekly, monthly)
    pub digest_frequency: String,
}

/// Privacy preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyPreferences {
    /// Profile visibility (public, private, contacts)
    pub profile_visibility: String,

    /// Activity tracking consent
    pub activity_tracking: bool,

    /// Analytics consent
    pub analytics: bool,

    /// Third-party data sharing consent
    pub data_sharing: bool,
}

/// Accessibility preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityPreferences {
    /// High contrast mode
    pub high_contrast: bool,

    /// Large text mode
    pub large_text: bool,

    /// Screen reader support
    pub screen_reader: bool,

    /// Reduced motion
    pub reduced_motion: bool,
}

/// User search criteria
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSearchCriteria {
    /// Search query (matches email, username, name)
    pub query: Option<String>,

    /// User status filter
    pub status: Option<Status>,

    /// Email verification status filter
    pub email_verified: Option<bool>,

    /// 2FA enabled filter
    pub two_factor_enabled: Option<bool>,

    /// Role filter
    pub role: Option<String>,

    /// Created date range
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,

    /// Last login date range
    pub last_login_after: Option<DateTime<Utc>>,
    pub last_login_before: Option<DateTime<Utc>>,
}

/// User statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStatistics {
    /// Total number of users
    pub total_users: u64,

    /// Active users
    pub active_users: u64,

    /// Inactive users
    pub inactive_users: u64,

    /// Verified users
    pub verified_users: u64,

    /// Users with 2FA enabled
    pub two_factor_users: u64,

    /// Locked users
    pub locked_users: u64,

    /// New users this month
    pub new_users_this_month: u64,

    /// Users logged in today
    pub users_logged_in_today: u64,
}

impl User {
    /// Create a new user with the given parameters
    pub fn new(
        tenant_id: Uuid,
        email: String,
        password_hash: String,
        created_by: Option<Uuid>,
    ) -> Self {
        let mut metadata = EntityMetadata::default();
        metadata.tenant_id = tenant_id;
        metadata.created_by = created_by;

        Self {
            metadata,
            email,
            username: None,
            password_hash,
            first_name: None,
            last_name: None,
            display_name: None,
            phone: None,
            avatar_url: None,
            language: None,
            timezone: None,
            status: Status::Active,
            email_verified: VerificationStatus::Unverified,
            phone_verified: VerificationStatus::Unverified,
            two_factor_enabled: false,
            is_locked: false,
            locked_until: None,
            failed_login_attempts: 0,
            last_login_at: None,
            last_login_ip: None,
            password_changed_at: Some(Utc::now()),
            must_change_password: false,
            preferences: None,
            metadata_json: None,
            terms_accepted_at: None,
            privacy_accepted_at: None,
        }
    }

    /// Get user's full name
    pub fn full_name(&self) -> Option<String> {
        match (&self.first_name, &self.last_name) {
            (Some(first), Some(last)) => Some(format!("{} {}", first, last)),
            (Some(first), None) => Some(first.clone()),
            (None, Some(last)) => Some(last.clone()),
            (None, None) => None,
        }
    }

    /// Get user's display name or full name or email
    pub fn display_name_or_fallback(&self) -> String {
        self.display_name
            .clone()
            .or_else(|| self.full_name())
            .unwrap_or_else(|| self.email.clone())
    }

    /// Check if user is active
    pub fn is_active(&self) -> bool {
        matches!(self.status, Status::Active)
    }

    /// Check if user is locked
    pub fn is_locked(&self) -> bool {
        self.is_locked
            || self
                .locked_until
                .map(|until| Utc::now() < until)
                .unwrap_or(false)
    }

    /// Check if user's email is verified
    pub fn is_email_verified(&self) -> bool {
        matches!(self.email_verified, VerificationStatus::Verified)
    }

    /// Check if user's phone is verified
    pub fn is_phone_verified(&self) -> bool {
        matches!(self.phone_verified, VerificationStatus::Verified)
    }

    /// Check if user has 2FA enabled
    pub fn has_two_factor_enabled(&self) -> bool {
        self.two_factor_enabled
    }

    /// Check if password must be changed
    pub fn must_change_password(&self) -> bool {
        self.must_change_password
    }

    /// Get user preferences or default
    pub fn get_preferences(&self) -> UserPreferences {
        self.preferences
            .as_ref()
            .and_then(|p| serde_json::from_value(p.clone()).ok())
            .unwrap_or_default()
    }

    /// Set user preferences
    pub fn set_preferences(
        &mut self,
        preferences: UserPreferences,
    ) -> Result<(), serde_json::Error> {
        self.preferences = Some(serde_json::to_value(preferences)?);
        Ok(())
    }

    /// Convert to user profile (safe for public display)
    pub fn to_profile(&self) -> UserProfile {
        UserProfile {
            id: self.metadata.id,
            email: self.email.clone(),
            username: self.username.clone(),
            first_name: self.first_name.clone(),
            last_name: self.last_name.clone(),
            display_name: self.display_name.clone(),
            avatar_url: self.avatar_url.clone(),
            language: self.language.clone(),
            timezone: self.timezone.clone(),
            status: self.status.clone(),
            email_verified: self.is_email_verified(),
            phone_verified: self.is_phone_verified(),
            two_factor_enabled: self.two_factor_enabled,
            last_login_at: self.last_login_at,
            created_at: self.metadata.created_at,
        }
    }

    /// Update last login information
    pub fn update_last_login(&mut self, ip_address: Option<String>) {
        self.last_login_at = Some(Utc::now());
        self.last_login_ip = ip_address;
        self.failed_login_attempts = 0;
        self.metadata.updated_at = Utc::now();
    }

    /// Increment failed login attempts
    pub fn increment_failed_login_attempts(&mut self) {
        self.failed_login_attempts += 1;
        self.metadata.updated_at = Utc::now();
    }

    /// Lock user account
    pub fn lock_account(&mut self, until: Option<DateTime<Utc>>) {
        self.is_locked = true;
        self.locked_until = until;
        self.metadata.updated_at = Utc::now();
    }

    /// Unlock user account
    pub fn unlock_account(&mut self) {
        self.is_locked = false;
        self.locked_until = None;
        self.failed_login_attempts = 0;
        self.metadata.updated_at = Utc::now();
    }

    /// Verify email
    pub fn verify_email(&mut self) {
        self.email_verified = VerificationStatus::Verified;
        self.metadata.updated_at = Utc::now();
    }

    /// Verify phone
    pub fn verify_phone(&mut self) {
        self.phone_verified = VerificationStatus::Verified;
        self.metadata.updated_at = Utc::now();
    }

    /// Enable 2FA
    pub fn enable_two_factor(&mut self) {
        self.two_factor_enabled = true;
        self.metadata.updated_at = Utc::now();
    }

    /// Disable 2FA
    pub fn disable_two_factor(&mut self) {
        self.two_factor_enabled = false;
        self.metadata.updated_at = Utc::now();
    }

    /// Update password
    pub fn update_password(&mut self, password_hash: String) {
        self.password_hash = password_hash;
        self.password_changed_at = Some(Utc::now());
        self.must_change_password = false;
        self.metadata.updated_at = Utc::now();
    }

    /// Force password change
    pub fn force_password_change(&mut self) {
        self.must_change_password = true;
        self.metadata.updated_at = Utc::now();
    }
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: Some("auto".to_string()),
            email_notifications: EmailNotificationPreferences::default(),
            privacy: PrivacyPreferences::default(),
            accessibility: AccessibilityPreferences::default(),
            custom: HashMap::new(),
        }
    }
}

impl Default for EmailNotificationPreferences {
    fn default() -> Self {
        Self {
            security: true,
            product_updates: true,
            marketing: false,
            maintenance: true,
            digest_frequency: "weekly".to_string(),
        }
    }
}

impl Default for PrivacyPreferences {
    fn default() -> Self {
        Self {
            profile_visibility: "private".to_string(),
            activity_tracking: false,
            analytics: false,
            data_sharing: false,
        }
    }
}

impl Default for AccessibilityPreferences {
    fn default() -> Self {
        Self {
            high_contrast: false,
            large_text: false,
            screen_reader: false,
            reduced_motion: false,
        }
    }
}

impl ChangePasswordRequest {
    /// Validate that passwords match
    pub fn validate_passwords(&self) -> Result<(), ValidationError> {
        if self.new_password != self.confirm_password {
            return Err(ValidationError::new("passwords_do_not_match"));
        }
        Ok(())
    }
}

impl PasswordResetConfirmation {
    /// Validate that passwords match
    pub fn validate_passwords(&self) -> Result<(), ValidationError> {
        if self.new_password != self.confirm_password {
            return Err(ValidationError::new("passwords_do_not_match"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let tenant_id = Uuid::new_v4();
        let email = "test@example.com".to_string();
        let password_hash = "hashed_password".to_string();

        let user = User::new(tenant_id, email.clone(), password_hash.clone(), None);

        assert_eq!(user.metadata.tenant_id, tenant_id);
        assert_eq!(user.email, email);
        assert_eq!(user.password_hash, password_hash);
        assert!(user.is_active());
        assert!(!user.is_locked());
        assert!(!user.is_email_verified());
    }

    #[test]
    fn test_user_full_name() {
        let mut user = User::new(
            Uuid::new_v4(),
            "test@example.com".to_string(),
            "hash".to_string(),
            None,
        );

        // Test with both first and last name
        user.first_name = Some("John".to_string());
        user.last_name = Some("Doe".to_string());
        assert_eq!(user.full_name(), Some("John Doe".to_string()));

        // Test with only first name
        user.last_name = None;
        assert_eq!(user.full_name(), Some("John".to_string()));

        // Test with only last name
        user.first_name = None;
        user.last_name = Some("Doe".to_string());
        assert_eq!(user.full_name(), Some("Doe".to_string()));

        // Test with neither
        user.last_name = None;
        assert_eq!(user.full_name(), None);
    }

    #[test]
    fn test_user_display_name_fallback() {
        let mut user = User::new(
            Uuid::new_v4(),
            "test@example.com".to_string(),
            "hash".to_string(),
            None,
        );

        // Test with display name
        user.display_name = Some("Test User".to_string());
        assert_eq!(user.display_name_or_fallback(), "Test User");

        // Test fallback to full name
        user.display_name = None;
        user.first_name = Some("John".to_string());
        user.last_name = Some("Doe".to_string());
        assert_eq!(user.display_name_or_fallback(), "John Doe");

        // Test fallback to email
        user.first_name = None;
        user.last_name = None;
        assert_eq!(user.display_name_or_fallback(), "test@example.com");
    }

    #[test]
    fn test_user_lock_unlock() {
        let mut user = User::new(
            Uuid::new_v4(),
            "test@example.com".to_string(),
            "hash".to_string(),
            None,
        );

        assert!(!user.is_locked());

        // Lock user
        user.lock_account(None);
        assert!(user.is_locked());

        // Unlock user
        user.unlock_account();
        assert!(!user.is_locked());
        assert_eq!(user.failed_login_attempts, 0);
    }

    #[test]
    fn test_password_change_validation() {
        let request = ChangePasswordRequest {
            current_password: "old_password".to_string(),
            new_password: "new_password".to_string(),
            confirm_password: "new_password".to_string(),
        };
        assert!(request.validate_passwords().is_ok());

        let request = ChangePasswordRequest {
            current_password: "old_password".to_string(),
            new_password: "new_password".to_string(),
            confirm_password: "different_password".to_string(),
        };
        assert!(request.validate_passwords().is_err());
    }

    #[test]
    fn test_user_preferences() {
        let mut user = User::new(
            Uuid::new_v4(),
            "test@example.com".to_string(),
            "hash".to_string(),
            None,
        );

        let preferences = UserPreferences::default();
        user.set_preferences(preferences.clone()).unwrap();

        let retrieved_preferences = user.get_preferences();
        assert_eq!(retrieved_preferences.theme, preferences.theme);
    }

    #[test]
    fn test_user_to_profile() {
        let user = User::new(
            Uuid::new_v4(),
            "test@example.com".to_string(),
            "hash".to_string(),
            None,
        );

        let profile = user.to_profile();
        assert_eq!(profile.id, user.metadata.id);
        assert_eq!(profile.email, user.email);
        assert_eq!(profile.status, user.status);
    }
}
