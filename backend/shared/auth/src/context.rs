//! Authentication context utilities

use adx_shared_types::auth::AuthContext;
use axum::{
    extract::{FromRequest, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Extension trait for AuthContext to provide additional utilities
pub trait AuthContextExt {
    /// Check if the user has any of the specified permissions
    fn has_any_permission(&self, permissions: &[&str]) -> bool;

    /// Check if the user has all of the specified permissions
    fn has_all_permissions(&self, permissions: &[&str]) -> bool;

    /// Check if the user has any of the specified roles
    fn has_any_role(&self, roles: &[&str]) -> bool;

    /// Check if the user has all of the specified roles
    fn has_all_roles(&self, roles: &[&str]) -> bool;

    /// Get user metadata as a map
    fn get_user_metadata(&self) -> HashMap<String, String>;

    /// Check if the user can access a specific resource
    fn can_access_resource(&self, resource_type: &str, resource_id: &str) -> bool;
}

impl AuthContextExt for AuthContext {
    fn has_any_permission(&self, permissions: &[&str]) -> bool {
        permissions.iter().any(|&perm| self.has_permission(perm))
    }

    fn has_all_permissions(&self, permissions: &[&str]) -> bool {
        permissions.iter().all(|&perm| self.has_permission(perm))
    }

    fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|&role| self.has_role(role))
    }

    fn has_all_roles(&self, roles: &[&str]) -> bool {
        roles.iter().all(|&role| self.has_role(role))
    }

    fn get_user_metadata(&self) -> HashMap<String, String> {
        let mut metadata = HashMap::new();
        metadata.insert("user_id".to_string(), self.user.id.to_string());
        metadata.insert("tenant_id".to_string(), self.user.tenant_id.to_string());
        metadata.insert("email".to_string(), self.user.email.clone());
        metadata.insert("display_name".to_string(), self.user.display_name.clone());
        metadata.insert("is_admin".to_string(), self.user.is_admin.to_string());

        if let Some(language) = &self.user.language {
            metadata.insert("language".to_string(), language.clone());
        }

        if let Some(timezone) = &self.user.timezone {
            metadata.insert("timezone".to_string(), timezone.clone());
        }

        metadata
    }

    fn can_access_resource(&self, resource_type: &str, resource_id: &str) -> bool {
        // Basic resource access check - in real implementation, this would
        // check against database or permission system
        if self.is_admin() {
            return true;
        }

        // Check if user has permission for this resource type
        let permission = format!("{}:read", resource_type);
        if !self.has_permission(&permission) {
            return false;
        }

        // Additional checks could be implemented here based on resource ownership,
        // tenant isolation, etc.
        true
    }
}

/// Axum extractor for AuthContext
#[async_trait::async_trait]
impl<S> FromRequest<S> for AuthContext
where
    S: Send + Sync,
{
    type Rejection = AuthContextError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        req.extensions()
            .get::<AuthContext>()
            .cloned()
            .ok_or(AuthContextError::Missing)
    }
}

/// Error type for AuthContext extraction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthContextError {
    /// Auth context is missing from request
    Missing,
    /// Invalid auth context
    Invalid(String),
}

impl IntoResponse for AuthContextError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AuthContextError::Missing => (StatusCode::UNAUTHORIZED, "Authentication required"),
            AuthContextError::Invalid(msg) => (StatusCode::UNAUTHORIZED, msg.as_str()),
        };

        (status, message).into_response()
    }
}

impl std::fmt::Display for AuthContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthContextError::Missing => write!(f, "Authentication context missing"),
            AuthContextError::Invalid(msg) => write!(f, "Invalid authentication context: {}", msg),
        }
    }
}

impl std::error::Error for AuthContextError {}

/// Security context builder for creating auth contexts
pub struct SecurityContextBuilder {
    permissions: Vec<String>,
    roles: Vec<String>,
    metadata: HashMap<String, String>,
}

impl SecurityContextBuilder {
    /// Create a new security context builder
    pub fn new() -> Self {
        Self {
            permissions: Vec::new(),
            roles: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Add a permission
    pub fn permission(mut self, permission: impl Into<String>) -> Self {
        self.permissions.push(permission.into());
        self
    }

    /// Add multiple permissions
    pub fn permissions(mut self, permissions: Vec<String>) -> Self {
        self.permissions.extend(permissions);
        self
    }

    /// Add a role
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.roles.push(role.into());
        self
    }

    /// Add multiple roles
    pub fn roles(mut self, roles: Vec<String>) -> Self {
        self.roles.extend(roles);
        self
    }

    /// Add metadata
    pub fn metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Get the permissions
    pub fn get_permissions(&self) -> &[String] {
        &self.permissions
    }

    /// Get the roles
    pub fn get_roles(&self) -> &[String] {
        &self.roles
    }

    /// Get the metadata
    pub fn get_metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }
}

impl Default for SecurityContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Permission checker utility
pub struct PermissionChecker;

impl PermissionChecker {
    /// Check if permissions match a pattern
    pub fn matches_pattern(permission: &str, pattern: &str) -> bool {
        if pattern == "*" {
            return true;
        }

        if pattern.ends_with('*') {
            let prefix = &pattern[..pattern.len() - 1];
            return permission.starts_with(prefix);
        }

        permission == pattern
    }

    /// Check if user has permission based on patterns
    pub fn has_permission_pattern(permissions: &[String], required_permission: &str) -> bool {
        permissions.iter().any(|perm| {
            Self::matches_pattern(required_permission, perm) ||
            Self::matches_pattern(perm, required_permission)
        })
    }

    /// Get effective permissions from roles
    pub fn get_effective_permissions(roles: &[String]) -> Vec<String> {
        let mut permissions = Vec::new();

        for role in roles {
            match role.as_str() {
                "admin" => {
                    permissions.extend([
                        "*".to_string(), // Admin has all permissions
                    ]);
                }
                "user" => {
                    permissions.extend([
                        "files:read".to_string(),
                        "files:create".to_string(),
                        "workflows:read".to_string(),
                        "workflows:execute".to_string(),
                    ]);
                }
                "readonly" => {
                    permissions.extend([
                        "files:read".to_string(),
                        "workflows:read".to_string(),
                    ]);
                }
                _ => {
                    // Unknown role, no permissions
                }
            }
        }

        permissions.sort();
        permissions.dedup();
        permissions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adx_shared_types::auth::{User, Session, TokenClaims, TokenType};
    use chrono::Utc;

    fn create_test_auth_context() -> AuthContext {
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let user = User {
            id: user_id,
            tenant_id,
            email: "test@example.com".to_string(),
            display_name: "Test User".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            avatar_url: None,
            email_verified: true,
            is_active: true,
            is_admin: false,
            language: Some("en".to_string()),
            timezone: Some("UTC".to_string()),
            last_login_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        };

        let session = Session {
            id: Uuid::new_v4(),
            user_id,
            tenant_id,
            token_hash: "hash".to_string(),
            client_ip: None,
            user_agent: None,
            is_persistent: false,
            expires_at: Utc::now(),
            last_active_at: Utc::now(),
            created_at: Utc::now(),
            revoked_at: None,
        };

        let token_claims = TokenClaims {
            sub: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            iat: Utc::now().timestamp(),
            exp: Utc::now().timestamp() + 3600,
            iss: "test".to_string(),
            aud: "test".to_string(),
            jti: Uuid::new_v4().to_string(),
            token_type: TokenType::Access,
            permissions: vec!["files:read".to_string(), "workflows:execute".to_string()],
            roles: vec!["user".to_string()],
        };

        AuthContext {
            user,
            session,
            permissions: token_claims.permissions.clone(),
            roles: token_claims.roles.clone(),
            token_claims,
        }
    }

    #[test]
    fn test_auth_context_extensions() {
        let context = create_test_auth_context();

        // Test permission checks
        assert!(context.has_any_permission(&["files:read", "files:write"]));
        assert!(!context.has_all_permissions(&["files:read", "files:write"]));
        assert!(context.has_all_permissions(&["files:read"]));

        // Test role checks
        assert!(context.has_any_role(&["user", "admin"]));
        assert!(!context.has_all_roles(&["user", "admin"]));
        assert!(context.has_all_roles(&["user"]));

        // Test metadata
        let metadata = context.get_user_metadata();
        assert_eq!(metadata.get("email"), Some(&"test@example.com".to_string()));
        assert_eq!(metadata.get("language"), Some(&"en".to_string()));
        assert_eq!(metadata.get("timezone"), Some(&"UTC".to_string()));
    }

    #[test]
    fn test_security_context_builder() {
        let builder = SecurityContextBuilder::new()
            .permission("files:read")
            .permission("files:write")
            .role("user")
            .metadata("key", "value");

        assert_eq!(builder.get_permissions().len(), 2);
        assert_eq!(builder.get_roles().len(), 1);
        assert_eq!(builder.get_metadata().get("key"), Some(&"value".to_string()));
    }

    #[test]
    fn test_permission_checker() {
        // Test pattern matching
        assert!(PermissionChecker::matches_pattern("files:read", "*"));
        assert!(PermissionChecker::matches_pattern("files:read", "files:*"));
        assert!(PermissionChecker::matches_pattern("files:read", "files:read"));
        assert!(!PermissionChecker::matches_pattern("files:read", "workflows:*"));

        // Test permission patterns
        let permissions = vec!["files:*".to_string(), "workflows:read".to_string()];
        assert!(PermissionChecker::has_permission_pattern(&permissions, "files:read"));
        assert!(PermissionChecker::has_permission_pattern(&permissions, "files:write"));
        assert!(PermissionChecker::has_permission_pattern(&permissions, "workflows:read"));
        assert!(!PermissionChecker::has_permission_pattern(&permissions, "workflows:write"));

        // Test effective permissions
        let admin_permissions = PermissionChecker::get_effective_permissions(&["admin".to_string()]);
        assert!(admin_permissions.contains(&"*".to_string()));

        let user_permissions = PermissionChecker::get_effective_permissions(&["user".to_string()]);
        assert!(user_permissions.contains(&"files:read".to_string()));
        assert!(user_permissions.contains(&"workflows:read".to_string()));
    }
}
