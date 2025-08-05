//! JWT configuration for ADX CORE Authentication Service
//!
//! This module handles JWT-specific configuration including:
//! - Token generation settings
//! - Signing algorithms and keys
//! - Token expiration policies
//! - Refresh token management

use anyhow::{Context, Result};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

/// JWT configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JwtConfig {
    /// JWT signing algorithm
    pub algorithm: JwtAlgorithm,

    /// JWT issuer
    pub issuer: String,

    /// JWT audience
    pub audience: String,

    /// Access token time-to-live
    pub access_token_ttl: Duration,

    /// Refresh token time-to-live
    pub refresh_token_ttl: Duration,

    /// JWT secret for HMAC algorithms (base64 encoded)
    pub secret: Option<String>,

    /// Private key for RSA/ECDSA algorithms (PEM format)
    pub private_key: Option<String>,

    /// Public key for RSA/ECDSA algorithms (PEM format)
    pub public_key: Option<String>,

    /// Key ID for JWK
    pub key_id: Option<String>,

    /// Enable token blacklisting
    pub enable_blacklist: bool,

    /// Clock skew tolerance for token validation
    pub clock_skew: Duration,

    /// Required claims for token validation
    pub required_claims: Vec<String>,

    /// Enable JTI (JWT ID) claim for tracking
    pub enable_jti: bool,

    /// Token refresh settings
    pub refresh: RefreshTokenConfig,
}

/// JWT signing algorithm enum
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum JwtAlgorithm {
    /// HMAC with SHA-256
    HS256,
    /// HMAC with SHA-384
    HS384,
    /// HMAC with SHA-512
    HS512,
    /// RSA with SHA-256
    RS256,
    /// RSA with SHA-384
    RS384,
    /// RSA with SHA-512
    RS512,
    /// ECDSA with SHA-256
    ES256,
    /// ECDSA with SHA-384
    ES384,
    /// ECDSA with SHA-512
    ES512,
}

/// Refresh token configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RefreshTokenConfig {
    /// Enable automatic token refresh
    pub auto_refresh: bool,

    /// Refresh threshold (refresh when token expires within this duration)
    pub refresh_threshold: Duration,

    /// Maximum number of refresh attempts
    pub max_refresh_attempts: u32,

    /// Refresh token rotation (issue new refresh token on refresh)
    pub rotate_refresh_token: bool,

    /// Grace period for old refresh tokens after rotation
    pub rotation_grace_period: Duration,
}

/// JWT token claims structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JwtClaims {
    /// Issuer
    pub iss: String,

    /// Subject (user ID)
    pub sub: String,

    /// Audience
    pub aud: String,

    /// Expiration time (Unix timestamp)
    pub exp: i64,

    /// Not before (Unix timestamp)
    pub nbf: i64,

    /// Issued at (Unix timestamp)
    pub iat: i64,

    /// JWT ID
    pub jti: Option<String>,

    /// Tenant ID
    pub tenant_id: String,

    /// User permissions
    pub permissions: Vec<String>,

    /// User roles
    pub roles: Vec<String>,

    /// Token type (access, refresh)
    pub token_type: String,

    /// Session ID
    pub session_id: Option<String>,

    /// Device ID
    pub device_id: Option<String>,

    /// Client ID
    pub client_id: Option<String>,
}

impl JwtConfig {
    /// Create a new JWT configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate JWT configuration
    pub fn validate(&self) -> Result<()> {
        // Validate algorithm-specific keys
        match &self.algorithm {
            JwtAlgorithm::HS256 | JwtAlgorithm::HS384 | JwtAlgorithm::HS512 => {
                if self.secret.is_none() {
                    anyhow::bail!("Secret is required for HMAC algorithms");
                }

                // Validate secret strength
                if let Some(ref secret) = self.secret {
                    let decoded =
                        base64::decode(secret).context("Failed to decode JWT secret as base64")?;

                    if decoded.len() < 32 {
                        anyhow::bail!("JWT secret must be at least 256 bits (32 bytes)");
                    }
                }
            }
            JwtAlgorithm::RS256
            | JwtAlgorithm::RS384
            | JwtAlgorithm::RS512
            | JwtAlgorithm::ES256
            | JwtAlgorithm::ES384
            | JwtAlgorithm::ES512 => {
                if self.private_key.is_none() || self.public_key.is_none() {
                    anyhow::bail!("Private and public keys are required for RSA/ECDSA algorithms");
                }
            }
        }

        // Validate issuer and audience
        if self.issuer.is_empty() {
            anyhow::bail!("JWT issuer cannot be empty");
        }

        if self.audience.is_empty() {
            anyhow::bail!("JWT audience cannot be empty");
        }

        // Validate token TTL
        if self.access_token_ttl.as_secs() == 0 {
            anyhow::bail!("Access token TTL must be greater than 0");
        }

        if self.refresh_token_ttl.as_secs() == 0 {
            anyhow::bail!("Refresh token TTL must be greater than 0");
        }

        if self.refresh_token_ttl <= self.access_token_ttl {
            anyhow::bail!("Refresh token TTL must be greater than access token TTL");
        }

        // Validate refresh configuration
        if self.refresh.refresh_threshold >= self.access_token_ttl {
            anyhow::bail!("Refresh threshold must be less than access token TTL");
        }

        Ok(())
    }

    /// Get encoding key for JWT signing
    pub fn get_encoding_key(&self) -> Result<EncodingKey> {
        match &self.algorithm {
            JwtAlgorithm::HS256 | JwtAlgorithm::HS384 | JwtAlgorithm::HS512 => {
                let secret = self
                    .secret
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Secret not configured for HMAC algorithm"))?;

                let decoded = base64::decode(secret).context("Failed to decode JWT secret")?;

                Ok(EncodingKey::from_secret(&decoded))
            }
            JwtAlgorithm::RS256 | JwtAlgorithm::RS384 | JwtAlgorithm::RS512 => {
                let private_key = self.private_key.as_ref().ok_or_else(|| {
                    anyhow::anyhow!("Private key not configured for RSA algorithm")
                })?;

                EncodingKey::from_rsa_pem(private_key.as_bytes())
                    .context("Failed to parse RSA private key")
            }
            JwtAlgorithm::ES256 | JwtAlgorithm::ES384 | JwtAlgorithm::ES512 => {
                let private_key = self.private_key.as_ref().ok_or_else(|| {
                    anyhow::anyhow!("Private key not configured for ECDSA algorithm")
                })?;

                EncodingKey::from_ec_pem(private_key.as_bytes())
                    .context("Failed to parse ECDSA private key")
            }
        }
    }

    /// Get decoding key for JWT verification
    pub fn get_decoding_key(&self) -> Result<DecodingKey> {
        match &self.algorithm {
            JwtAlgorithm::HS256 | JwtAlgorithm::HS384 | JwtAlgorithm::HS512 => {
                let secret = self
                    .secret
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Secret not configured for HMAC algorithm"))?;

                let decoded = base64::decode(secret).context("Failed to decode JWT secret")?;

                Ok(DecodingKey::from_secret(&decoded))
            }
            JwtAlgorithm::RS256 | JwtAlgorithm::RS384 | JwtAlgorithm::RS512 => {
                let public_key = self.public_key.as_ref().ok_or_else(|| {
                    anyhow::anyhow!("Public key not configured for RSA algorithm")
                })?;

                DecodingKey::from_rsa_pem(public_key.as_bytes())
                    .context("Failed to parse RSA public key")
            }
            JwtAlgorithm::ES256 | JwtAlgorithm::ES384 | JwtAlgorithm::ES512 => {
                let public_key = self.public_key.as_ref().ok_or_else(|| {
                    anyhow::anyhow!("Public key not configured for ECDSA algorithm")
                })?;

                DecodingKey::from_ec_pem(public_key.as_bytes())
                    .context("Failed to parse ECDSA public key")
            }
        }
    }

    /// Get JWT header for token signing
    pub fn get_header(&self) -> Header {
        let mut header = Header::new(self.algorithm.to_jsonwebtoken_algorithm());

        if let Some(ref kid) = self.key_id {
            header.kid = Some(kid.clone());
        }

        header
    }

    /// Get JWT validation settings
    pub fn get_validation(&self) -> Validation {
        let mut validation = Validation::new(self.algorithm.to_jsonwebtoken_algorithm());

        validation.set_issuer(&[&self.issuer]);
        validation.set_audience(&[&self.audience]);
        validation.leeway = self.clock_skew.as_secs();

        // Set required claims
        for claim in &self.required_claims {
            validation.set_required_spec_claims(&[claim]);
        }

        validation
    }

    /// Generate a new JWT ID
    pub fn generate_jti(&self) -> Option<String> {
        if self.enable_jti {
            Some(Uuid::new_v4().to_string())
        } else {
            None
        }
    }

    /// Check if token should be refreshed
    pub fn should_refresh_token(&self, exp: i64) -> bool {
        if !self.refresh.auto_refresh {
            return false;
        }

        let now = chrono::Utc::now().timestamp();
        let time_until_expiry = exp - now;

        time_until_expiry <= self.refresh.refresh_threshold.as_secs() as i64
    }

    /// Generate default secret (for development only)
    pub fn generate_default_secret() -> String {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let secret: [u8; 32] = rng.gen();
        base64::encode(secret)
    }
}

impl JwtAlgorithm {
    /// Convert to jsonwebtoken Algorithm
    pub fn to_jsonwebtoken_algorithm(&self) -> Algorithm {
        match self {
            JwtAlgorithm::HS256 => Algorithm::HS256,
            JwtAlgorithm::HS384 => Algorithm::HS384,
            JwtAlgorithm::HS512 => Algorithm::HS512,
            JwtAlgorithm::RS256 => Algorithm::RS256,
            JwtAlgorithm::RS384 => Algorithm::RS384,
            JwtAlgorithm::RS512 => Algorithm::RS512,
            JwtAlgorithm::ES256 => Algorithm::ES256,
            JwtAlgorithm::ES384 => Algorithm::ES384,
            JwtAlgorithm::ES512 => Algorithm::ES512,
        }
    }
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            algorithm: JwtAlgorithm::HS256,
            issuer: "adx-core".to_string(),
            audience: "adx-core-users".to_string(),
            access_token_ttl: Duration::from_secs(900), // 15 minutes
            refresh_token_ttl: Duration::from_secs(86400 * 7), // 7 days
            secret: Some(Self::generate_default_secret()),
            private_key: None,
            public_key: None,
            key_id: None,
            enable_blacklist: true,
            clock_skew: Duration::from_secs(60), // 1 minute
            required_claims: vec!["sub".to_string(), "tenant_id".to_string()],
            enable_jti: true,
            refresh: RefreshTokenConfig::default(),
        }
    }
}

impl Default for RefreshTokenConfig {
    fn default() -> Self {
        Self {
            auto_refresh: true,
            refresh_threshold: Duration::from_secs(300), // 5 minutes
            max_refresh_attempts: 3,
            rotate_refresh_token: true,
            rotation_grace_period: Duration::from_secs(300), // 5 minutes
        }
    }
}

impl JwtClaims {
    /// Create new JWT claims
    pub fn new(
        config: &JwtConfig,
        user_id: String,
        tenant_id: String,
        permissions: Vec<String>,
        roles: Vec<String>,
        token_type: String,
    ) -> Self {
        let now = chrono::Utc::now().timestamp();
        let exp = match token_type.as_str() {
            "access" => now + config.access_token_ttl.as_secs() as i64,
            "refresh" => now + config.refresh_token_ttl.as_secs() as i64,
            _ => now + config.access_token_ttl.as_secs() as i64,
        };

        Self {
            iss: config.issuer.clone(),
            sub: user_id,
            aud: config.audience.clone(),
            exp,
            nbf: now,
            iat: now,
            jti: config.generate_jti(),
            tenant_id,
            permissions,
            roles,
            token_type,
            session_id: None,
            device_id: None,
            client_id: None,
        }
    }

    /// Check if token is expired
    pub fn is_expired(&self) -> bool {
        let now = chrono::Utc::now().timestamp();
        now >= self.exp
    }

    /// Check if token is not yet valid
    pub fn is_not_yet_valid(&self) -> bool {
        let now = chrono::Utc::now().timestamp();
        now < self.nbf
    }

    /// Get time until expiration in seconds
    pub fn time_until_expiry(&self) -> i64 {
        let now = chrono::Utc::now().timestamp();
        self.exp - now
    }

    /// Check if user has permission
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string())
    }

    /// Check if user has role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_config_default() {
        let config = JwtConfig::default();
        assert!(config.validate().is_ok());
        assert!(!config.issuer.is_empty());
        assert!(!config.audience.is_empty());
        assert!(config.secret.is_some());
    }

    #[test]
    fn test_jwt_config_validation() {
        let mut config = JwtConfig::default();

        // Test empty issuer
        config.issuer = "".to_string();
        assert!(config.validate().is_err());

        // Test empty audience
        config.issuer = "test".to_string();
        config.audience = "".to_string();
        assert!(config.validate().is_err());

        // Test invalid TTL
        config.audience = "test".to_string();
        config.access_token_ttl = Duration::from_secs(0);
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_jwt_claims_creation() {
        let config = JwtConfig::default();
        let claims = JwtClaims::new(
            &config,
            "user123".to_string(),
            "tenant123".to_string(),
            vec!["read".to_string()],
            vec!["user".to_string()],
            "access".to_string(),
        );

        assert_eq!(claims.sub, "user123");
        assert_eq!(claims.tenant_id, "tenant123");
        assert!(claims.has_permission("read"));
        assert!(claims.has_role("user"));
        assert!(!claims.is_expired());
    }

    #[test]
    fn test_algorithm_conversion() {
        let alg = JwtAlgorithm::HS256;
        assert_eq!(alg.to_jsonwebtoken_algorithm(), Algorithm::HS256);
    }

    #[test]
    fn test_should_refresh_token() {
        let config = JwtConfig::default();
        let now = chrono::Utc::now().timestamp();

        // Token that expires in 2 minutes (less than 5 minute threshold)
        let exp_soon = now + 120;
        assert!(config.should_refresh_token(exp_soon));

        // Token that expires in 10 minutes (more than 5 minute threshold)
        let exp_later = now + 600;
        assert!(!config.should_refresh_token(exp_later));
    }
}
