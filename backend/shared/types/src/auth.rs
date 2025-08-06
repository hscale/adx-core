//! Authentication and authorization types

use crate::{common::AdxError, EntityId, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

/// User entity representing a platform user
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    /// Unique user identifier
    pub id: EntityId,
    /// Tenant ID this user belongs to
    pub tenant_id: EntityId,
    /// User's email address (unique within tenant)
    pub email: String,
    /// User's display name
    pub display_name: String,
    /// User's first name
    pub first_name: Option<String>,
    /// User's last name
    pub last_name: Option<String>,
    /// User's avatar URL
    pub avatar_url: Option<String>,
    /// Whether the user's email is verified
    pub email_verified: bool,
    /// Whether the user account is active
    pub is_active: bool,
    /// Whether the user is a system administrator
    pub is_admin: bool,
    /// User's preferred language
    pub language: Option<String>,
    /// User's timezone
    pub timezone: Option<String>,
    /// Last login timestamp
    pub last_login_at: Option<Timestamp>,
    /// Account creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// Account deletion timestamp (soft delete)
    pub deleted_at: Option<Timestamp>,
}

/// User creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateUserRequest {
    /// User's email address
    #[validate(email, length(max = 255))]
    pub email: String,
    /// User's password
    #[validate(length(min = 8, max = 128))]
    pub password: String,
    /// User's display name
    #[validate(length(min = 1, max = 100))]
    pub display_name: String,
    /// User's first name
    #[validate(length(max = 50))]
    pub first_name: Option<String>,
    /// User's last name
    #[validate(length(max = 50))]
    pub last_name: Option<String>,
    /// User's preferred language
    pub language: Option<String>,
    /// User's timezone
    pub timezone: Option<String>,
}

/// User update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateUserRequest {
    /// User's display name
    #[validate(length(min = 1, max = 100))]
    pub display_name: Option<String>,
    /// User's first name
    #[validate(length(max = 50))]
    pub first_name: Option<String>,
    /// User's last name
    #[validate(length(max = 50))]
    pub last_name: Option<String>,
    /// User's avatar URL
    pub avatar_url: Option<String>,
    /// User's preferred language
    pub language: Option<String>,
    /// User's timezone
    pub timezone: Option<String>,
    /// Whether the user account is active
    pub is_active: Option<bool>,
}

/// Login request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct LoginRequest {
    /// User's email address
    #[validate(email)]
    pub email: String,
    /// User's password
    #[validate(length(min = 1))]
    pub password: String,
    /// Remember me flag for extended session
    pub remember_me: Option<bool>,
    /// MFA token if required
    pub mfa_token: Option<String>,
}

/// Login response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    /// JWT access token
    pub access_token: String,
    /// JWT refresh token
    pub refresh_token: String,
    /// Token type (always "Bearer")
    pub token_type: String,
    /// Token expiration time in seconds
    pub expires_in: u64,
    /// User information
    pub user: UserProfile,
    /// Whether MFA is required
    pub mfa_required: bool,
}

/// User profile information (without sensitive data)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserProfile {
    /// Unique user identifier
    pub id: EntityId,
    /// Tenant ID this user belongs to
    pub tenant_id: EntityId,
    /// User's email address
    pub email: String,
    /// User's display name
    pub display_name: String,
    /// User's first name
    pub first_name: Option<String>,
    /// User's last name
    pub last_name: Option<String>,
    /// User's avatar URL
    pub avatar_url: Option<String>,
    /// Whether the user is a system administrator
    pub is_admin: bool,
    /// User's preferred language
    pub language: Option<String>,
    /// User's timezone
    pub timezone: Option<String>,
    /// User's permissions within the tenant
    pub permissions: Vec<Permission>,
    /// User's roles within the tenant
    pub roles: Vec<Role>,
}

/// Session entity representing an active user session
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Session {
    /// Unique session identifier
    pub id: EntityId,
    /// User ID this session belongs to
    pub user_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Session token (hashed)
    pub token_hash: String,
    /// IP address of the client
    pub client_ip: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Whether this is a long-lived session
    pub is_persistent: bool,
    /// Session expiration timestamp
    pub expires_at: Timestamp,
    /// Last activity timestamp
    pub last_active_at: Timestamp,
    /// Session creation timestamp
    pub created_at: Timestamp,
    /// Session revocation timestamp
    pub revoked_at: Option<Timestamp>,
}

/// JWT token claims
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenClaims {
    /// Subject (user ID)
    pub sub: String,
    /// Tenant ID
    pub tenant_id: String,
    /// Issued at
    pub iat: i64,
    /// Expiration time
    pub exp: i64,
    /// Issuer
    pub iss: String,
    /// Audience
    pub aud: String,
    /// JWT ID
    pub jti: String,
    /// Token type
    pub token_type: TokenType,
    /// User permissions
    pub permissions: Vec<String>,
    /// User roles
    pub roles: Vec<String>,
}

/// Token type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    /// Access token for API access
    Access,
    /// Refresh token for token renewal
    Refresh,
    /// Email verification token
    EmailVerification,
    /// Password reset token
    PasswordReset,
    /// Invitation token
    Invitation,
}

/// Permission entity representing a specific action
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Permission {
    /// Unique permission identifier
    pub id: EntityId,
    /// Permission name (e.g., "users:create")
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Resource type this permission applies to
    pub resource_type: String,
    /// Action this permission allows
    pub action: String,
    /// Permission creation timestamp
    pub created_at: Timestamp,
}

/// Role entity representing a collection of permissions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Role {
    /// Unique role identifier
    pub id: EntityId,
    /// Tenant ID this role belongs to
    pub tenant_id: EntityId,
    /// Role name (e.g., "admin", "user")
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Whether this is a system-defined role
    pub is_system: bool,
    /// Permissions granted by this role
    pub permissions: Vec<Permission>,
    /// Role creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
}

/// User role assignment
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserRole {
    /// Unique assignment identifier
    pub id: EntityId,
    /// User ID
    pub user_id: EntityId,
    /// Role ID
    pub role_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Assignment creation timestamp
    pub created_at: Timestamp,
    /// Who assigned this role
    pub assigned_by: EntityId,
}

/// MFA (Multi-Factor Authentication) configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MfaConfig {
    /// Unique MFA configuration ID
    pub id: EntityId,
    /// User ID this configuration belongs to
    pub user_id: EntityId,
    /// MFA method type
    pub method_type: MfaMethodType,
    /// Whether this MFA method is enabled
    pub is_enabled: bool,
    /// Method-specific configuration data
    pub config_data: serde_json::Value,
    /// Backup codes (hashed)
    pub backup_codes: Option<Vec<String>>,
    /// Configuration creation timestamp
    pub created_at: Timestamp,
    /// Last verification timestamp
    pub last_used_at: Option<Timestamp>,
}

/// MFA method types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MfaMethodType {
    /// Time-based One-Time Password (TOTP)
    Totp,
    /// SMS-based verification
    Sms,
    /// Email-based verification
    Email,
    /// Hardware security keys (WebAuthn)
    WebAuthn,
}

/// Password reset request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PasswordResetRequest {
    /// User's email address
    #[validate(email)]
    pub email: String,
}

/// Password reset confirmation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PasswordResetConfirmRequest {
    /// Reset token
    pub token: String,
    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

/// Change password request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    /// Current password
    #[validate(length(min = 1))]
    pub current_password: String,
    /// New password
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

/// Email verification request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailVerificationRequest {
    /// Verification token
    pub token: String,
}

/// OAuth provider information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OAuthProvider {
    /// Provider name (e.g., "google", "github")
    pub name: String,
    /// Provider display name
    pub display_name: String,
    /// OAuth client ID
    pub client_id: String,
    /// Authorization URL
    pub auth_url: String,
    /// Token URL
    pub token_url: String,
    /// User info URL
    pub user_info_url: String,
    /// OAuth scopes
    pub scopes: Vec<String>,
    /// Whether this provider is enabled
    pub is_enabled: bool,
}

/// OAuth login request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct OAuthLoginRequest {
    /// OAuth provider name
    pub provider: String,
    /// Authorization code from OAuth provider
    pub code: String,
    /// Redirect URI used in OAuth flow
    pub redirect_uri: String,
    /// State parameter for CSRF protection
    pub state: Option<String>,
}

/// Authentication context for request processing
#[derive(Debug, Clone, PartialEq)]
pub struct AuthContext {
    /// Authenticated user
    pub user: User,
    /// Current session
    pub session: Session,
    /// User's permissions
    pub permissions: Vec<String>,
    /// User's roles
    pub roles: Vec<String>,
    /// Token claims
    pub token_claims: TokenClaims,
}

impl AuthContext {
    /// Check if the user has a specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string())
    }

    /// Check if the user has a specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }

    /// Check if the user is an admin
    pub fn is_admin(&self) -> bool {
        self.user.is_admin || self.has_role("admin")
    }

    /// Check if the user belongs to a specific tenant
    pub fn belongs_to_tenant(&self, tenant_id: &EntityId) -> bool {
        &self.user.tenant_id == tenant_id
    }

    /// Get the user's tenant ID
    pub fn tenant_id(&self) -> EntityId {
        self.user.tenant_id
    }

    /// Get the user's ID
    pub fn user_id(&self) -> EntityId {
        self.user.id
    }
}

/// Authentication errors specific to auth operations
#[derive(Debug, Clone, PartialEq)]
pub enum AuthError {
    /// Invalid credentials
    InvalidCredentials,
    /// Account is locked
    AccountLocked,
    /// Account is not verified
    AccountNotVerified,
    /// MFA is required
    MfaRequired,
    /// Invalid MFA token
    InvalidMfaToken,
    /// Token has expired
    TokenExpired,
    /// Token is invalid
    InvalidToken,
    /// Session has expired
    SessionExpired,
    /// Insufficient permissions
    InsufficientPermissions,
    /// User not found
    UserNotFound,
    /// Email already exists
    EmailAlreadyExists,
    /// Invalid OAuth state
    InvalidOAuthState,
    /// OAuth provider error
    OAuthProviderError(String),
}

impl From<AuthError> for AdxError {
    fn from(auth_error: AuthError) -> Self {
        match auth_error {
            AuthError::InvalidCredentials => AdxError::Authentication {
                message: "Invalid email or password".to_string(),
            },
            AuthError::AccountLocked => AdxError::Authentication {
                message: "Account is locked".to_string(),
            },
            AuthError::AccountNotVerified => AdxError::Authentication {
                message: "Account email is not verified".to_string(),
            },
            AuthError::MfaRequired => AdxError::Authentication {
                message: "Multi-factor authentication is required".to_string(),
            },
            AuthError::InvalidMfaToken => AdxError::Authentication {
                message: "Invalid MFA token".to_string(),
            },
            AuthError::TokenExpired => AdxError::Authentication {
                message: "Token has expired".to_string(),
            },
            AuthError::InvalidToken => AdxError::Authentication {
                message: "Invalid token".to_string(),
            },
            AuthError::SessionExpired => AdxError::Authentication {
                message: "Session has expired".to_string(),
            },
            AuthError::InsufficientPermissions => AdxError::Authorization {
                message: "Insufficient permissions".to_string(),
            },
            AuthError::UserNotFound => AdxError::NotFound {
                resource_type: "User".to_string(),
                resource_id: "unknown".to_string(),
            },
            AuthError::EmailAlreadyExists => AdxError::Conflict {
                message: "Email address already exists".to_string(),
            },
            AuthError::InvalidOAuthState => AdxError::Authentication {
                message: "Invalid OAuth state parameter".to_string(),
            },
            AuthError::OAuthProviderError(msg) => AdxError::ExternalService {
                service: "OAuth Provider".to_string(),
                message: msg,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_context_permissions() {
        let user = User {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            display_name: "Test User".to_string(),
            first_name: None,
            last_name: None,
            avatar_url: None,
            email_verified: true,
            is_active: true,
            is_admin: false,
            language: None,
            timezone: None,
            last_login_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            deleted_at: None,
        };

        let session = Session {
            id: Uuid::new_v4(),
            user_id: user.id,
            tenant_id: user.tenant_id,
            token_hash: "hash".to_string(),
            client_ip: None,
            user_agent: None,
            is_persistent: false,
            expires_at: chrono::Utc::now(),
            last_active_at: chrono::Utc::now(),
            created_at: chrono::Utc::now(),
            revoked_at: None,
        };

        let context = AuthContext {
            user: user.clone(),
            session,
            permissions: vec!["users:read".to_string(), "files:create".to_string()],
            roles: vec!["user".to_string()],
            token_claims: TokenClaims {
                sub: user.id.to_string(),
                tenant_id: user.tenant_id.to_string(),
                iat: 0,
                exp: 0,
                iss: "adx-core".to_string(),
                aud: "api".to_string(),
                jti: Uuid::new_v4().to_string(),
                token_type: TokenType::Access,
                permissions: vec!["users:read".to_string()],
                roles: vec!["user".to_string()],
            },
        };

        assert!(context.has_permission("users:read"));
        assert!(!context.has_permission("users:write"));
        assert!(context.has_role("user"));
        assert!(!context.has_role("admin"));
        assert!(!context.is_admin());
        assert!(context.belongs_to_tenant(&user.tenant_id));
    }

    #[test]
    fn test_auth_error_conversion() {
        let auth_error = AuthError::InvalidCredentials;
        let adx_error: AdxError = auth_error.into();

        match adx_error {
            AdxError::Authentication { message } => {
                assert_eq!(message, "Invalid email or password");
            }
            _ => panic!("Expected Authentication error"),
        }
    }
}
