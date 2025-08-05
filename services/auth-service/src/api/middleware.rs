//! Middleware for Authentication API
//!
//! This module provides middleware components for authentication, authorization,
//! rate limiting, and other cross-cutting concerns.

use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{header, request::Parts, HeaderMap, StatusCode},
    response::Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info, instrument, warn};
use uuid::Uuid;

use crate::api::{dto::*, error::ApiError, AppState};
use crate::services::ServiceFactory;

// ============================================================================
// AUTHENTICATION MIDDLEWARE
// ============================================================================

/// Authentication middleware that extracts and validates JWT tokens
pub struct RequireAuth(pub UserContext);

#[async_trait]
impl<S> FromRequestParts<S> for RequireAuth
where
    S: Send + Sync,
    AppState: FromRequestParts<S>,
{
    type Rejection = (StatusCode, Json<ApiErrorResponse>);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let State(app_state): State<AppState> = State::from_request_parts(parts, state)
            .await
            .map_err(|_| internal_error("Failed to extract app state"))?;

        let user_context = extract_and_validate_token(&parts.headers, &app_state.services).await?;

        Ok(RequireAuth(user_context))
    }
}

/// Extract and validate JWT token from Authorization header
async fn extract_and_validate_token(
    headers: &HeaderMap,
    services: &Arc<ServiceFactory>,
) -> Result<UserContext, (StatusCode, Json<ApiErrorResponse>)> {
    // Extract token from Authorization header
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| unauthorized_error("Missing or invalid authorization header"))?;

    // Validate token using JWT service
    // TODO: Integrate with actual JWT service from services module
    match validate_jwt_token(token).await {
        Ok(claims) => Ok(UserContext {
            user_id: claims.user_id,
            tenant_id: claims.tenant_id,
            session_id: claims.session_id,
            expires_at: Some(claims.expires_at),
            roles: claims.roles,
            permissions: claims.permissions,
        }),
        Err(e) => {
            warn!(error = %e, "Token validation failed");
            Err(unauthorized_error("Invalid or expired token"))
        }
    }
}

/// Validate JWT token and extract claims
async fn validate_jwt_token(token: &str) -> Result<TokenClaims, TokenValidationError> {
    // TODO: Replace with actual JWT validation using the JWT service
    // This is a placeholder implementation

    // For now, create mock claims for development
    Ok(TokenClaims {
        user_id: Uuid::new_v4(),
        tenant_id: Uuid::new_v4(),
        session_id: Some(Uuid::new_v4()),
        expires_at: Utc::now() + chrono::Duration::hours(1),
        roles: vec!["user".to_string()],
        permissions: vec!["read".to_string()],
        issued_at: Utc::now(),
    })
}

// ============================================================================
// ROLE-BASED ACCESS CONTROL MIDDLEWARE
// ============================================================================

/// Middleware that requires specific roles
pub struct RequireRole {
    pub required_roles: Vec<String>,
}

impl RequireRole {
    pub fn new(roles: Vec<String>) -> Self {
        Self {
            required_roles: roles,
        }
    }

    pub fn admin() -> Self {
        Self::new(vec!["admin".to_string()])
    }

    pub fn moderator() -> Self {
        Self::new(vec!["admin".to_string(), "moderator".to_string()])
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for RequireRole
where
    S: Send + Sync,
    AppState: FromRequestParts<S>,
{
    type Rejection = (StatusCode, Json<ApiErrorResponse>);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // First, ensure user is authenticated
        let RequireAuth(user_context) = RequireAuth::from_request_parts(parts, state).await?;

        // Check if user has any of the required roles
        let has_required_role = self.required_roles.iter().any(|role| {
            user_context.roles.contains(role)
        });

        if !has_required_role {
            return Err(forbidden_error(&format!(
                "Requires one of the following roles: {}",
                self.required_roles.join(", ")
            )));
        }

        Ok(self)
    }
}

// ============================================================================
// PERMISSION-BASED ACCESS CONTROL MIDDLEWARE
// ============================================================================

/// Middleware that requires specific permissions
pub struct RequirePermission {
    pub required_permissions: Vec<String>,
}

impl RequirePermission {
    pub fn new(permissions: Vec<String>) -> Self {
        Self {
            required_permissions: permissions,
        }
    }

    pub fn read() -> Self {
        Self::new(vec!["read".to_string()])
    }

    pub fn write() -> Self {
        Self::new(vec!["write".to_string()])
    }

    pub fn admin() -> Self {
        Self::new(vec!["admin".to_string()])
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for RequirePermission
where
    S: Send + Sync,
    AppState: FromRequestParts<S>,
{
    type Rejection = (StatusCode, Json<ApiErrorResponse>);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // First, ensure user is authenticated
        let RequireAuth(user_context) = RequireAuth::from_request_parts(parts, state).await?;

        // Check if user has any of the required permissions
        let has_required_permission = self.required_permissions.iter().any(|permission| {
            user_context.permissions.contains(permission)
        });

        if !has_required_permission {
            return Err(forbidden_error(&format!(
                "Requires one of the following permissions: {}",
                self.required_permissions.join(", ")
            )));
        }

        Ok(self)
    }
}

// ============================================================================
// TENANT ISOLATION MIDDLEWARE
// ============================================================================

/// Middleware that ensures tenant isolation
pub struct RequireTenant(pub TenantContext);

#[async_trait]
impl<S> FromRequestParts<S> for RequireTenant
where
    S: Send + Sync,
    AppState: FromRequestParts<S>,
{
    type Rejection = (StatusCode, Json<ApiErrorResponse>);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // Extract tenant ID from header
        let tenant_id = parts
            .headers
            .get("x-tenant-id")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| Uuid::parse_str(s).ok())
            .ok_or_else(|| bad_request_error("Missing or invalid x-tenant-id header"))?;

        // If user is authenticated, verify they have access to this tenant
        if let Ok(RequireAuth(user_context)) = RequireAuth::from_request_parts(parts, state).await {
            if user_context.tenant_id != tenant_id {
                return Err(forbidden_error("Access denied to this tenant"));
            }
        }

        Ok(RequireTenant(TenantContext { tenant_id }))
    }
}

// ============================================================================
// RATE LIMITING MIDDLEWARE
// ============================================================================

/// Rate limiting configuration
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub requests_per_minute: u32,
    pub burst_size: u32,
    pub window_size_seconds: u64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            requests_per_minute: 60,
            burst_size: 10,
            window_size_seconds: 60,
        }
    }
}

/// Rate limiting middleware
pub struct RateLimit {
    pub config: RateLimitConfig,
}

impl RateLimit {
    pub fn new(config: RateLimitConfig) -> Self {
        Self { config }
    }

    pub fn default() -> Self {
        Self::new(RateLimitConfig::default())
    }

    pub fn strict() -> Self {
        Self::new(RateLimitConfig {
            requests_per_minute: 30,
            burst_size: 5,
            window_size_seconds: 60,
        })
    }

    pub fn lenient() -> Self {
        Self::new(RateLimitConfig {
            requests_per_minute: 120,
            burst_size: 20,
            window_size_seconds: 60,
        })
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for RateLimit
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, Json<ApiErrorResponse>);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract client identifier (IP address or user ID)
        let client_id = extract_client_identifier(&parts.headers);

        // Check rate limit
        if is_rate_limited(&client_id, &self.config).await {
            return Err(rate_limited_error(Some(self.config.window_size_seconds)));
        }

        Ok(self)
    }
}

/// Extract client identifier for rate limiting
fn extract_client_identifier(headers: &HeaderMap) -> String {
    // Try to get user ID from token first, fall back to IP address
    if let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        // TODO: Extract user ID from token
        return format!("user:{}", "placeholder_user_id");
    }

    // Fall back to IP address
    headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|h| h.to_str().ok())
        .map(|s| format!("ip:{}", s.split(',').next().unwrap_or(s).trim()))
        .unwrap_or_else(|| "unknown".to_string())
}

/// Check if client is rate limited
async fn is_rate_limited(client_id: &str, config: &RateLimitConfig) -> bool {
    // TODO: Implement actual rate limiting using Redis
    // This is a placeholder implementation
    false
}

// ============================================================================
// SECURITY HEADERS MIDDLEWARE
// ============================================================================

/// Security headers middleware
pub struct SecurityHeaders;

impl SecurityHeaders {
    pub fn apply_headers(headers: &mut HeaderMap) {
        headers.insert("X-Content-Type-Options", "nosniff".parse().unwrap());
        headers.insert("X-Frame-Options", "DENY".parse().unwrap());
        headers.insert("X-XSS-Protection", "1; mode=block".parse().unwrap());
        headers.insert(
            "Strict-Transport-Security",
            "max-age=31536000; includeSubDomains".parse().unwrap(),
        );
        headers.insert(
            "Content-Security-Policy",
            "default-src 'self'".parse().unwrap(),
        );
        headers.insert("Referrer-Policy", "strict-origin-when-cross-origin".parse().unwrap());
    }
}

// ============================================================================
// AUDIT LOGGING MIDDLEWARE
// ============================================================================

/// Audit logging middleware
pub struct AuditLogger;

impl AuditLogger {
    #[instrument(skip(headers))]
    pub async fn log_request(
        method: &str,
        path: &str,
        headers: &HeaderMap,
        user_context: Option<&UserContext>,
        tenant_context: Option<&TenantContext>,
    ) {
        let ip_address = extract_ip_address(headers);
        let user_agent = extract_user_agent(headers);

        info!(
            method = method,
            path = path,
            user_id = user_context.map(|u| u.user_id.to_string()).as_deref(),
            tenant_id = tenant_context.map(|t| t.tenant_id.to_string()).as_deref(),
            ip_address = ip_address.as_deref(),
            user_agent = user_agent.as_deref(),
            "API request"
        );

        // TODO: Send to audit service for compliance logging
    }
}

// ============================================================================
// HELPER TYPES AND FUNCTIONS
// ============================================================================

/// User context extracted from JWT token
#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub session_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

/// Tenant context from headers
#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: Uuid,
}

/// JWT token claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub session_id: Option<Uuid>,
    pub expires_at: DateTime<Utc>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub issued_at: DateTime<Utc>,
}

/// Token validation error
#[derive(Debug, thiserror::Error)]
pub enum TokenValidationError {
    #[error("Token expired")]
    Expired,
    #[error("Token invalid: {0}")]
    Invalid(String),
    #[error("Token malformed")]
    Malformed,
}

/// Extract IP address from headers
fn extract_ip_address(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|h| h.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string())
}

/// Extract user agent from headers
fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
}

// ============================================================================
// ERROR HELPERS
// ============================================================================

/// Create unauthorized error response
fn unauthorized_error(message: &str) -> (StatusCode, Json<ApiErrorResponse>) {
    let error = ApiError::Unauthorized {
        message: message.to_string(),
    };
    error_response(error)
}

/// Create forbidden error response
fn forbidden_error(message: &str) -> (StatusCode, Json<ApiErrorResponse>) {
    let error = ApiError::Forbidden {
        message: message.to_string(),
    };
    error_response(error)
}

/// Create bad request error response
fn bad_request_error(message: &str) -> (StatusCode, Json<ApiErrorResponse>) {
    let error = ApiError::BadRequest {
        message: message.to_string(),
    };
    error_response(error)
}

/// Create rate limited error response
fn rate_limited_error(retry_after: Option<u64>) -> (StatusCode, Json<ApiErrorResponse>) {
    let error = ApiError::RateLimited { retry_after };
    error_response(error)
}

/// Create internal error response
fn internal_error(message: &str) -> (StatusCode, Json<ApiErrorResponse>) {
    let error = ApiError::InternalError {
        message: message.to_string(),
    };
    error_response(error)
}

/// Create standardized error response
fn error_response(error: ApiError) -> (StatusCode, Json<ApiErrorResponse>) {
    let status = error.status_code();
    let response = ApiErrorResponse {
        success: false,
        error: error.clone(),
        metadata: ResponseMetadata {
            timestamp: Utc::now(),
            request_id: Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    };
    (status, Json(response))
}
