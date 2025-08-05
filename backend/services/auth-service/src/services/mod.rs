//! Services module for ADX CORE Authentication Service
//!
//! This module contains all business logic services that orchestrate
//! authentication, authorization, and user management operations.
//!
//! Services are organized by domain:
//! - AuthService: Core authentication orchestration
//! - UserService: User management and lifecycle
//! - SessionService: Session management and security
//! - JwtService: JWT token operations
//! - PasswordService: Password operations and policies
//! - MfaService: Multi-factor authentication
//! - EmailService: Email notifications and verification
//! - AuditService: Security audit logging
//! - SsoService: Single Sign-On integration

use std::sync::Arc;
use uuid::Uuid;

pub mod auth_service;
pub mod user_service;
pub mod session_service;
pub mod jwt_service;
pub mod password_service;
pub mod mfa_service;
pub mod email_service;
pub mod audit_service;
pub mod sso_service;

pub use auth_service::*;
pub use user_service::*;
pub use session_service::*;
pub use jwt_service::*;
pub use password_service::*;
pub use mfa_service::*;
pub use email_service::*;
pub use audit_service::*;
pub use sso_service::*;

/// Service factory for creating all services with proper dependency injection
pub struct ServiceFactory {
    pub auth_service: Arc<AuthService>,
    pub user_service: Arc<UserService>,
    pub session_service: Arc<SessionService>,
    pub jwt_service: Arc<JwtService>,
    pub password_service: Arc<PasswordService>,
    pub mfa_service: Arc<MfaService>,
    pub email_service: Arc<EmailService>,
    pub audit_service: Arc<AuditService>,
    pub sso_service: Arc<SsoService>,
}

impl ServiceFactory {
    /// Create all services with proper dependency injection
    pub async fn create(
        db: Arc<sqlx::PgPool>,
        redis: Arc<redis::Client>,
        temporal: Arc<temporal_sdk::Client>,
        config: Arc<crate::config::Config>,
    ) -> anyhow::Result<Self> {
        // Initialize repositories
        let user_repo = Arc::new(crate::repositories::UserRepository::new(db.clone()));
        let session_repo = Arc::new(crate::repositories::SessionRepository::new(db.clone(), redis.clone()));
        let audit_repo = Arc::new(crate::repositories::AuditRepository::new(db.clone()));
        let token_repo = Arc::new(crate::repositories::TokenRepository::new(redis.clone()));
        let role_repo = Arc::new(crate::repositories::RoleRepository::new(db.clone()));
        let permission_repo = Arc::new(crate::repositories::PermissionRepository::new(db.clone()));
        let mfa_repo = Arc::new(crate::repositories::MfaRepository::new(db.clone()));

        // Initialize base services
        let jwt_service = Arc::new(JwtService::new(config.jwt.clone()));
        let password_service = Arc::new(PasswordService::new(config.security.password_policy.clone()));
        let email_service = Arc::new(EmailService::new(config.email.clone()));
        let audit_service = Arc::new(AuditService::new(audit_repo.clone()));

        // Initialize dependent services
        let session_service = Arc::new(SessionService::new(
            session_repo.clone(),
            config.security.session_security.clone(),
        ));

        let mfa_service = Arc::new(MfaService::new(
            mfa_repo.clone(),
            config.security.two_factor_auth.clone(),
        ));

        let user_service = Arc::new(UserService::new(
            user_repo.clone(),
            role_repo.clone(),
            permission_repo.clone(),
            password_service.clone(),
            audit_service.clone(),
        ));

        let sso_service = Arc::new(SsoService::new(
            config.sso.clone(),
            user_service.clone(),
            audit_service.clone(),
        ));

        let auth_service = Arc::new(AuthService::new(
            user_service.clone(),
            session_service.clone(),
            jwt_service.clone(),
            mfa_service.clone(),
            temporal.clone(),
            audit_service.clone(),
        ));

        Ok(Self {
            auth_service,
            user_service,
            session_service,
            jwt_service,
            password_service,
            mfa_service,
            email_service,
            audit_service,
            sso_service,
        })
    }
}

/// Service context for dependency injection
#[derive(Clone)]
pub struct ServiceContext {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub request_id: String,
    pub client_ip: String,
    pub user_agent: Option<String>,
}

impl ServiceContext {
    /// Create a new service context
    pub fn new(
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        session_id: Option<String>,
        request_id: String,
        client_ip: String,
        user_agent: Option<String>,
    ) -> Self {
        Self {
            tenant_id,
            user_id,
            session_id,
            request_id,
            client_ip,
            user_agent,
        }
    }

    /// Create an anonymous context
    pub fn anonymous(tenant_id: Uuid, request_id: String, client_ip: String) -> Self {
        Self {
            tenant_id,
            user_id: None,
            session_id: None,
            request_id,
            client_ip,
            user_agent: None,
        }
    }

    /// Create an authenticated context
    pub fn authenticated(
        tenant_id: Uuid,
        user_id: Uuid,
        session_id: String,
        request_id: String,
        client_ip: String,
        user_agent: Option<String>,
    ) -> Self {
        Self {
            tenant_id,
            user_id: Some(user_id),
            session_id: Some(session_id),
            request_id,
            client_ip,
            user_agent,
        }
    }

    /// Check if context is authenticated
    pub fn is_authenticated(&self) -> bool {
        self.user_id.is_some() && self.session_id.is_some()
    }

    /// Get user ID or return an error
    pub fn require_user_id(&self) -> crate::models::AuthResult<Uuid> {
        self.user_id.ok_or(crate::models::AuthError::AuthenticationFailed)
    }

    /// Get session ID or return an error
    pub fn require_session_id(&self) -> crate::models::AuthResult<String> {
        self.session_id.clone().ok_or(crate::models::AuthError::SessionInvalid)
    }
}

/// Service result type for consistency
pub type ServiceResult<T> = crate::models::AuthResult<T>;

/// Service error type for consistency
pub type ServiceError = crate::models::AuthError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_context_creation() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let session_id = "session123".to_string();
        let request_id = "req123".to_string();
        let client_ip = "192.168.1.1".to_string();

        let context = ServiceContext::authenticated(
            tenant_id,
            user_id,
            session_id.clone(),
            request_id.clone(),
            client_ip.clone(),
            None,
        );

        assert!(context.is_authenticated());
        assert_eq!(context.require_user_id().unwrap(), user_id);
        assert_eq!(context.require_session_id().unwrap(), session_id);
    }

    #[test]
    fn test_anonymous_context() {
        let tenant_id = Uuid::new_v4();
        let request_id = "req123".to_string();
        let client_ip = "192.168.1.1".to_string();

        let context = ServiceContext::anonymous(tenant_id, request_id, client_ip);

        assert!(!context.is_authenticated());
        assert!(context.require_user_id().is_err());
        assert!(context.require_session_id().is_err());
    }
}
