//! Password hashing and validation utilities

use crate::{AuthError, AuthResult};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use serde::{Deserialize, Serialize};

/// Password strength requirements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordPolicy {
    /// Minimum password length
    pub min_length: usize,
    /// Maximum password length
    pub max_length: usize,
    /// Require uppercase letters
    pub require_uppercase: bool,
    /// Require lowercase letters
    pub require_lowercase: bool,
    /// Require numbers
    pub require_numbers: bool,
    /// Require special characters
    pub require_special_chars: bool,
    /// Minimum number of unique characters
    pub min_unique_chars: usize,
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 8,
            max_length: 128,
            require_uppercase: true,
            require_lowercase: true,
            require_numbers: true,
            require_special_chars: true,
            min_unique_chars: 4,
        }
    }
}

/// Password validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordValidation {
    /// Whether the password is valid
    pub is_valid: bool,
    /// List of validation errors
    pub errors: Vec<String>,
    /// Password strength score (0-100)
    pub strength_score: u8,
}

/// Password hasher utility
pub struct PasswordHasher {
    argon2: Argon2<'static>,
    policy: PasswordPolicy,
}

impl PasswordHasher {
    /// Create a new password hasher with default policy
    pub fn new() -> Self {
        Self {
            argon2: Argon2::default(),
            policy: PasswordPolicy::default(),
        }
    }

    /// Create a new password hasher with custom policy
    pub fn with_policy(policy: PasswordPolicy) -> Self {
        Self {
            argon2: Argon2::default(),
            policy,
        }
    }

    /// Hash a password
    pub fn hash_password(&self, password: &str) -> AuthResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = self
            .argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AuthError::PasswordHashError(e.to_string()))?;

        Ok(password_hash.to_string())
    }

    /// Verify a password against a hash
    pub fn verify_password(&self, password: &str, hash: &str) -> AuthResult<bool> {
        let parsed_hash =
            PasswordHash::new(hash).map_err(|e| AuthError::PasswordHashError(e.to_string()))?;

        match self
            .argon2
            .verify_password(password.as_bytes(), &parsed_hash)
        {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Validate password against policy
    pub fn validate_password(&self, password: &str) -> PasswordValidation {
        let mut errors = Vec::new();
        let mut strength_score = 0u8;

        // Check length
        if password.len() < self.policy.min_length {
            errors.push(format!(
                "Password must be at least {} characters long",
                self.policy.min_length
            ));
        } else {
            strength_score += 20;
        }

        if password.len() > self.policy.max_length {
            errors.push(format!(
                "Password must be no more than {} characters long",
                self.policy.max_length
            ));
        }

        // Check character requirements
        let has_uppercase = password.chars().any(|c| c.is_uppercase());
        let has_lowercase = password.chars().any(|c| c.is_lowercase());
        let has_numbers = password.chars().any(|c| c.is_numeric());
        let has_special = password.chars().any(|c| !c.is_alphanumeric());

        if self.policy.require_uppercase && !has_uppercase {
            errors.push("Password must contain at least one uppercase letter".to_string());
        } else if has_uppercase {
            strength_score += 15;
        }

        if self.policy.require_lowercase && !has_lowercase {
            errors.push("Password must contain at least one lowercase letter".to_string());
        } else if has_lowercase {
            strength_score += 15;
        }

        if self.policy.require_numbers && !has_numbers {
            errors.push("Password must contain at least one number".to_string());
        } else if has_numbers {
            strength_score += 15;
        }

        if self.policy.require_special_chars && !has_special {
            errors.push("Password must contain at least one special character".to_string());
        } else if has_special {
            strength_score += 15;
        }

        // Check unique characters
        let unique_chars: std::collections::HashSet<char> = password.chars().collect();
        if unique_chars.len() < self.policy.min_unique_chars {
            errors.push(format!(
                "Password must contain at least {} unique characters",
                self.policy.min_unique_chars
            ));
        } else {
            strength_score += 10;
        }

        // Additional strength checks
        if password.len() >= 12 {
            strength_score += 10;
        }

        // Check for common patterns
        if self.contains_common_patterns(password) {
            errors.push("Password contains common patterns and may be easy to guess".to_string());
            strength_score = strength_score.saturating_sub(20);
        }

        PasswordValidation {
            is_valid: errors.is_empty(),
            errors,
            strength_score: strength_score.min(100),
        }
    }

    /// Check if password needs rehashing (e.g., after policy changes)
    pub fn needs_rehash(&self, hash: &str) -> bool {
        // This is a simplified check - in practice, you'd check against
        // algorithm parameters, salt length, etc.
        if let Ok(parsed_hash) = PasswordHash::new(hash) {
            // Check if using old algorithm or parameters
            parsed_hash.algorithm != argon2::Algorithm::Argon2id.ident()
        } else {
            true // Invalid hash should be rehashed
        }
    }

    /// Generate a random password that meets the policy
    pub fn generate_password(&self, length: Option<usize>) -> String {
        use rand::Rng;

        let length = length.unwrap_or(12).max(self.policy.min_length);
        let mut rng = rand::thread_rng();
        let mut password = String::new();

        // Character sets
        let lowercase = "abcdefghijklmnopqrstuvwxyz";
        let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let numbers = "0123456789";
        let special = "!@#$%^&*()_+-=[]{}|;:,.<>?";

        // Ensure required character types are included
        if self.policy.require_lowercase {
            password.push(
                lowercase
                    .chars()
                    .nth(rng.gen_range(0..lowercase.len()))
                    .unwrap(),
            );
        }
        if self.policy.require_uppercase {
            password.push(
                uppercase
                    .chars()
                    .nth(rng.gen_range(0..uppercase.len()))
                    .unwrap(),
            );
        }
        if self.policy.require_numbers {
            password.push(
                numbers
                    .chars()
                    .nth(rng.gen_range(0..numbers.len()))
                    .unwrap(),
            );
        }
        if self.policy.require_special_chars {
            password.push(
                special
                    .chars()
                    .nth(rng.gen_range(0..special.len()))
                    .unwrap(),
            );
        }

        // Fill remaining length with random characters
        let all_chars = format!("{}{}{}{}", lowercase, uppercase, numbers, special);
        while password.len() < length {
            password.push(
                all_chars
                    .chars()
                    .nth(rng.gen_range(0..all_chars.len()))
                    .unwrap(),
            );
        }

        // Shuffle the password
        let mut chars: Vec<char> = password.chars().collect();
        for i in (1..chars.len()).rev() {
            let j = rng.gen_range(0..=i);
            chars.swap(i, j);
        }

        chars.into_iter().collect()
    }

    /// Check for common password patterns
    fn contains_common_patterns(&self, password: &str) -> bool {
        let password_lower = password.to_lowercase();

        // Common patterns
        let common_patterns = [
            "123456", "password", "qwerty", "abc123", "letmein", "admin", "welcome", "monkey",
            "dragon", "master",
        ];

        // Sequential patterns
        let sequential_patterns = ["abcdef", "123456", "qwerty", "asdfgh", "zxcvbn"];

        // Check for common patterns
        for pattern in &common_patterns {
            if password_lower.contains(pattern) {
                return true;
            }
        }

        // Check for sequential patterns
        for pattern in &sequential_patterns {
            if password_lower.contains(pattern) {
                return true;
            }
        }

        // Check for repeated characters
        if password.len() >= 3 {
            let chars: Vec<char> = password.chars().collect();
            for i in 0..chars.len() - 2 {
                if chars[i] == chars[i + 1] && chars[i + 1] == chars[i + 2] {
                    return true; // Three consecutive identical characters
                }
            }
        }

        false
    }
}

impl Default for PasswordHasher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing_and_verification() {
        let hasher = PasswordHasher::new();
        let password = "SecurePassword123!";

        let hash = hasher.hash_password(password).unwrap();
        assert!(!hash.is_empty());

        // Verify correct password
        assert!(hasher.verify_password(password, &hash).unwrap());

        // Verify incorrect password
        assert!(!hasher.verify_password("WrongPassword", &hash).unwrap());
    }

    #[test]
    fn test_password_validation() {
        let hasher = PasswordHasher::new();

        // Valid password
        let validation = hasher.validate_password("SecurePass123!");
        assert!(validation.is_valid);
        assert!(validation.strength_score > 70);

        // Too short
        let validation = hasher.validate_password("short");
        assert!(!validation.is_valid);
        assert!(validation.errors.iter().any(|e| e.contains("at least")));

        // Missing uppercase
        let validation = hasher.validate_password("lowercase123!");
        assert!(!validation.is_valid);
        assert!(validation.errors.iter().any(|e| e.contains("uppercase")));

        // Missing special characters
        let validation = hasher.validate_password("NoSpecialChars123");
        assert!(!validation.is_valid);
        assert!(validation.errors.iter().any(|e| e.contains("special")));
    }

    #[test]
    fn test_password_generation() {
        let hasher = PasswordHasher::new();
        let password = hasher.generate_password(Some(16));

        assert_eq!(password.len(), 16);

        let validation = hasher.validate_password(&password);
        assert!(
            validation.is_valid,
            "Generated password should be valid: {:?}",
            validation.errors
        );
    }

    #[test]
    fn test_custom_password_policy() {
        let policy = PasswordPolicy {
            min_length: 6,
            max_length: 20,
            require_uppercase: false,
            require_lowercase: true,
            require_numbers: true,
            require_special_chars: false,
            min_unique_chars: 3,
        };

        let hasher = PasswordHasher::with_policy(policy);

        // Should be valid with relaxed policy
        let validation = hasher.validate_password("simple123");
        assert!(validation.is_valid);

        // Should still require lowercase and numbers
        let validation = hasher.validate_password("UPPERCASE");
        assert!(!validation.is_valid);
    }

    #[test]
    fn test_common_pattern_detection() {
        let hasher = PasswordHasher::new();

        // Should detect common patterns
        let validation = hasher.validate_password("Password123!");
        assert!(validation
            .errors
            .iter()
            .any(|e| e.contains("common patterns")));

        let validation = hasher.validate_password("Qwerty123!");
        assert!(validation
            .errors
            .iter()
            .any(|e| e.contains("common patterns")));

        // Should detect repeated characters
        let validation = hasher.validate_password("Passsword111!");
        assert!(validation
            .errors
            .iter()
            .any(|e| e.contains("common patterns")));
    }

    #[test]
    fn test_needs_rehash() {
        let hasher = PasswordHasher::new();
        let password = "TestPassword123!";
        let hash = hasher.hash_password(password).unwrap();

        // New hash shouldn't need rehashing
        assert!(!hasher.needs_rehash(&hash));

        // Invalid hash should need rehashing
        assert!(hasher.needs_rehash("invalid_hash"));
    }
}
