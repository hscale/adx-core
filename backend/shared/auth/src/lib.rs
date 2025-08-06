//! ADX CORE - Auth Utilities Library
//!
//! This library provides shared authentication and authorization utilities
//! including JWT token handling, middleware, security context, and common
//! auth patterns used across all backend services.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod jwt;
pub mod middleware;
pub mod context;
pub mod password;

// Re-export commonly used types
pub use jwt::*;
pub use middleware::*;
pub use context::*;
pub use password::*;

// Re-export shared types
pub use adx_shared_types::auth::*;

// Re-export commonly used external types
pub use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;

/// Result type alias for auth operations
pub type AuthResult<T> = Result<T, AuthError>;

/// Common error types for authentication operations
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// JWT token error
    #[error("JWT error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),

    /// Invalid credentials
    #[error("Invalid credentials")]
    InvalidCredentials,

    /// Token expired
    #[error("Token has expired")]
    TokenExpired,

    /// Invalid token
    #[error("Invalid token")]
    InvalidToken,

    /// Insufficient permissions
    #[error("Insufficient permissions")]
    InsufficientPermissions,

    /// User not found
    #[error("User not found")]
    UserNotFound,

    /// Password hashing error
    #[error("Password hashing error: {0}")]
    PasswordHashError(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Rate limit exceeded
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
}

/// Version information for the auth utilities library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default JWT expiration time in seconds (1 hour)
pub const DEFAULT_JWT_EXPIRATION_SECONDS: i64 = 3600;

/// Default refresh token expiration time in seconds (7 days)
pub const DEFAULT_REFRESH_TOKEN_EXPIRATION_SECONDS: i64 = 604800;

/// Default rate limit (requests per minute)
pub const DEFAULT_RATE_LIMIT_PER_MINUTE: u32 = 60;

/// JWT configuration
#[derive(Debug, Clone)]
pub struct JwtConfig {
    /// JWT secret key
    pub secret: String,
    /// JWT algorithm
    pub algorithm: Algorithm,
    /// Access token expiration in seconds
    pub access_token_expiration: i64,
    /// Refresh token expiration in seconds
    pub refresh_token_expiration: i64,
    /// JWT issuer
    pub issuer: String,
    /// JWT audience
    pub audience: String,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: "your-secret-key".to_string(),
            algorithm: Algorithm::HS256,
            access_token_expiration: DEFAULT_JWT_EXPIRATION_SECONDS,
            refresh_token_expiration: DEFAULT_REFRESH_TOKEN_EXPIRATION_SECONDS,
            issuer: "adx-core".to_string(),
            audience: "api".to_string(),
        }
    }
}

impl JwtConfig {
    /// Create JWT config from environment variables
    pub fn from_env() -> AuthResult<Self> {
        let secret = std::env::var("JWT_SECRET")
            .map_err(|_| AuthError::ConfigError("JWT_SECRET not set".to_string()))?;

        let mut config = Self {
            secret,
            ..Default::default()
        };

        if let Ok(expiration) = std::env::var("JWT_ACCESS_TOKEN_EXPIRATION") {
            config.access_token_expiration = expiration
                .parse()
                .map_err(|e| AuthError::ConfigError(format!("Invalid JWT expiration: {}", e)))?;
        }

        if let Ok(refresh_expiration) = std::env::var("JWT_REFRESH_TOKEN_EXPIRATION") {
            config.refresh_token_expiration = refresh_expiration
                .parse()
                .map_err(|e| AuthError::ConfigError(format!("Invalid refresh token expiration: {}", e)))?;
        }

        if let Ok(issuer) = std::env::var("JWT_ISSUER") {
            config.issuer = issuer;
        }

        if let Ok(audience) = std::env::var("JWT_AUDIENCE") {
            config.audience = audience;
        }

        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_is_set() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_default_constants() {
        assert_eq!(DEFAULT_JWT_EXPIRATION_SECONDS, 3600);
        assert_eq!(DEFAULT_REFRESH_TOKEN_EXPIRATION_SECONDS, 604800);
        assert_eq!(DEFAULT_RATE_LIMIT_PER_MINUTE, 60);
    }

    #[test]
    fn test_jwt_config_default() {
        let config = JwtConfig::default();
        assert_eq!(config.algorithm, Algorithm::HS256);
        assert_eq!(config.access_token_expiration, DEFAULT_JWT_EXPIRATION_SECONDS);
        assert_eq!(config.issuer, "adx-core");
        assert_eq!(config.audience, "api");
    }

    #[tokio::test]
    async fn test_jwt_config_from_env() {
        // Set environment variables
        std::env::set_var("JWT_SECRET", "test-secret-key");
        std::env::set_var("JWT_ACCESS_TOKEN_EXPIRATION", "7200");
        std::env::set_var("JWT_ISSUER", "test-issuer");

        let config = JwtConfig::from_env().unwrap();

        assert_eq!(config.secret, "test-secret-key");
        assert_eq!(config.access_token_expiration, 7200);
        assert_eq!(config.issuer, "test-issuer");

        // Clean up
        std::env::remove_var("JWT_SECRET");
        std::env::remove_var("JWT_ACCESS_TOKEN_EXPIRATION");
        std::env::remove_var("JWT_ISSUER");
    }

    #[test]
    fn test_auth_error_display() {
        let error = AuthError::InvalidCredentials;
        assert_eq!(error.to_string(), "Invalid credentials");

        let error = AuthError::TokenExpired;
        assert_eq!(error.to_string(), "Token has expired");
    }
}
