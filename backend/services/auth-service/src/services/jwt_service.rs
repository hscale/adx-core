//! JWT Service for ADX CORE Authentication Service
//!
//! This service handles all JWT token operations including:
//! - Token generation and validation
//! - Token refresh and rotation
//! - Token blacklisting
//! - Claims management
//! - Security validations

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::config::jwt::{JwtClaims, JwtConfig};
use crate::models::{AuthError, AuthResult};

/// JWT token pair containing access and refresh tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    /// Access token for API authentication
    pub access_token: String,

    /// Refresh token for obtaining new access tokens
    pub refresh_token: String,

    /// Token type (always "Bearer")
    pub token_type: String,

    /// Access token expiration in seconds
    pub expires_in: i64,

    /// Refresh token expiration in seconds
    pub refresh_expires_in: i64,

    /// Access token expiration timestamp
    pub expires_at: DateTime<Utc>,

    /// Refresh token expiration timestamp
    pub refresh_expires_at: DateTime<Utc>,

    /// Token ID for tracking
    pub jti: Option<String>,
}

/// Token validation result
#[derive(Debug, Clone)]
pub struct TokenValidation {
    /// Validated claims
    pub claims: JwtClaims,

    /// Whether token needs refresh
    pub needs_refresh: bool,

    /// Token ID
    pub jti: Option<String>,

    /// Time until expiration
    pub expires_in: i64,
}

/// JWT service implementation
pub struct JwtService {
    /// JWT configuration
    config: JwtConfig,

    /// Encoding key for signing tokens
    encoding_key: EncodingKey,

    /// Decoding key for validating tokens
    decoding_key: DecodingKey,

    /// JWT header for token generation
    header: Header,

    /// JWT validation settings
    validation: Validation,
}

impl JwtService {
    /// Create a new JWT service
    pub fn new(config: JwtConfig) -> AuthResult<Self> {
        let encoding_key = config
            .get_encoding_key()
            .map_err(|e| AuthError::ConfigurationError(e.to_string()))?;

        let decoding_key = config
            .get_decoding_key()
            .map_err(|e| AuthError::ConfigurationError(e.to_string()))?;

        let header = config.get_header();
        let validation = config.get_validation();

        Ok(Self {
            config,
            encoding_key,
            decoding_key,
            header,
            validation,
        })
    }

    /// Generate a new token pair (access + refresh)
    pub fn generate_token_pair(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        permissions: Vec<String>,
        roles: Vec<String>,
        session_id: Option<String>,
        device_id: Option<String>,
        client_id: Option<String>,
    ) -> AuthResult<TokenPair> {
        // Generate access token
        let mut access_claims = JwtClaims::new(
            &self.config,
            user_id.to_string(),
            tenant_id.to_string(),
            permissions.clone(),
            roles.clone(),
            "access".to_string(),
        );

        access_claims.session_id = session_id.clone();
        access_claims.device_id = device_id.clone();
        access_claims.client_id = client_id.clone();

        let access_token =
            encode(&self.header, &access_claims, &self.encoding_key).map_err(|e| {
                AuthError::InternalError(format!("Failed to encode access token: {}", e))
            })?;

        // Generate refresh token
        let mut refresh_claims = JwtClaims::new(
            &self.config,
            user_id.to_string(),
            tenant_id.to_string(),
            vec![], // Refresh tokens don't need permissions
            vec![], // Refresh tokens don't need roles
            "refresh".to_string(),
        );

        refresh_claims.session_id = session_id;
        refresh_claims.device_id = device_id;
        refresh_claims.client_id = client_id;

        let refresh_token =
            encode(&self.header, &refresh_claims, &self.encoding_key).map_err(|e| {
                AuthError::InternalError(format!("Failed to encode refresh token: {}", e))
            })?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.access_token_ttl.as_secs() as i64,
            refresh_expires_in: self.config.refresh_token_ttl.as_secs() as i64,
            expires_at: DateTime::from_timestamp(access_claims.exp, 0)
                .unwrap_or_else(|| Utc::now()),
            refresh_expires_at: DateTime::from_timestamp(refresh_claims.exp, 0)
                .unwrap_or_else(|| Utc::now()),
            jti: access_claims.jti,
        })
    }

    /// Validate a JWT token
    pub fn validate_token(&self, token: &str) -> AuthResult<TokenValidation> {
        let token_data = decode::<JwtClaims>(token, &self.decoding_key, &self.validation).map_err(
            |e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
                jsonwebtoken::errors::ErrorKind::InvalidToken => AuthError::TokenInvalid,
                jsonwebtoken::errors::ErrorKind::InvalidSignature => AuthError::TokenInvalid,
                jsonwebtoken::errors::ErrorKind::InvalidAudience => AuthError::TokenInvalid,
                jsonwebtoken::errors::ErrorKind::InvalidIssuer => AuthError::TokenInvalid,
                _ => AuthError::TokenInvalid,
            },
        )?;

        let claims = token_data.claims;

        // Check if token is not yet valid
        if claims.is_not_yet_valid() {
            return Err(AuthError::TokenInvalid);
        }

        // Check if token needs refresh
        let needs_refresh = self.config.should_refresh_token(claims.exp);

        // Calculate time until expiration
        let expires_in = claims.time_until_expiry();

        Ok(TokenValidation {
            claims,
            needs_refresh,
            jti: token_data.claims.jti,
            expires_in,
        })
    }

    /// Refresh an access token using a refresh token
    pub fn refresh_token(
        &self,
        refresh_token: &str,
        permissions: Vec<String>,
        roles: Vec<String>,
    ) -> AuthResult<TokenPair> {
        // Validate refresh token
        let validation = self.validate_token(refresh_token)?;

        // Verify this is a refresh token
        if validation.claims.token_type != "refresh" {
            return Err(AuthError::TokenInvalid);
        }

        // Extract user information
        let user_id =
            Uuid::parse_str(&validation.claims.sub).map_err(|_| AuthError::TokenInvalid)?;

        let tenant_id =
            Uuid::parse_str(&validation.claims.tenant_id).map_err(|_| AuthError::TokenInvalid)?;

        // Generate new token pair
        self.generate_token_pair(
            user_id,
            tenant_id,
            permissions,
            roles,
            validation.claims.session_id,
            validation.claims.device_id,
            validation.claims.client_id,
        )
    }

    /// Extract user ID from token without full validation (for blacklist checks)
    pub fn extract_user_id(&self, token: &str) -> AuthResult<Uuid> {
        // Use a more lenient validation for extraction
        let mut validation = self.validation.clone();
        validation.validate_exp = false; // Don't validate expiration
        validation.validate_nbf = false; // Don't validate not before

        let token_data = decode::<JwtClaims>(token, &self.decoding_key, &validation)
            .map_err(|_| AuthError::TokenInvalid)?;

        Uuid::parse_str(&token_data.claims.sub).map_err(|_| AuthError::TokenInvalid)
    }

    /// Extract JWT ID from token
    pub fn extract_jti(&self, token: &str) -> AuthResult<Option<String>> {
        // Use a more lenient validation for extraction
        let mut validation = self.validation.clone();
        validation.validate_exp = false;
        validation.validate_nbf = false;

        let token_data = decode::<JwtClaims>(token, &self.decoding_key, &validation)
            .map_err(|_| AuthError::TokenInvalid)?;

        Ok(token_data.claims.jti)
    }

    /// Get token expiration time
    pub fn get_token_expiration(&self, token: &str) -> AuthResult<DateTime<Utc>> {
        let mut validation = self.validation.clone();
        validation.validate_exp = false;
        validation.validate_nbf = false;

        let token_data = decode::<JwtClaims>(token, &self.decoding_key, &validation)
            .map_err(|_| AuthError::TokenInvalid)?;

        DateTime::from_timestamp(token_data.claims.exp, 0).ok_or(AuthError::TokenInvalid)
    }

    /// Check if token is expired
    pub fn is_token_expired(&self, token: &str) -> bool {
        match self.get_token_expiration(token) {
            Ok(exp) => Utc::now() >= exp,
            Err(_) => true, // Consider invalid tokens as expired
        }
    }

    /// Generate a JWT for API keys (long-lived tokens)
    pub fn generate_api_key_token(
        &self,
        api_key_id: Uuid,
        tenant_id: Uuid,
        permissions: Vec<String>,
        expires_at: Option<DateTime<Utc>>,
    ) -> AuthResult<String> {
        let mut claims = JwtClaims {
            iss: self.config.issuer.clone(),
            sub: api_key_id.to_string(),
            aud: self.config.audience.clone(),
            exp: expires_at
                .unwrap_or_else(|| Utc::now() + chrono::Duration::days(365))
                .timestamp(),
            nbf: Utc::now().timestamp(),
            iat: Utc::now().timestamp(),
            jti: self.config.generate_jti(),
            tenant_id: tenant_id.to_string(),
            permissions,
            roles: vec![], // API keys don't have roles
            token_type: "api_key".to_string(),
            session_id: None,
            device_id: None,
            client_id: None,
        };

        encode(&self.header, &claims, &self.encoding_key)
            .map_err(|e| AuthError::InternalError(format!("Failed to encode API key token: {}", e)))
    }

    /// Validate an API key token
    pub fn validate_api_key_token(&self, token: &str) -> AuthResult<JwtClaims> {
        let validation = self.validate_token(token)?;

        // Verify this is an API key token
        if validation.claims.token_type != "api_key" {
            return Err(AuthError::TokenInvalid);
        }

        Ok(validation.claims)
    }

    /// Get JWT configuration (read-only)
    pub fn get_config(&self) -> &JwtConfig {
        &self.config
    }

    /// Generate a secure token ID
    pub fn generate_jti(&self) -> Option<String> {
        self.config.generate_jti()
    }
}

impl Clone for JwtService {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            encoding_key: self.encoding_key.clone(),
            decoding_key: self.decoding_key.clone(),
            header: self.header.clone(),
            validation: self.validation.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::jwt::JwtAlgorithm;

    fn create_test_jwt_service() -> JwtService {
        let mut config = JwtConfig::default();
        config.algorithm = JwtAlgorithm::HS256;
        config.secret = Some(base64::encode(b"test_secret_key_32_bytes_long"));

        JwtService::new(config).unwrap()
    }

    #[test]
    fn test_generate_and_validate_token_pair() {
        let service = create_test_jwt_service();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let permissions = vec!["read".to_string(), "write".to_string()];
        let roles = vec!["user".to_string()];

        let token_pair = service
            .generate_token_pair(
                user_id,
                tenant_id,
                permissions.clone(),
                roles.clone(),
                Some("session123".to_string()),
                None,
                None,
            )
            .unwrap();

        // Validate access token
        let validation = service.validate_token(&token_pair.access_token).unwrap();
        assert_eq!(validation.claims.sub, user_id.to_string());
        assert_eq!(validation.claims.tenant_id, tenant_id.to_string());
        assert_eq!(validation.claims.permissions, permissions);
        assert_eq!(validation.claims.roles, roles);
        assert_eq!(validation.claims.token_type, "access");

        // Validate refresh token
        let refresh_validation = service.validate_token(&token_pair.refresh_token).unwrap();
        assert_eq!(refresh_validation.claims.sub, user_id.to_string());
        assert_eq!(refresh_validation.claims.token_type, "refresh");
    }

    #[test]
    fn test_refresh_token() {
        let service = create_test_jwt_service();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let permissions = vec!["read".to_string()];
        let roles = vec!["user".to_string()];

        let token_pair = service
            .generate_token_pair(
                user_id,
                tenant_id,
                permissions.clone(),
                roles.clone(),
                Some("session123".to_string()),
                None,
                None,
            )
            .unwrap();

        let new_permissions = vec!["read".to_string(), "write".to_string()];
        let new_roles = vec!["admin".to_string()];

        let new_token_pair = service
            .refresh_token(
                &token_pair.refresh_token,
                new_permissions.clone(),
                new_roles.clone(),
            )
            .unwrap();

        // Validate new access token has updated permissions
        let validation = service
            .validate_token(&new_token_pair.access_token)
            .unwrap();
        assert_eq!(validation.claims.permissions, new_permissions);
        assert_eq!(validation.claims.roles, new_roles);
    }

    #[test]
    fn test_extract_user_id() {
        let service = create_test_jwt_service();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token_pair = service
            .generate_token_pair(user_id, tenant_id, vec![], vec![], None, None, None)
            .unwrap();

        let extracted_user_id = service.extract_user_id(&token_pair.access_token).unwrap();
        assert_eq!(extracted_user_id, user_id);
    }

    #[test]
    fn test_api_key_token() {
        let service = create_test_jwt_service();
        let api_key_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let permissions = vec!["api:read".to_string(), "api:write".to_string()];

        let api_token = service
            .generate_api_key_token(api_key_id, tenant_id, permissions.clone(), None)
            .unwrap();

        let claims = service.validate_api_key_token(&api_token).unwrap();
        assert_eq!(claims.sub, api_key_id.to_string());
        assert_eq!(claims.tenant_id, tenant_id.to_string());
        assert_eq!(claims.permissions, permissions);
        assert_eq!(claims.token_type, "api_key");
    }

    #[test]
    fn test_token_expiration_check() {
        let service = create_test_jwt_service();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token_pair = service
            .generate_token_pair(user_id, tenant_id, vec![], vec![], None, None, None)
            .unwrap();

        // Token should not be expired immediately after generation
        assert!(!service.is_token_expired(&token_pair.access_token));

        // Test expiration extraction
        let expiration = service
            .get_token_expiration(&token_pair.access_token)
            .unwrap();
        assert!(expiration > Utc::now());
    }

    #[test]
    fn test_invalid_token_validation() {
        let service = create_test_jwt_service();

        // Test with invalid token
        let result = service.validate_token("invalid.token.here");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::TokenInvalid));

        // Test with empty token
        let result = service.validate_token("");
        assert!(result.is_err());
    }

    #[test]
    fn test_wrong_token_type_for_refresh() {
        let service = create_test_jwt_service();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token_pair = service
            .generate_token_pair(user_id, tenant_id, vec![], vec![], None, None, None)
            .unwrap();

        // Try to refresh using access token instead of refresh token
        let result = service.refresh_token(&token_pair.access_token, vec![], vec![]);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::TokenInvalid));
    }
}
