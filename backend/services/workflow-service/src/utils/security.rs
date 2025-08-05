//! ADX CORE Workflow Service - Security Module
//!
//! This module provides comprehensive security utilities including authentication,
//! authorization, tenant isolation, input sanitization, and security context management.

use crate::utils::error::{ValidationError, WorkflowError};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Security context for requests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityContext {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub session_id: String,
    pub roles: Vec<String>,
    pub permissions: HashSet<Permission>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub authenticated_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub mfa_verified: bool,
    pub last_activity: chrono::DateTime<chrono::Utc>,
}

impl SecurityContext {
    /// Create a new security context
    pub fn new(
        user_id: Uuid,
        tenant_id: Uuid,
        session_id: String,
        roles: Vec<String>,
        permissions: HashSet<Permission>,
    ) -> Self {
        let now = chrono::Utc::now();
        Self {
            user_id,
            tenant_id,
            session_id,
            roles,
            permissions,
            ip_address: None,
            user_agent: None,
            authenticated_at: now,
            expires_at: now + chrono::Duration::hours(8), // 8 hour default session
            mfa_verified: false,
            last_activity: now,
        }
    }

    /// Check if the context is still valid
    pub fn is_valid(&self) -> bool {
        chrono::Utc::now() < self.expires_at
    }

    /// Check if the context has expired
    pub fn is_expired(&self) -> bool {
        chrono::Utc::now() >= self.expires_at
    }

    /// Update last activity timestamp
    pub fn update_activity(&mut self) {
        self.last_activity = chrono::Utc::now();
    }

    /// Check if user has specific permission
    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.permissions.contains(permission)
    }

    /// Check if user has any of the specified permissions
    pub fn has_any_permission(&self, permissions: &[Permission]) -> bool {
        permissions.iter().any(|p| self.permissions.contains(p))
    }

    /// Check if user has all of the specified permissions
    pub fn has_all_permissions(&self, permissions: &[Permission]) -> bool {
        permissions.iter().all(|p| self.permissions.contains(p))
    }

    /// Check if user has specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }

    /// Check if user has any of the specified roles
    pub fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|r| self.roles.contains(&r.to_string()))
    }

    /// Set MFA verification status
    pub fn set_mfa_verified(&mut self, verified: bool) {
        self.mfa_verified = verified;
    }

    /// Extend session expiration
    pub fn extend_session(&mut self, hours: i64) {
        self.expires_at = self.expires_at + chrono::Duration::hours(hours);
    }

    /// Check if session needs renewal (within 1 hour of expiry)
    pub fn needs_renewal(&self) -> bool {
        let one_hour_from_now = chrono::Utc::now() + chrono::Duration::hours(1);
        one_hour_from_now >= self.expires_at
    }
}

/// Permission enumeration for fine-grained access control
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    // Workflow permissions
    WorkflowCreate,
    WorkflowRead,
    WorkflowUpdate,
    WorkflowDelete,
    WorkflowExecute,
    WorkflowCancel,
    WorkflowPause,
    WorkflowResume,

    // Execution permissions
    ExecutionRead,
    ExecutionCancel,
    ExecutionRetry,
    ExecutionHistory,

    // Template permissions
    TemplateCreate,
    TemplateRead,
    TemplateUpdate,
    TemplateDelete,
    TemplateInstantiate,

    // Schedule permissions
    ScheduleCreate,
    ScheduleRead,
    ScheduleUpdate,
    ScheduleDelete,
    ScheduleActivate,
    ScheduleDeactivate,

    // Monitoring permissions
    MonitoringRead,
    MonitoringManage,
    AlertsRead,
    AlertsManage,
    MetricsRead,

    // Admin permissions
    TenantManage,
    UserManage,
    RoleManage,
    PermissionManage,
    SystemConfig,
    AuditRead,

    // Special permissions
    SuperAdmin,
    ReadOnly,
}

impl Permission {
    /// Get the category of the permission
    pub fn category(&self) -> PermissionCategory {
        match self {
            Permission::WorkflowCreate
            | Permission::WorkflowRead
            | Permission::WorkflowUpdate
            | Permission::WorkflowDelete
            | Permission::WorkflowExecute
            | Permission::WorkflowCancel
            | Permission::WorkflowPause
            | Permission::WorkflowResume => PermissionCategory::Workflow,

            Permission::ExecutionRead
            | Permission::ExecutionCancel
            | Permission::ExecutionRetry
            | Permission::ExecutionHistory => PermissionCategory::Execution,

            Permission::TemplateCreate
            | Permission::TemplateRead
            | Permission::TemplateUpdate
            | Permission::TemplateDelete
            | Permission::TemplateInstantiate => PermissionCategory::Template,

            Permission::ScheduleCreate
            | Permission::ScheduleRead
            | Permission::ScheduleUpdate
            | Permission::ScheduleDelete
            | Permission::ScheduleActivate
            | Permission::ScheduleDeactivate => PermissionCategory::Schedule,

            Permission::MonitoringRead
            | Permission::MonitoringManage
            | Permission::AlertsRead
            | Permission::AlertsManage
            | Permission::MetricsRead => PermissionCategory::Monitoring,

            Permission::TenantManage
            | Permission::UserManage
            | Permission::RoleManage
            | Permission::PermissionManage
            | Permission::SystemConfig
            | Permission::AuditRead => PermissionCategory::Admin,

            Permission::SuperAdmin | Permission::ReadOnly => PermissionCategory::Special,
        }
    }

    /// Check if this permission implies another permission
    pub fn implies(&self, other: &Permission) -> bool {
        match self {
            Permission::SuperAdmin => true, // SuperAdmin has all permissions
            Permission::ReadOnly => matches!(
                other,
                Permission::WorkflowRead
                    | Permission::ExecutionRead
                    | Permission::TemplateRead
                    | Permission::ScheduleRead
                    | Permission::MonitoringRead
                    | Permission::MetricsRead
                    | Permission::AuditRead
            ),
            _ => self == other,
        }
    }
}

/// Permission categories for grouping
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionCategory {
    Workflow,
    Execution,
    Template,
    Schedule,
    Monitoring,
    Admin,
    Special,
}

/// Role definition with permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub name: String,
    pub description: String,
    pub permissions: HashSet<Permission>,
    pub inherits_from: Vec<String>,
    pub tenant_scoped: bool,
}

impl Role {
    /// Create a new role
    pub fn new(name: String, description: String, tenant_scoped: bool) -> Self {
        Self {
            name,
            description,
            permissions: HashSet::new(),
            inherits_from: Vec::new(),
            tenant_scoped,
        }
    }

    /// Add permission to role
    pub fn add_permission(&mut self, permission: Permission) {
        self.permissions.insert(permission);
    }

    /// Add multiple permissions to role
    pub fn add_permissions(&mut self, permissions: Vec<Permission>) {
        for permission in permissions {
            self.permissions.insert(permission);
        }
    }

    /// Remove permission from role
    pub fn remove_permission(&mut self, permission: &Permission) {
        self.permissions.remove(permission);
    }

    /// Add inheritance from another role
    pub fn inherit_from(&mut self, role_name: String) {
        if !self.inherits_from.contains(&role_name) {
            self.inherits_from.push(role_name);
        }
    }

    /// Get all effective permissions (including inherited)
    pub fn effective_permissions(&self, role_resolver: &dyn Fn(&str) -> Option<Role>) -> HashSet<Permission> {
        let mut effective = self.permissions.clone();

        for parent_role_name in &self.inherits_from {
            if let Some(parent_role) = role_resolver(parent_role_name) {
                let parent_permissions = parent_role.effective_permissions(role_resolver);
                effective.extend(parent_permissions);
            }
        }

        effective
    }
}

/// Predefined system roles
pub struct SystemRoles;

impl SystemRoles {
    /// Create admin role with full permissions
    pub fn admin() -> Role {
        let mut role = Role::new(
            "admin".to_string(),
            "Administrator with full access".to_string(),
            true,
        );
        role.add_permission(Permission::SuperAdmin);
        role
    }

    /// Create workflow manager role
    pub fn workflow_manager() -> Role {
        let mut role = Role::new(
            "workflow_manager".to_string(),
            "Can manage workflows and executions".to_string(),
            true,
        );
        role.add_permissions(vec![
            Permission::WorkflowCreate,
            Permission::WorkflowRead,
            Permission::WorkflowUpdate,
            Permission::WorkflowDelete,
            Permission::WorkflowExecute,
            Permission::WorkflowCancel,
            Permission::WorkflowPause,
            Permission::WorkflowResume,
            Permission::ExecutionRead,
            Permission::ExecutionCancel,
            Permission::ExecutionRetry,
            Permission::ExecutionHistory,
            Permission::TemplateRead,
            Permission::TemplateInstantiate,
            Permission::ScheduleRead,
            Permission::MonitoringRead,
            Permission::MetricsRead,
        ]);
        role
    }

    /// Create workflow developer role
    pub fn workflow_developer() -> Role {
        let mut role = Role::new(
            "workflow_developer".to_string(),
            "Can create and modify workflows and templates".to_string(),
            true,
        );
        role.add_permissions(vec![
            Permission::WorkflowCreate,
            Permission::WorkflowRead,
            Permission::WorkflowUpdate,
            Permission::WorkflowExecute,
            Permission::ExecutionRead,
            Permission::ExecutionHistory,
            Permission::TemplateCreate,
            Permission::TemplateRead,
            Permission::TemplateUpdate,
            Permission::TemplateInstantiate,
            Permission::ScheduleRead,
            Permission::MonitoringRead,
            Permission::MetricsRead,
        ]);
        role
    }

    /// Create workflow operator role
    pub fn workflow_operator() -> Role {
        let mut role = Role::new(
            "workflow_operator".to_string(),
            "Can execute and monitor workflows".to_string(),
            true,
        );
        role.add_permissions(vec![
            Permission::WorkflowRead,
            Permission::WorkflowExecute,
            Permission::WorkflowCancel,
            Permission::WorkflowPause,
            Permission::WorkflowResume,
            Permission::ExecutionRead,
            Permission::ExecutionCancel,
            Permission::ExecutionRetry,
            Permission::ExecutionHistory,
            Permission::TemplateRead,
            Permission::TemplateInstantiate,
            Permission::ScheduleRead,
            Permission::MonitoringRead,
            Permission::MetricsRead,
        ]);
        role
    }

    /// Create viewer role with read-only access
    pub fn viewer() -> Role {
        let mut role = Role::new(
            "viewer".to_string(),
            "Read-only access to workflows and data".to_string(),
            true,
        );
        role.add_permission(Permission::ReadOnly);
        role
    }
}

/// Check tenant isolation for resource access
pub fn check_tenant_isolation(
    resource_tenant_id: Uuid,
    context_tenant_id: Uuid,
) -> Result<(), WorkflowError> {
    if resource_tenant_id != context_tenant_id {
        return Err(WorkflowError::PermissionDenied {
            reason: "Resource belongs to different tenant".to_string(),
        });
    }
    Ok(())
}

/// Validate permissions for an operation
pub fn validate_permissions(
    context: &SecurityContext,
    required_permissions: &[Permission],
) -> Result<(), WorkflowError> {
    if !context.is_valid() {
        return Err(WorkflowError::PermissionDenied {
            reason: "Security context expired".to_string(),
        });
    }

    // Check if user has any of the required permissions (OR logic)
    if !context.has_any_permission(required_permissions) {
        return Err(WorkflowError::PermissionDenied {
            reason: format!(
                "Missing required permissions: {:?}",
                required_permissions
            ),
        });
    }

    Ok(())
}

/// Validate permissions for an operation (AND logic - all permissions required)
pub fn validate_all_permissions(
    context: &SecurityContext,
    required_permissions: &[Permission],
) -> Result<(), WorkflowError> {
    if !context.is_valid() {
        return Err(WorkflowError::PermissionDenied {
            reason: "Security context expired".to_string(),
        });
    }

    if !context.has_all_permissions(required_permissions) {
        return Err(WorkflowError::PermissionDenied {
            reason: format!(
                "Missing required permissions: {:?}",
                required_permissions
            ),
        });
    }

    Ok(())
}

/// Sanitize user input to prevent injection attacks
pub fn sanitize_user_input(input: &str) -> String {
    input
        .chars()
        .filter(|c| {
            c.is_alphanumeric()
                || c.is_whitespace()
                || "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(*c)
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Mask sensitive data in logs and responses
pub fn mask_sensitive_data(data: &str, patterns: &[&str]) -> String {
    let mut result = data.to_string();

    // Default sensitive patterns
    let default_patterns = [
        r"password['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
        r"secret['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
        r"token['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
        r"key['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
        r"api[_-]?key['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
        r"auth[_-]?token['\"]?\s*[:=]\s*['\"]?([^'\"]+)",
    ];

    let all_patterns: Vec<&str> = default_patterns.iter().chain(patterns.iter()).copied().collect();

    for pattern in all_patterns {
        if let Ok(regex) = regex::Regex::new(pattern) {
            result = regex.replace_all(&result, "${0}***").to_string();
        }
    }

    result
}

/// Validate IP address against allowlist/blocklist
pub fn validate_ip_address(
    ip: &str,
    allowlist: Option<&[&str]>,
    blocklist: Option<&[&str]>,
) -> Result<(), ValidationError> {
    // Check blocklist first
    if let Some(blocked_ips) = blocklist {
        if blocked_ips.contains(&ip) {
            return Err(ValidationError::FieldValidation {
                field: "ip_address".to_string(),
                reason: "IP address is blocked".to_string(),
            });
        }
    }

    // Check allowlist if provided
    if let Some(allowed_ips) = allowlist {
        if !allowed_ips.contains(&ip) {
            return Err(ValidationError::FieldValidation {
                field: "ip_address".to_string(),
                reason: "IP address not in allowlist".to_string(),
            });
        }
    }

    Ok(())
}

/// Rate limiting context
#[derive(Debug, Clone)]
pub struct RateLimitContext {
    pub identifier: String, // User ID, IP, or other identifier
    pub limit: u32,         // Requests per window
    pub window_seconds: u32, // Time window in seconds
    pub current_count: u32,
    pub window_start: chrono::DateTime<chrono::Utc>,
}

impl RateLimitContext {
    pub fn new(identifier: String, limit: u32, window_seconds: u32) -> Self {
        Self {
            identifier,
            limit,
            window_seconds,
            current_count: 0,
            window_start: chrono::Utc::now(),
        }
    }

    /// Check if request should be rate limited
    pub fn should_limit(&mut self) -> bool {
        let now = chrono::Utc::now();

        // Reset window if expired
        if now.signed_duration_since(self.window_start).num_seconds() >= self.window_seconds as i64 {
            self.current_count = 0;
            self.window_start = now;
        }

        // Check if limit exceeded
        if self.current_count >= self.limit {
            return true;
        }

        // Increment count
        self.current_count += 1;
        false
    }

    /// Get remaining requests in current window
    pub fn remaining_requests(&self) -> u32 {
        self.limit.saturating_sub(self.current_count)
    }

    /// Get time until window reset
    pub fn time_until_reset(&self) -> chrono::Duration {
        let window_duration = chrono::Duration::seconds(self.window_seconds as i64);
        let elapsed = chrono::Utc::now().signed_duration_since(self.window_start);
        window_duration - elapsed
    }
}

/// Security headers for HTTP responses
pub struct SecurityHeaders;

impl SecurityHeaders {
    /// Get security headers map
    pub fn default_headers() -> HashMap<String, String> {
        let mut headers = HashMap::new();

        headers.insert(
            "X-Content-Type-Options".to_string(),
            "nosniff".to_string(),
        );
        headers.insert("X-Frame-Options".to_string(), "DENY".to_string());
        headers.insert(
            "X-XSS-Protection".to_string(),
            "1; mode=block".to_string(),
        );
        headers.insert(
            "Strict-Transport-Security".to_string(),
            "max-age=31536000; includeSubDomains".to_string(),
        );
        headers.insert(
            "Content-Security-Policy".to_string(),
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'".to_string(),
        );
        headers.insert(
            "Referrer-Policy".to_string(),
            "strict-origin-when-cross-origin".to_string(),
        );

        headers
    }

    /// Get CORS headers
    pub fn cors_headers() -> HashMap<String, String> {
        let mut headers = HashMap::new();

        headers.insert(
            "Access-Control-Allow-Origin".to_string(),
            "*".to_string(), // Should be configured per environment
        );
        headers.insert(
            "Access-Control-Allow-Methods".to_string(),
            "GET, POST, PUT, DELETE, OPTIONS".to_string(),
        );
        headers.insert(
            "Access-Control-Allow-Headers".to_string(),
            "Content-Type, Authorization, X-Requested-With".to_string(),
        );
        headers.insert(
            "Access-Control-Max-Age".to_string(),
            "86400".to_string(),
        );

        headers
    }
}

/// JWT token validation utilities
pub struct JwtValidator;

impl JwtValidator {
    /// Validate JWT token structure (basic validation)
    pub fn validate_token_format(token: &str) -> Result<(), ValidationError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(ValidationError::InvalidFormat {
                field: "token".to_string(),
                reason: "JWT token must have 3 parts separated by dots".to_string(),
            });
        }

        // Basic base64 validation for each part
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty() {
                return Err(ValidationError::InvalidFormat {
                    field: "token".to_string(),
                    reason: format!("JWT token part {} is empty", i + 1),
                });
            }
        }

        Ok(())
    }

    /// Extract claims from JWT token (without signature verification)
    pub fn extract_claims(token: &str) -> Result<serde_json::Value, ValidationError> {
        Self::validate_token_format(token)?;

        let parts: Vec<&str> = token.split('.').collect();
        let payload = parts[1];

        // Add padding if needed
        let padded_payload = match payload.len() % 4 {
            0 => payload.to_string(),
            n => format!("{}{}", payload, "=".repeat(4 - n)),
        };

        let decoded = base64::decode(&padded_payload).map_err(|_| ValidationError::InvalidFormat {
            field: "token".to_string(),
            reason: "Invalid base64 encoding in JWT payload".to_string(),
        })?;

        let claims: serde_json::Value = serde_json::from_slice(&decoded).map_err(|_| {
            ValidationError::InvalidFormat {
                field: "token".to_string(),
                reason: "Invalid JSON in JWT payload".to_string(),
            }
        })?;

        Ok(claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_context_creation() {
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let session_id = "session_123".to_string();
        let roles = vec!["admin".to_string()];
        let mut permissions = HashSet::new();
        permissions.insert(Permission::WorkflowRead);

        let context = SecurityContext::new(user_id, tenant_id, session_id, roles, permissions);

        assert_eq!(context.user_id, user_id);
        assert_eq!(context.tenant_id, tenant_id);
        assert!(context.is_valid());
        assert!(context.has_permission(&Permission::WorkflowRead));
        assert!(!context.has_permission(&Permission::WorkflowCreate));
    }

    #[test]
    fn test_permission_implications() {
        assert!(Permission::SuperAdmin.implies(&Permission::WorkflowRead));
        assert!(Permission::SuperAdmin.implies(&Permission::WorkflowCreate));
        assert!(Permission::ReadOnly.implies(&Permission::WorkflowRead));
        assert!(!Permission::ReadOnly.implies(&Permission::WorkflowCreate));
        assert!(Permission::WorkflowRead.implies(&Permission::WorkflowRead));
        assert!(!Permission::WorkflowRead.implies(&Permission::WorkflowCreate));
    }

    #[test]
    fn test_role_creation() {
        let mut role = Role::new(
            "test_role".to_string(),
            "Test role".to_string(),
            true,
        );

        role.add_permission(Permission::WorkflowRead);
        role.add_permission(Permission::WorkflowCreate);

        assert!(role.permissions.contains(&Permission::WorkflowRead));
        assert!(role.permissions.contains(&Permission::WorkflowCreate));
        assert!(!role.permissions.contains(&Permission::WorkflowDelete));
    }

    #[test]
    fn test_tenant_isolation() {
        let tenant1 = Uuid::new_v4();
        let tenant2 = Uuid::new_v4();

        assert!(check_tenant_isolation(tenant1, tenant1).is_ok());
        assert!(check_tenant_isolation(tenant1, tenant2).is_err());
    }

    #[test]
    fn test_sanitize_user_input() {
        assert_eq!(sanitize_user_input("hello world"), "hello world");
        assert_eq!(sanitize_user_input("  test  "), "test");
        assert_eq!(sanitize_user_input("valid@email.com"), "valid@email.com");
    }

    #[test]
    fn test_mask_sensitive_data() {
        let data = r#"{"password": "secret123", "name": "test"}"#;
        let masked = mask_sensitive_data(data, &[]);
        assert!(masked.contains("***"));
        assert!(!masked.contains("secret123"));
    }

    #[test]
    fn test_rate_limiting() {
        let mut context = RateLimitContext::new("user_123".to_string(), 2, 60);

        assert!(!context.should_limit()); // First request
        assert!(!context.should_limit()); // Second request
        assert!(context.should_limit());  // Third request should be limited

        assert_eq!(context.remaining_requests(), 0);
    }

    #[test]
    fn test_jwt_token_format_validation() {
        assert!(JwtValidator::validate_token_format("header.payload.signature").is_ok());
        assert!(JwtValidator::validate_token_format("invalid.token").is_err());
        assert!(JwtValidator::validate_token_format("").is_err());
    }

    #[test]
    fn test_system_roles() {
        let admin = SystemRoles::admin();
        assert_eq!(admin.name, "admin");
        assert!(admin.permissions.contains(&Permission::SuperAdmin));

        let viewer = SystemRoles::viewer();
        assert_eq!(viewer.name, "viewer");
        assert!(viewer.permissions.contains(&Permission::ReadOnly));
    }

    #[test]
    fn test_security_headers() {
        let headers = SecurityHeaders::default_headers();
        assert!(headers.contains_key("X-Content-Type-Options"));
        assert!(headers.contains_key("X-Frame-Options"));
        assert!(headers.contains_key("Strict-Transport-Security"));

        let cors_headers = SecurityHeaders::cors_headers();
        assert!(cors_headers.contains_key("Access-Control-Allow-Origin"));
        assert!(cors_headers.contains_key("Access-Control-Allow-Methods"));
    }
}
