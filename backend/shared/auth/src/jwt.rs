//! JWT token handling utilities

use crate::{AuthError, AuthResult, JwtConfig};
use adx_shared_types::auth::{TokenClaims, TokenType};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// JWT token manager
pub struct JwtManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    config: JwtConfig,
}

impl JwtManager {
    /// Create a new JWT manager with the given configuration
    pub fn new(config: JwtConfig) -> Self {
        let encoding_key = EncodingKey::from_secret(config.secret.as_bytes());
        let decoding_key = DecodingKey::from_secret(config.secret.as_bytes());

        Self {
            encoding_key,
            decoding_key,
            config,
        }
    }

    /// Generate an access token
    pub fn generate_access_token(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        permissions: Vec<String>,
        roles: Vec<String>,
    ) -> AuthResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.access_token_expiration);

        let claims = TokenClaims {
            sub: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
            iss: self.config.issuer.clone(),
            aud: self.config.audience.clone(),
            jti: Uuid::new_v4().to_string(),
            token_type: TokenType::Access,
            permissions,
            roles,
        };

        let header = Header::new(self.config.algorithm);
        encode(&header, &claims, &self.encoding_key).map_err(AuthError::JwtError)
    }

    /// Generate a refresh token
    pub fn generate_refresh_token(&self, user_id: Uuid, tenant_id: Uuid) -> AuthResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.refresh_token_expiration);

        let claims = TokenClaims {
            sub: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            iat: now.timestamp(),
            exp: exp.timestamp(),
            iss: self.config.issuer.clone(),
            aud: self.config.audience.clone(),
            jti: Uuid::new_v4().to_string(),
            token_type: TokenType::Refresh,
            permissions: vec![],
            roles: vec![],
        };

        let header = Header::new(self.config.algorithm);
        encode(&header, &claims, &self.encoding_key).map_err(AuthError::JwtError)
    }

    /// Validate and decode a token
    pub fn validate_token(&self, token: &str) -> AuthResult<TokenClaims> {
        let mut validation = Validation::new(self.config.algorithm);
        validation.set_issuer(&[&self.config.issuer]);
        validation.set_audience(&[&self.config.audience]);

        let token_data = decode::<TokenClaims>(token, &self.decoding_key, &validation)
            .map_err(AuthError::JwtError)?;

        Ok(token_data.claims)
    }

    /// Extract token from Authorization header
    pub fn extract_token_from_header(auth_header: &str) -> AuthResult<&str> {
        if !auth_header.starts_with("Bearer ") {
            return Err(AuthError::InvalidToken);
        }

        let token = &auth_header[7..]; // Remove "Bearer " prefix
        if token.is_empty() {
            return Err(AuthError::InvalidToken);
        }

        Ok(token)
    }

    /// Check if token is expired
    pub fn is_token_expired(claims: &TokenClaims) -> bool {
        let now = Utc::now().timestamp();
        claims.exp < now
    }

    /// Get remaining token lifetime in seconds
    pub fn get_token_remaining_lifetime(claims: &TokenClaims) -> i64 {
        let now = Utc::now().timestamp();
        (claims.exp - now).max(0)
    }
}

/// Token pair containing access and refresh tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    /// Access token for API access
    pub access_token: String,
    /// Refresh token for token renewal
    pub refresh_token: String,
    /// Token type (always "Bearer")
    pub token_type: String,
    /// Access token expiration time in seconds
    pub expires_in: i64,
}

impl TokenPair {
    /// Create a new token pair
    pub fn new(access_token: String, refresh_token: String, expires_in: i64) -> Self {
        Self {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> JwtConfig {
        JwtConfig {
            secret: "test-secret-key".to_string(),
            algorithm: jsonwebtoken::Algorithm::HS256,
            access_token_expiration: 3600,
            refresh_token_expiration: 86400,
            issuer: "test".to_string(),
            audience: "test-api".to_string(),
        }
    }

    #[test]
    fn test_jwt_manager_creation() {
        let config = create_test_config();
        let _manager = JwtManager::new(config);
    }

    #[test]
    fn test_access_token_generation_and_validation() {
        let config = create_test_config();
        let manager = JwtManager::new(config);

        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let permissions = vec!["read".to_string(), "write".to_string()];
        let roles = vec!["user".to_string()];

        let token = manager
            .generate_access_token(user_id, tenant_id, permissions.clone(), roles.clone())
            .unwrap();

        let claims = manager.validate_token(&token).unwrap();

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.tenant_id, tenant_id.to_string());
        assert_eq!(claims.permissions, permissions);
        assert_eq!(claims.roles, roles);
        assert!(matches!(claims.token_type, TokenType::Access));
    }

    #[test]
    fn test_refresh_token_generation_and_validation() {
        let config = create_test_config();
        let manager = JwtManager::new(config);

        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token = manager.generate_refresh_token(user_id, tenant_id).unwrap();
        let claims = manager.validate_token(&token).unwrap();

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.tenant_id, tenant_id.to_string());
        assert!(matches!(claims.token_type, TokenType::Refresh));
        assert!(claims.permissions.is_empty());
        assert!(claims.roles.is_empty());
    }

    #[test]
    fn test_extract_token_from_header() {
        let header = "Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9";
        let token = JwtManager::extract_token_from_header(header).unwrap();
        assert_eq!(token, "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9");

        // Test invalid header
        let invalid_header = "Invalid header";
        assert!(JwtManager::extract_token_from_header(invalid_header).is_err());

        // Test empty token
        let empty_header = "Bearer ";
        assert!(JwtManager::extract_token_from_header(empty_header).is_err());
    }

    #[test]
    fn test_token_expiration_check() {
        let expired_claims = TokenClaims {
            sub: "user".to_string(),
            tenant_id: "tenant".to_string(),
            iat: 1000000000,
            exp: 1000000001, // Expired timestamp
            iss: "test".to_string(),
            aud: "test".to_string(),
            jti: "jti".to_string(),
            token_type: TokenType::Access,
            permissions: vec![],
            roles: vec![],
        };

        assert!(JwtManager::is_token_expired(&expired_claims));

        let future_claims = TokenClaims {
            exp: Utc::now().timestamp() + 3600, // 1 hour from now
            ..expired_claims
        };

        assert!(!JwtManager::is_token_expired(&future_claims));
    }

    #[test]
    fn test_token_remaining_lifetime() {
        let now = Utc::now().timestamp();
        let claims = TokenClaims {
            sub: "user".to_string(),
            tenant_id: "tenant".to_string(),
            iat: now,
            exp: now + 3600,
            iss: "test".to_string(),
            aud: "test".to_string(),
            jti: "jti".to_string(),
            token_type: TokenType::Access,
            permissions: vec![],
            roles: vec![],
        };

        let remaining = JwtManager::get_token_remaining_lifetime(&claims);
        assert!(remaining > 3500 && remaining <= 3600);

        // Test expired token
        let expired_claims = TokenClaims {
            exp: now - 100,
            ..claims
        };

        assert_eq!(JwtManager::get_token_remaining_lifetime(&expired_claims), 0);
    }

    #[test]
    fn test_token_pair_creation() {
        let pair = TokenPair::new(
            "access_token".to_string(),
            "refresh_token".to_string(),
            3600,
        );

        assert_eq!(pair.access_token, "access_token");
        assert_eq!(pair.refresh_token, "refresh_token");
        assert_eq!(pair.token_type, "Bearer");
        assert_eq!(pair.expires_in, 3600);
    }
}
