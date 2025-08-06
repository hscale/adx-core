//! Authentication middleware for Axum web framework

use crate::{AuthError, AuthResult, JwtManager};
use adx_shared_types::auth::{AuthContext, TokenClaims, User, Session};
use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

/// Authentication middleware state
#[derive(Clone)]
pub struct AuthMiddlewareState {
    pub jwt_manager: Arc<JwtManager>,
}

impl AuthMiddlewareState {
    /// Create new auth middleware state
    pub fn new(jwt_manager: JwtManager) -> Self {
        Self {
            jwt_manager: Arc::new(jwt_manager),
        }
    }
}

/// Authentication middleware function
pub async fn auth_middleware(
    State(state): State<AuthMiddlewareState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let headers = request.headers();

    // Extract Authorization header
    let auth_header = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Extract and validate token
    let token = JwtManager::extract_token_from_header(auth_header)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let claims = state.jwt_manager
        .validate_token(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Check if token is expired
    if JwtManager::is_token_expired(&claims) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Create auth context and add to request extensions
    let auth_context = create_auth_context_from_claims(claims);
    request.extensions_mut().insert(auth_context);

    Ok(next.run(request).await)
}

/// Optional authentication middleware (doesn't fail if no token)
pub async fn optional_auth_middleware(
    State(state): State<AuthMiddlewareState>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(auth_header) = request.headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
    {
        if let Ok(token) = JwtManager::extract_token_from_header(auth_header) {
            if let Ok(claims) = state.jwt_manager.validate_token(token) {
                if !JwtManager::is_token_expired(&claims) {
                    let auth_context = create_auth_context_from_claims(claims);
                    request.extensions_mut().insert(auth_context);
                }
            }
        }
    }

    next.run(request).await
}

/// Permission-based authorization middleware
pub fn require_permission(permission: &'static str) -> impl Fn(Request, Next) -> Result<Response, StatusCode> + Clone {
    move |request: Request, next: Next| async move {
        let auth_context = request.extensions()
            .get::<AuthContext>()
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if !auth_context.has_permission(permission) {
            return Err(StatusCode::FORBIDDEN);
        }

        Ok(next.run(request).await)
    }
}

/// Role-based authorization middleware
pub fn require_role(role: &'static str) -> impl Fn(Request, Next) -> Result<Response, StatusCode> + Clone {
    move |request: Request, next: Next| async move {
        let auth_context = request.extensions()
            .get::<AuthContext>()
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if !auth_context.has_role(role) {
            return Err(StatusCode::FORBIDDEN);
        }

        Ok(next.run(request).await)
    }
}

/// Admin-only authorization middleware
pub async fn require_admin(request: Request, next: Next) -> Result<Response, StatusCode> {
    let auth_context = request.extensions()
        .get::<AuthContext>()
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !auth_context.is_admin() {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(next.run(request).await)
}

/// Tenant isolation middleware
pub async fn tenant_isolation_middleware(
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_context = request.extensions()
        .get::<AuthContext>()
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Add tenant ID to request headers for downstream services
    let tenant_id = auth_context.tenant_id().to_string();
    request.headers_mut().insert(
        "x-tenant-id",
        tenant_id.parse().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );

    Ok(next.run(request).await)
}

/// Create auth context from JWT claims
fn create_auth_context_from_claims(claims: TokenClaims) -> AuthContext {
    let user_id = Uuid::parse_str(&claims.sub).unwrap_or_default();
    let tenant_id = Uuid::parse_str(&claims.tenant_id).unwrap_or_default();

    // Create mock user and session (in real implementation, fetch from database)
    let user = User {
        id: user_id,
        tenant_id,
        email: "user@example.com".to_string(),
        display_name: "User".to_string(),
        first_name: None,
        last_name: None,
        avatar_url: None,
        email_verified: true,
        is_active: true,
        is_admin: claims.roles.contains(&"admin".to_string()),
        language: None,
        timezone: None,
        last_login_at: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        deleted_at: None,
    };

    let session = Session {
        id: Uuid::parse_str(&claims.jti).unwrap_or_default(),
        user_id,
        tenant_id,
        token_hash: "hash".to_string(),
        client_ip: None,
        user_agent: None,
        is_persistent: false,
        expires_at: chrono::DateTime::from_timestamp(claims.exp, 0).unwrap_or_default(),
        last_active_at: chrono::Utc::now(),
        created_at: chrono::DateTime::from_timestamp(claims.iat, 0).unwrap_or_default(),
        revoked_at: None,
    };

    AuthContext {
        user,
        session,
        permissions: claims.permissions,
        roles: claims.roles,
        token_claims: claims,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{JwtConfig, JwtManager};
    use axum::{body::Body, http::Request};

    fn create_test_jwt_manager() -> JwtManager {
        let config = JwtConfig {
            secret: "test-secret".to_string(),
            ..Default::default()
        };
        JwtManager::new(config)
    }

    #[test]
    fn test_auth_middleware_state_creation() {
        let jwt_manager = create_test_jwt_manager();
        let _state = AuthMiddlewareState::new(jwt_manager);
    }

    #[test]
    fn test_create_auth_context_from_claims() {
        let claims = TokenClaims {
            sub: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            iat: chrono::Utc::now().timestamp(),
            exp: chrono::Utc::now().timestamp() + 3600,
            iss: "test".to_string(),
            aud: "test".to_string(),
            jti: Uuid::new_v4().to_string(),
            token_type: adx_shared_types::auth::TokenType::Access,
            permissions: vec!["read".to_string()],
            roles: vec!["user".to_string()],
        };

        let context = create_auth_context_from_claims(claims.clone());

        assert_eq!(context.user.id.to_string(), claims.sub);
        assert_eq!(context.user.tenant_id.to_string(), claims.tenant_id);
        assert_eq!(context.permissions, claims.permissions);
        assert_eq!(context.roles, claims.roles);
    }

    #[tokio::test]
    async fn test_permission_middleware() {
        let mut request = Request::builder()
            .body(Body::empty())
            .unwrap();

        // Create auth context with permission
        let claims = TokenClaims {
            sub: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            iat: chrono::Utc::now().timestamp(),
            exp: chrono::Utc::now().timestamp() + 3600,
            iss: "test".to_string(),
            aud: "test".to_string(),
            jti: Uuid::new_v4().to_string(),
            token_type: adx_shared_types::auth::TokenType::Access,
            permissions: vec!["read".to_string()],
            roles: vec!["user".to_string()],
        };

        let auth_context = create_auth_context_from_claims(claims);
        request.extensions_mut().insert(auth_context);

        // Mock next function
        let next = Next::new(|_req: Request| async {
            Ok::<Response, StatusCode>(Response::new(Body::empty()))
        });

        let middleware = require_permission("read");
        let result = middleware(request, next).await;
        assert!(result.is_ok());
    }
}
