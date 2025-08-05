//! Password Service for ADX CORE Authentication Service
//!
//! This service handles all password-related operations including:
//! - Password hashing and verification
//! - Password strength validation
//! - Password policy enforcement
//! - Password history tracking
//! - Breach detection and validation
//! - Password reset token generation

use anyhow::{Context, Result};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;
use zxcvbn::zxcvbn;

use crate::config::security::PasswordPolicy;
use crate::models::{AuthError, AuthResult};

/// Password strength levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PasswordStrength {
    VeryWeak = 0,
    Weak = 1,
    Fair = 2,
    Good = 3,
    Strong = 4,
}

/// Password validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordValidation {
    /// Whether password is valid according to policy
    pub is_valid: bool,

    /// Password strength score (0-4)
    pub strength: PasswordStrength,

    /// Validation errors
    pub errors: Vec<String>,

    /// Password entropy estimate
    pub entropy: f64,

    /// Estimated time to crack
    pub crack_time: String,

    /// Suggestions for improvement
    pub suggestions: Vec<String>,
}

/// Password reset token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordResetToken {
    /// Token value
    pub token: String,

    /// User ID
    pub user_id: Uuid,

    /// Token expiration
    pub expires_at: DateTime<Utc>,

    /// Whether token has been used
    pub used: bool,

    /// IP address that requested reset
    pub client_ip: String,

    /// User agent
    pub user_agent: Option<String>,
}

/// Password history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordHistory {
    /// Password hash
    pub password_hash: String,

    /// When password was set
    pub created_at: DateTime<Utc>,

    /// Whether password is current
    pub is_current: bool,
}

/// Password service implementation
pub struct PasswordService {
    /// Password policy configuration
    policy: PasswordPolicy,

    /// Argon2 hasher instance
    hasher: Argon2<'static>,

    /// Common passwords set for breach detection
    common_passwords: HashSet<String>,
}

impl PasswordService {
    /// Create a new password service
    pub fn new(policy: PasswordPolicy) -> Self {
        // Configure Argon2 with secure defaults
        let hasher = Argon2::default();

        // Load common passwords (in production, this would be loaded from a file)
        let common_passwords = Self::load_common_passwords();

        Self {
            policy,
            hasher,
            common_passwords,
        }
    }

    /// Hash a password using Argon2
    pub fn hash_password(&self, password: &str) -> AuthResult<String> {
        let salt = SaltString::generate(&mut OsRng);

        let password_hash = self
            .hasher
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AuthError::InternalError(format!("Password hashing failed: {}", e)))?;

        Ok(password_hash.to_string())
    }

    /// Verify a password against its hash
    pub fn verify_password(&self, password: &str, hash: &str) -> AuthResult<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| AuthError::InternalError(format!("Invalid password hash: {}", e)))?;

        match self
            .hasher
            .verify_password(password.as_bytes(), &parsed_hash)
        {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(e) => Err(AuthError::InternalError(format!(
                "Password verification failed: {}",
                e
            ))),
        }
    }

    /// Validate password against policy
    pub fn validate_password(
        &self,
        password: &str,
        user_info: Option<&UserInfo>,
    ) -> PasswordValidation {
        let mut errors = Vec::new();
        let mut is_valid = true;

        // Check length requirements
        if password.len() < self.policy.min_length {
            errors.push(format!(
                "Password must be at least {} characters long",
                self.policy.min_length
            ));
            is_valid = false;
        }

        if password.len() > self.policy.max_length {
            errors.push(format!(
                "Password must be no more than {} characters long",
                self.policy.max_length
            ));
            is_valid = false;
        }

        // Check character requirements
        if self.policy.require_uppercase && !password.chars().any(|c| c.is_uppercase()) {
            errors.push("Password must contain at least one uppercase letter".to_string());
            is_valid = false;
        }

        if self.policy.require_lowercase && !password.chars().any(|c| c.is_lowercase()) {
            errors.push("Password must contain at least one lowercase letter".to_string());
            is_valid = false;
        }

        if self.policy.require_numeric && !password.chars().any(|c| c.is_numeric()) {
            errors.push("Password must contain at least one number".to_string());
            is_valid = false;
        }

        if self.policy.require_special_chars
            && !password
                .chars()
                .any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c))
        {
            errors.push("Password must contain at least one special character".to_string());
            is_valid = false;
        }

        // Check forbidden characters
        for &forbidden_char in &self.policy.forbidden_chars {
            if password.contains(forbidden_char) {
                errors.push(format!(
                    "Password cannot contain the character '{}'",
                    forbidden_char
                ));
                is_valid = false;
            }
        }

        // Check against common passwords
        if self.policy.check_common_passwords && self.is_common_password(password) {
            errors.push("Password is too common and easily guessed".to_string());
            is_valid = false;
        }

        // Check against user information
        if self.policy.check_user_info {
            if let Some(info) = user_info {
                if self.contains_user_info(password, info) {
                    errors.push("Password cannot contain personal information".to_string());
                    is_valid = false;
                }
            }
        }

        // Use zxcvbn for strength estimation
        let user_inputs: Vec<&str> = if let Some(info) = user_info {
            vec![
                &info.email,
                &info.first_name.as_deref().unwrap_or(""),
                &info.last_name.as_deref().unwrap_or(""),
            ]
        } else {
            vec![]
        };

        let entropy = zxcvbn(password, &user_inputs).unwrap();
        let strength = match entropy.score() {
            0 => PasswordStrength::VeryWeak,
            1 => PasswordStrength::Weak,
            2 => PasswordStrength::Fair,
            3 => PasswordStrength::Good,
            4 => PasswordStrength::Strong,
        };

        // Check minimum strength requirement
        if (strength as u8) < self.policy.min_strength_score {
            errors.push(format!(
                "Password strength is too weak. Minimum required: {}",
                self.policy.min_strength_score
            ));
            is_valid = false;
        }

        PasswordValidation {
            is_valid,
            strength,
            errors,
            entropy: entropy.guesses_log10(),
            crack_time: Self::format_crack_time(
                entropy
                    .crack_times_seconds()
                    .offline_slow_hashing_1e4_per_second(),
            ),
            suggestions: entropy
                .feedback()
                .as_ref()
                .map(|f| f.suggestions().to_vec())
                .unwrap_or_default(),
        }
    }

    /// Check if password has been used before
    pub fn check_password_history(
        &self,
        password: &str,
        history: &[PasswordHistory],
    ) -> AuthResult<bool> {
        let history_limit = self.policy.history_length;

        // Check against recent passwords (up to history limit)
        for (index, entry) in history.iter().enumerate() {
            if index >= history_limit {
                break;
            }

            if self.verify_password(password, &entry.password_hash)? {
                return Ok(true); // Password found in history
            }
        }

        Ok(false) // Password not found in history
    }

    /// Generate a secure password reset token
    pub fn generate_reset_token(
        &self,
        user_id: Uuid,
        client_ip: String,
        user_agent: Option<String>,
    ) -> PasswordResetToken {
        // Generate cryptographically secure random token
        let token = self.generate_secure_token(32);

        // Token expires in 1 hour by default
        let expires_at = Utc::now() + Duration::hours(1);

        PasswordResetToken {
            token,
            user_id,
            expires_at,
            used: false,
            client_ip,
            user_agent,
        }
    }

    /// Validate a password reset token
    pub fn validate_reset_token(&self, token: &PasswordResetToken) -> AuthResult<()> {
        if token.used {
            return Err(AuthError::TokenInvalid);
        }

        if Utc::now() > token.expires_at {
            return Err(AuthError::TokenExpired);
        }

        Ok(())
    }

    /// Generate a secure random password
    pub fn generate_secure_password(&self, length: usize) -> String {
        let charset = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
        let mut rng = rand::thread_rng();

        (0..length)
            .map(|_| {
                let idx = rng.gen_range(0..charset.len());
                charset.chars().nth(idx).unwrap()
            })
            .collect()
    }

    /// Check if password needs to be changed due to age
    pub fn password_needs_change(&self, last_changed: DateTime<Utc>) -> bool {
        if let Some(expiration_days) = self.policy.expiration_days {
            let expiration_date = last_changed + Duration::days(expiration_days as i64);
            Utc::now() > expiration_date
        } else {
            false
        }
    }

    /// Check if user should be warned about password expiration
    pub fn should_warn_password_expiration(&self, last_changed: DateTime<Utc>) -> bool {
        if let Some(expiration_days) = self.policy.expiration_days {
            let expiration_date = last_changed + Duration::days(expiration_days as i64);
            let warning_date =
                expiration_date - Duration::days(self.policy.expiration_warning_days as i64);
            let now = Utc::now();
            now >= warning_date && now < expiration_date
        } else {
            false
        }
    }

    /// Get days until password expiration
    pub fn days_until_expiration(&self, last_changed: DateTime<Utc>) -> Option<i64> {
        if let Some(expiration_days) = self.policy.expiration_days {
            let expiration_date = last_changed + Duration::days(expiration_days as i64);
            let days_remaining = (expiration_date - Utc::now()).num_days();
            Some(days_remaining.max(0))
        } else {
            None
        }
    }

    /// Check if password is in common passwords list
    fn is_common_password(&self, password: &str) -> bool {
        self.common_passwords.contains(&password.to_lowercase())
    }

    /// Check if password contains user information
    fn contains_user_info(&self, password: &str, user_info: &UserInfo) -> bool {
        let password_lower = password.to_lowercase();

        // Check email components
        let email_parts: Vec<&str> = user_info.email.split('@').collect();
        if let Some(username) = email_parts.get(0) {
            if username.len() >= 3 && password_lower.contains(&username.to_lowercase()) {
                return true;
            }
        }

        // Check first name
        if let Some(ref first_name) = user_info.first_name {
            if first_name.len() >= 3 && password_lower.contains(&first_name.to_lowercase()) {
                return true;
            }
        }

        // Check last name
        if let Some(ref last_name) = user_info.last_name {
            if last_name.len() >= 3 && password_lower.contains(&last_name.to_lowercase()) {
                return true;
            }
        }

        false
    }

    /// Generate a cryptographically secure token
    fn generate_secure_token(&self, length: usize) -> String {
        use rand::Rng;
        const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        let mut rng = rand::thread_rng();

        (0..length)
            .map(|_| {
                let idx = rng.gen_range(0..CHARSET.len());
                CHARSET[idx] as char
            })
            .collect()
    }

    /// Format crack time for human readability
    fn format_crack_time(seconds: f64) -> String {
        if seconds < 1.0 {
            "instant".to_string()
        } else if seconds < 60.0 {
            format!("{:.0} seconds", seconds)
        } else if seconds < 3600.0 {
            format!("{:.0} minutes", seconds / 60.0)
        } else if seconds < 86400.0 {
            format!("{:.1} hours", seconds / 3600.0)
        } else if seconds < 31536000.0 {
            format!("{:.1} days", seconds / 86400.0)
        } else {
            format!("{:.1} years", seconds / 31536000.0)
        }
    }

    /// Load common passwords (placeholder implementation)
    fn load_common_passwords() -> HashSet<String> {
        // In production, this would load from a file like SecLists or HaveIBeenPwned
        let common_passwords = vec![
            "password",
            "123456",
            "password123",
            "admin",
            "qwerty",
            "letmein",
            "welcome",
            "monkey",
            "dragon",
            "master",
            "123456789",
            "1234567890",
            "password1",
            "abc123",
            "Password1",
            "password!",
            "welcome123",
        ];

        common_passwords.iter().map(|s| s.to_string()).collect()
    }

    /// Get password policy configuration
    pub fn get_policy(&self) -> &PasswordPolicy {
        &self.policy
    }
}

/// User information for password validation
#[derive(Debug, Clone)]
pub struct UserInfo {
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

impl Clone for PasswordService {
    fn clone(&self) -> Self {
        Self {
            policy: self.policy.clone(),
            hasher: Argon2::default(), // Argon2 doesn't implement Clone, so create new instance
            common_passwords: self.common_passwords.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::security::PasswordPolicy;

    fn create_test_password_service() -> PasswordService {
        let policy = PasswordPolicy {
            min_length: 8,
            max_length: 128,
            require_uppercase: true,
            require_lowercase: true,
            require_numeric: true,
            require_special_chars: true,
            forbidden_chars: vec![],
            min_strength_score: 2,
            history_length: 5,
            expiration_days: Some(90),
            expiration_warning_days: 7,
            check_common_passwords: true,
            check_user_info: true,
        };

        PasswordService::new(policy)
    }

    #[test]
    fn test_password_hashing_and_verification() {
        let service = create_test_password_service();
        let password = "TestPassword123!";

        let hash = service.hash_password(password).unwrap();
        assert!(service.verify_password(password, &hash).unwrap());
        assert!(!service.verify_password("WrongPassword", &hash).unwrap());
    }

    #[test]
    fn test_password_validation() {
        let service = create_test_password_service();

        // Test strong password
        let validation = service.validate_password("StrongPassword123!", None);
        assert!(validation.is_valid);
        assert!(matches!(
            validation.strength,
            PasswordStrength::Good | PasswordStrength::Strong
        ));

        // Test weak password
        let validation = service.validate_password("weak", None);
        assert!(!validation.is_valid);
        assert!(!validation.errors.is_empty());
    }

    #[test]
    fn test_password_with_user_info() {
        let service = create_test_password_service();
        let user_info = UserInfo {
            email: "john.doe@example.com".to_string(),
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
        };

        // Password containing user info should be invalid
        let validation = service.validate_password("JohnPassword123!", Some(&user_info));
        assert!(!validation.is_valid);
        assert!(validation
            .errors
            .iter()
            .any(|e| e.contains("personal information")));
    }

    #[test]
    fn test_common_password_detection() {
        let service = create_test_password_service();

        // Test common password
        let validation = service.validate_password("password123", None);
        assert!(!validation.is_valid);
        assert!(validation.errors.iter().any(|e| e.contains("too common")));
    }

    #[test]
    fn test_password_history_check() {
        let service = create_test_password_service();
        let password = "TestPassword123!";

        let hash = service.hash_password(password).unwrap();
        let history = vec![PasswordHistory {
            password_hash: hash,
            created_at: Utc::now(),
            is_current: false,
        }];

        // Password should be found in history
        assert!(service.check_password_history(password, &history).unwrap());

        // Different password should not be found
        assert!(!service
            .check_password_history("DifferentPassword123!", &history)
            .unwrap());
    }

    #[test]
    fn test_reset_token_generation_and_validation() {
        let service = create_test_password_service();
        let user_id = Uuid::new_v4();

        let token = service.generate_reset_token(
            user_id,
            "192.168.1.1".to_string(),
            Some("Test User Agent".to_string()),
        );

        assert_eq!(token.user_id, user_id);
        assert!(!token.used);
        assert!(token.expires_at > Utc::now());

        // Token should be valid
        assert!(service.validate_reset_token(&token).is_ok());
    }

    #[test]
    fn test_password_expiration() {
        let service = create_test_password_service();

        // Password changed 100 days ago (beyond 90-day policy)
        let old_change = Utc::now() - Duration::days(100);
        assert!(service.password_needs_change(old_change));

        // Password changed recently
        let recent_change = Utc::now() - Duration::days(10);
        assert!(!service.password_needs_change(recent_change));

        // Check warning period
        let warning_period = Utc::now() - Duration::days(85); // 5 days before expiration
        assert!(service.should_warn_password_expiration(warning_period));
    }

    #[test]
    fn test_secure_password_generation() {
        let service = create_test_password_service();

        let password = service.generate_secure_password(16);
        assert_eq!(password.len(), 16);

        // Generated password should pass validation
        let validation = service.validate_password(&password, None);
        assert!(validation.is_valid);
    }

    #[test]
    fn test_days_until_expiration() {
        let service = create_test_password_service();

        // Password set 85 days ago (5 days until expiration)
        let password_date = Utc::now() - Duration::days(85);
        let days_remaining = service.days_until_expiration(password_date);
        assert_eq!(days_remaining, Some(5));

        // Expired password
        let expired_date = Utc::now() - Duration::days(100);
        let days_remaining = service.days_until_expiration(expired_date);
        assert_eq!(days_remaining, Some(0));
    }
}
