//! Authentication Service Implementation
//!
//! Provides comprehensive authentication capabilities including password authentication,
//! SSO integration, MFA support, and enterprise security features.

use std::sync::Arc;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use tracing::{error, info, instrument, warn};
use uuid::Uuid;

use adx_shared::types::{TenantId, UserId};
use crate::jwt::JwtService;
use crate::repositories::{
    RepositoryFactory, User, UserRepository, AuditRepository, SessionRepository,
    CreateUserRequest, CreateAuditEventRequest, CreateSessionRequest,
    UserStatus, AuditOutcome
};
use super::{ServiceConfig, ServiceContext, ServiceResult, ServiceError};

/// Authentication service providing secure user authentication
#[derive(Clone)]
pub struct AuthenticationService {
    repositories: Arc<RepositoryFactory>,
    config: Arc<ServiceConfig>,
    jwt_service: Arc<JwtService>,
    password_hasher: Arc<argon2::Argon2<'static>>,
}

impl AuthenticationService {
    /// Create new authentication service
    pub fn new(repositories: Arc<RepositoryFactory>, config: Arc<ServiceConfig>) -> Self {
        let jwt_service = Arc::new(JwtService::new(&config.jwt.secret));
        let password_hasher = Arc::new(argon2::Argon2::default());

        Self {
            repositories,
            config,
            jwt_service,
            password_hasher,
        }
    }

    /// Authenticate user with email and password
    #[instrument(skip(self, password), fields(email = %request.email, tenant_id = %request.tenant_id))]
    pub async fn authenticate(
        &self,
        request: AuthenticationRequest,
        context: ServiceContext,
    ) -> ServiceResult<AuthenticationResult> {
        info!("Starting authentication process");

        // Rate limiting check
        self.check_rate_limits(&request, &context).await?;

        // Get user repository
        let user_repo = self.get_user_repository().await?;
        let audit_repo = self.get_audit_repository().await?;

        // Find user by email within tenant
        let user = match user_repo
            .get_by_email(&request.email, request.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?
        {
            Some(user) => user,
            None => {
                self.log_failed_authentication(&request, &context, "User not found").await;
                return Err(ServiceError::AuthenticationFailed {
                    message: "Invalid credentials".to_string(),
                });
            }
        };

        // Check account status
        self.check_account_status(&user).await?;

        // Verify password
        match &user.password_hash {
            Some(hash) => {
                if !self.verify_password(&request.password, hash).await? {
                    self.handle_failed_authentication(&user, &request, &context).await?;
                    return Err(ServiceError::AuthenticationFailed {
                        message: "Invalid credentials".to_string(),
                    });
                }
            }
            None => {
                // SSO-only user trying password authentication
                self.log_failed_authentication(&request, &context, "SSO-only user").await;
                return Err(ServiceError::AuthenticationFailed {
                    message: "Please use SSO to authenticate".to_string(),
                });
            }
        }

        // Check if MFA is required
        let mfa_required = self.is_mfa_required(&user).await?;
        if mfa_required && request.mfa_code.is_none() {
            return Ok(AuthenticationResult {
                success: false,
                user_id: user.id,
                access_token: None,
                refresh_token: None,
                expires_in: None,
                mfa_required: true,
                mfa_token: Some(self.generate_mfa_token(&user).await?),
                session_id: None,
            });
        }

        // Verify MFA if provided
        if let Some(mfa_code) = request.mfa_code {
            self.verify_mfa(&user, &mfa_code).await?;
        }

        // Create session and tokens
        let session_result = self.create_user_session(&user, &request, &context).await?;

        // Update user last login
        user_repo
            .update_last_login(user.id, context.ip_address.clone())
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Reset failed login attempts
        user_repo
            .reset_failed_attempts(user.id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Log successful authentication
        self.log_successful_authentication(&user, &context).await?;

        info!(user_id = %user.id, "Authentication successful");

        Ok(AuthenticationResult {
            success: true,
            user_id: user.id,
            access_token: Some(session_result.access_token),
            refresh_token: Some(session_result.refresh_token),
            expires_in: Some(self.config.jwt.access_token_expiry_minutes * 60),
            mfa_required: false,
            mfa_token: None,
            session_id: Some(session_result.session_id),
        })
    }

    /// Register a new user
    #[instrument(skip(self, request), fields(email = %request.email, tenant_id = %request.tenant_id))]
    pub async fn register(
        &self,
        request: RegistrationRequest,
        context: ServiceContext,
    ) -> ServiceResult<RegistrationResult> {
        info!("Starting user registration");

        // Validate registration request
        self.validate_registration_request(&request).await?;

        let user_repo = self.get_user_repository().await?;
        let audit_repo = self.get_audit_repository().await?;

        // Check if email already exists
        if user_repo
            .exists_by_email(&request.email, request.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?
        {
            return Err(ServiceError::EmailAlreadyExists);
        }

        // Hash password
        let password_hash = self.hash_password(&request.password).await?;

        // Create user
        let create_request = CreateUserRequest {
            email: request.email.clone(),
            password_hash: Some(password_hash),
            name: request.name.clone(),
            tenant_id: request.tenant_id,
            sso_provider: None,
            sso_external_id: None,
            status: UserStatus::PendingVerification,
            email_verified: false,
        };

        let user = user_repo
            .create(create_request)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Generate email verification token
        let verification_token = self.generate_verification_token(&user).await?;

        // Log registration event
        audit_repo
            .log_event(CreateAuditEventRequest {
                tenant_id: request.tenant_id,
                user_id: Some(user.id),
                event_type: "user_registration".to_string(),
                resource: "user".to_string(),
                action: "create".to_string(),
                outcome: AuditOutcome::Success,
                ip_address: context.ip_address.clone(),
                user_agent: context.user_agent.clone(),
                session_id: None,
                metadata: Some(serde_json::json!({
                    "email": request.email,
                    "registration_method": "password"
                })),
                severity: None,
                correlation_id: Some(context.correlation_id),
            })
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        info!(user_id = %user.id, "User registration successful");

        Ok(RegistrationResult {
            user_id: user.id,
            email_verification_required: true,
            verification_token: Some(verification_token),
        })
    }

    /// Refresh authentication tokens
    #[instrument(skip(self, refresh_token))]
    pub async fn refresh_token(
        &self,
        refresh_token: String,
        context: ServiceContext,
    ) -> ServiceResult<RefreshTokenResult> {
        info!("Processing token refresh");

        // Validate refresh token
        let claims = self
            .jwt_service
            .validate_token(&refresh_token)
            .map_err(|_| ServiceError::TokenInvalid)?;

        // Verify tenant access
        if claims.tenant_id != context.tenant_id {
            return Err(ServiceError::TenantAccessDenied);
        }

        let user_repo = self.get_user_repository().await?;
        let session_repo = self.get_session_repository().await?;

        // Get user and verify active
        let user = user_repo
            .get_by_id(claims.sub, claims.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?
            .ok_or(ServiceError::UserNotFound)?;

        self.check_account_status(&user).await?;

        // Get user roles for new token
        let roles = user_repo
            .get_user_roles(user.id, user.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Generate new access token
        let access_token = self
            .jwt_service
            .generate_access_token(user.id, user.tenant_id, roles)
            .map_err(|e| ServiceError::InternalError { message: e.to_string() })?;

        info!(user_id = %user.id, "Token refresh successful");

        Ok(RefreshTokenResult {
            access_token,
            expires_in: self.config.jwt.access_token_expiry_minutes * 60,
        })
    }

    /// Logout user and invalidate session
    #[instrument(skip(self))]
    pub async fn logout(
        &self,
        session_id: Uuid,
        context: ServiceContext,
    ) -> ServiceResult<()> {
        info!("Processing user logout");

        let session_repo = self.get_session_repository().await?;
        let audit_repo = self.get_audit_repository().await?;

        // Delete session
        session_repo
            .delete(session_id, context.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Log logout event
        if let Some(user_id) = context.user_id {
            audit_repo
                .log_event(CreateAuditEventRequest {
                    tenant_id: context.tenant_id,
                    user_id: Some(user_id),
                    event_type: "user_logout".to_string(),
                    resource: "session".to_string(),
                    action: "delete".to_string(),
                    outcome: AuditOutcome::Success,
                    ip_address: context.ip_address,
                    user_agent: context.user_agent,
                    session_id: Some(session_id),
                    metadata: None,
                    severity: None,
                    correlation_id: Some(context.correlation_id),
                })
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;
        }

        info!("User logout successful");
        Ok(())
    }

    /// Initiate password reset
    #[instrument(skip(self))]
    pub async fn initiate_password_reset(
        &self,
        request: PasswordResetInitiateRequest,
        context: ServiceContext,
    ) -> ServiceResult<PasswordResetResult> {
        info!("Initiating password reset");

        let user_repo = self.get_user_repository().await?;
        let audit_repo = self.get_audit_repository().await?;

        // Find user (don't reveal if user exists)
        let user_exists = user_repo
            .exists_by_email(&request.email, request.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        if user_exists {
            let user = user_repo
                .get_by_email(&request.email, request.tenant_id)
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?
                .ok_or(ServiceError::UserNotFound)?;

            // Generate reset token
            let reset_token = self.generate_password_reset_token(&user).await?;

            // Log password reset request
            audit_repo
                .log_event(CreateAuditEventRequest {
                    tenant_id: request.tenant_id,
                    user_id: Some(user.id),
                    event_type: "password_reset_requested".to_string(),
                    resource: "user".to_string(),
                    action: "password_reset".to_string(),
                    outcome: AuditOutcome::Success,
                    ip_address: context.ip_address,
                    user_agent: context.user_agent,
                    session_id: None,
                    metadata: Some(serde_json::json!({
                        "email": request.email
                    })),
                    severity: None,
                    correlation_id: Some(context.correlation_id),
                })
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

            // TODO: Send email with reset token
        }

        // Always return success to prevent email enumeration
        Ok(PasswordResetResult {
            message: "If an account with that email exists, you will receive password reset instructions.".to_string(),
        })
    }

    /// Complete password reset
    #[instrument(skip(self, request))]
    pub async fn complete_password_reset(
        &self,
        request: PasswordResetCompleteRequest,
        context: ServiceContext,
    ) -> ServiceResult<PasswordResetCompleteResult> {
        info!("Completing password reset");

        // Validate reset token
        let user_id = self.validate_password_reset_token(&request.token).await?;

        let user_repo = self.get_user_repository().await?;
        let audit_repo = self.get_audit_repository().await?;

        // Validate new password
        self.validate_password(&request.new_password, None).await?;

        // Hash new password
        let password_hash = self.hash_password(&request.new_password).await?;

        // Update password
        user_repo
            .update_password(user_id, &password_hash)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Add to password history
        user_repo
            .add_password_history(user_id, &password_hash)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Invalidate all user sessions if configured
        if self.config.session.force_logout_on_password_change {
            let session_repo = self.get_session_repository().await?;
            session_repo
                .delete_user_sessions(user_id, context.tenant_id)
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;
        }

        // Mark reset token as used
        self.mark_password_reset_token_used(&request.token).await?;

        // Log password reset completion
        audit_repo
            .log_event(CreateAuditEventRequest {
                tenant_id: context.tenant_id,
                user_id: Some(user_id),
                event_type: "password_reset_completed".to_string(),
                resource: "user".to_string(),
                action: "password_change".to_string(),
                outcome: AuditOutcome::Success,
                ip_address: context.ip_address,
                user_agent: context.user_agent,
                session_id: None,
                metadata: None,
                severity: None,
                correlation_id: Some(context.correlation_id),
            })
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        info!(user_id = %user_id, "Password reset completed successfully");

        Ok(PasswordResetCompleteResult {
            success: true,
        })
    }

    // ========================================================================
    // PRIVATE HELPER METHODS
    // ========================================================================

    async fn check_rate_limits(
        &self,
        request: &AuthenticationRequest,
        context: &ServiceContext,
    ) -> ServiceResult<()> {
        // TODO: Implement rate limiting using Redis
        // Check login attempts per IP, per user, etc.
        Ok(())
    }

    async fn check_account_status(&self, user: &User) -> ServiceResult<()> {
        match user.status {
            UserStatus::Active => Ok(()),
            UserStatus::PendingVerification => Err(ServiceError::AuthenticationFailed {
                message: "Please verify your email address".to_string(),
            }),
            UserStatus::Suspended => Err(ServiceError::AccountSuspended {
                reason: "Account suspended".to_string(),
            }),
            UserStatus::Locked => {
                if let Some(locked_until) = user.locked_until {
                    if locked_until > Utc::now() {
                        return Err(ServiceError::AccountLocked {
                            reason: format!("Account locked until {}", locked_until),
                        });
                    }
                }
                Err(ServiceError::AccountLocked {
                    reason: "Account locked".to_string(),
                })
            }
            UserStatus::Deactivated => Err(ServiceError::AuthenticationFailed {
                message: "Account deactivated".to_string(),
            }),
        }
    }

    async fn verify_password(&self, password: &str, hash: &str) -> ServiceResult<bool> {
        use argon2::{PasswordHash, PasswordVerifier};

        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| ServiceError::InternalError { message: e.to_string() })?;

        Ok(self
            .password_hasher
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    async fn hash_password(&self, password: &str) -> ServiceResult<String> {
        use argon2::{password_hash::{rand_core::OsRng, SaltString}, PasswordHasher};

        let salt = SaltString::generate(&mut OsRng);
        self.password_hasher
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| ServiceError::InternalError { message: e.to_string() })
    }

    async fn is_mfa_required(&self, user: &User) -> ServiceResult<bool> {
        // Check if MFA is enabled for user
        if user.mfa_enabled {
            return Ok(true);
        }

        // Check if MFA is enforced for all users or admins
        if self.config.mfa.enforce_for_all_users {
            return Ok(true);
        }

        if self.config.mfa.enforce_for_admins {
            // Check if user has admin role
            let user_repo = self.get_user_repository().await?;
            let roles = user_repo
                .get_user_roles(user.id, user.tenant_id)
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

            return Ok(roles.iter().any(|role| role.contains("admin")));
        }

        Ok(false)
    }

    async fn verify_mfa(&self, user: &User, mfa_code: &str) -> ServiceResult<()> {
        // TODO: Implement TOTP verification
        // This would use the user's MFA secret to verify the code
        if user.mfa_secret.is_some() {
            // Verify TOTP code
            // let is_valid = totp::verify_totp_code(&user.mfa_secret.unwrap(), mfa_code);
            // if !is_valid {
            //     return Err(ServiceError::MfaVerificationFailed);
            // }
        }
        Ok(())
    }

    async fn generate_mfa_token(&self, user: &User) -> ServiceResult<String> {
        // Generate a temporary token for MFA step
        let mfa_claims = serde_json::json!({
            "user_id": user.id,
            "tenant_id": user.tenant_id,
            "step": "mfa_required",
            "exp": (Utc::now() + Duration::minutes(5)).timestamp()
        });

        // TODO: Use proper JWT signing for MFA tokens
        Ok(base64::encode(mfa_claims.to_string()))
    }

    async fn create_user_session(
        &self,
        user: &User,
        request: &AuthenticationRequest,
        context: &ServiceContext,
    ) -> ServiceResult<SessionCreationResult> {
        let session_repo = self.get_session_repository().await?;
        let user_repo = self.get_user_repository().await?;

        // Get user roles for token
        let roles = user_repo
            .get_user_roles(user.id, user.tenant_id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Generate tokens
        let access_token = self
            .jwt_service
            .generate_access_token(user.id, user.tenant_id, roles.clone())
            .map_err(|e| ServiceError::InternalError { message: e.to_string() })?;

        let refresh_token = self
            .jwt_service
            .generate_refresh_token(user.id, user.tenant_id)
            .map_err(|e| ServiceError::InternalError { message: e.to_string() })?;

        // Create session
        let session_id = Uuid::new_v4();
        let token_hash = format!("{:x}", md5::compute(&access_token));

        let session_request = CreateSessionRequest {
            user_id: user.id,
            tenant_id: user.tenant_id,
            token_hash,
            ip_address: context.ip_address.clone(),
            user_agent: context.user_agent.clone(),
            expires_at: Utc::now() + Duration::minutes(self.config.session.session_timeout_minutes as i64),
            device_fingerprint: request.device_fingerprint.clone(),
            location: None, // TODO: Add geolocation
        };

        session_repo
            .create(session_request)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        Ok(SessionCreationResult {
            session_id,
            access_token,
            refresh_token,
        })
    }

    async fn handle_failed_authentication(
        &self,
        user: &User,
        request: &AuthenticationRequest,
        context: &ServiceContext,
    ) -> ServiceResult<()> {
        let user_repo = self.get_user_repository().await?;

        // Increment failed attempts
        let failed_attempts = user_repo
            .increment_failed_attempts(user.id)
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        // Lock account if too many failed attempts
        if failed_attempts >= self.config.password.lockout_attempts as i32 {
            let locked_until = Utc::now() + Duration::minutes(self.config.password.lockout_duration_minutes as i64);
            user_repo
                .lock_account(user.id, Some(locked_until), Some("Too many failed login attempts".to_string()))
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;
        }

        self.log_failed_authentication(request, context, "Invalid password").await;
        Ok(())
    }

    async fn log_failed_authentication(
        &self,
        request: &AuthenticationRequest,
        context: &ServiceContext,
        reason: &str,
    ) {
        if let Ok(audit_repo) = self.get_audit_repository().await {
            let _ = audit_repo
                .log_event(CreateAuditEventRequest {
                    tenant_id: request.tenant_id,
                    user_id: None,
                    event_type: "authentication_failed".to_string(),
                    resource: "authentication".to_string(),
                    action: "login".to_string(),
                    outcome: AuditOutcome::Failure,
                    ip_address: context.ip_address.clone(),
                    user_agent: context.user_agent.clone(),
                    session_id: None,
                    metadata: Some(serde_json::json!({
                        "email": request.email,
                        "reason": reason
                    })),
                    severity: None,
                    correlation_id: Some(context.correlation_id),
                })
                .await;
        }
    }

    async fn log_successful_authentication(
        &self,
        user: &User,
        context: &ServiceContext,
    ) -> ServiceResult<()> {
        let audit_repo = self.get_audit_repository().await?;

        audit_repo
            .log_event(CreateAuditEventRequest {
                tenant_id: user.tenant_id,
                user_id: Some(user.id),
                event_type: "authentication_success".to_string(),
                resource: "authentication".to_string(),
                action: "login".to_string(),
                outcome: AuditOutcome::Success,
                ip_address: context.ip_address.clone(),
                user_agent: context.user_agent.clone(),
                session_id: None,
                metadata: Some(serde_json::json!({
                    "email": user.email,
                    "authentication_method": "password"
                })),
                severity: None,
                correlation_id: Some(context.correlation_id),
            })
            .await
            .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

        Ok(())
    }

    async fn validate_registration_request(&self, request: &RegistrationRequest) -> ServiceResult<()> {
        // Validate email format
        if !request.email.contains('@') {
            return Err(ServiceError::ValidationError {
                message: "Invalid email format".to_string(),
            });
        }

        // Validate password
        self.validate_password(&request.password, None).await?;

        // Validate name
        if request.name.trim().is_empty() {
            return Err(ServiceError::ValidationError {
                message: "Name is required".to_string(),
            });
        }

        Ok(())
    }

    async fn validate_password(&self, password: &str, user_id: Option<UserId>) -> ServiceResult<()> {
        let config = &self.config.password;

        // Check minimum length
        if password.len() < config.min_length as usize {
            return Err(ServiceError::PasswordPolicyViolation);
        }

        // Check character requirements
        if config.require_uppercase && !password.chars().any(|c| c.is_uppercase()) {
            return Err(ServiceError::PasswordPolicyViolation);
        }

        if config.require_lowercase && !password.chars().any(|c| c.is_lowercase()) {
            return Err(ServiceError::PasswordPolicyViolation);
        }

        if config.require_numbers && !password.chars().any(|c| c.is_numeric()) {
            return Err(ServiceError::PasswordPolicyViolation);
        }

        if config.require_special_chars && !password.chars().any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c)) {
            return Err(ServiceError::PasswordPolicyViolation);
        }

        // Check password history if user exists
        if let Some(user_id) = user_id {
            let user_repo = self.get_user_repository().await?;
            let history = user_repo
                .get_password_history(user_id, config.password_history_count as i32)
                .await
                .map_err(|e| ServiceError::DatabaseError { message: e.to_string() })?;

            let password_hash = self.hash_password(password).await?;
            for entry in history {
                if self.verify_password(password, &entry.password_hash).await? {
                    return Err(ServiceError::PasswordPolicyViolation);
                }
            }
        }

        Ok(())
    }

    async fn generate_verification_token(&self, user: &User) -> ServiceResult<String> {
        // TODO: Generate and store email verification token
        Ok(format!("verify_{}", Uuid::new_v4()))
    }

    async fn generate_password_reset_token(&self, user: &User) -> ServiceResult<String> {
        // TODO: Generate and store password reset token
        Ok(format!("reset_{}", Uuid::new_v4()))
    }

    async fn validate_password_reset_token(&self, token: &str) -> ServiceResult<UserId> {
        // TODO: Validate password reset token and return user ID
        Ok(Uuid::new_v4()) // Placeholder
    }

    async fn mark_password_reset_token_used(&self, token: &str) -> ServiceResult<()> {
        // TODO: Mark password reset token as used
        Ok(())
    }

    // Repository getters
    async fn get_user_repository(&self) -> ServiceResult<Box<dyn UserRepository>> {
        // TODO: Return actual repository implementation
        Err(ServiceError::InternalError {
            message: "Repository not implemented".to_string(),
        })
    }

    async fn get_audit_repository(&self) -> ServiceResult<Box<dyn AuditRepository>> {
        // TODO: Return actual repository implementation
        Err(ServiceError::InternalError {
            message: "Repository not implemented".to_string(),
        })
    }

    async fn get_session_repository(&self) -> ServiceResult<Box<dyn SessionRepository>> {
        // TODO: Return actual repository implementation
        Err(ServiceError::InternalError {
            message: "Repository not implemented".to_string(),
        })
    }
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Authentication request
#[derive(Debug, Clone)]
pub struct AuthenticationRequest {
    pub email: String,
    pub password: String,
    pub tenant_id: TenantId,
    pub mfa_code: Option<String>,
    pub remember_me: bool,
    pub device_fingerprint: Option<String>,
}

/// Authentication result
#[derive(Debug, Clone)]
pub struct AuthenticationResult {
    pub success: bool,
    pub user_id: UserId,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u32>,
    pub mfa_required: bool,
    pub mfa_token: Option<String>,
    pub session_id: Option<Uuid>,
}

/// User registration request
#[derive(Debug, Clone)]
pub struct RegistrationRequest {
    pub email: String,
    pub password: String,
    pub name: String,
    pub tenant_id: TenantId,
}

/// User registration result
#[derive(Debug, Clone)]
pub struct RegistrationResult {
    pub user_id: UserId,
    pub email_verification_required: bool,
    pub verification_token: Option<String>,
}

/// Token refresh result
#[derive(Debug, Clone)]
pub struct RefreshTokenResult {
    pub access_token: String,
    pub expires_in: u32,
}

/// Password reset initiate request
#[derive(Debug, Clone)]
pub struct PasswordResetInitiateRequest {
    pub email: String,
    pub tenant_id: TenantId,
}

/// Password reset initiate result
#[derive(Debug, Clone)]
pub struct PasswordResetResult {
    pub message: String,
}

/// Password reset complete request
#[derive(Debug, Clone)]
pub struct PasswordResetCompleteRequest {
    pub token: String,
    pub new_password: String,
}

/// Password reset complete result
#[derive(Debug, Clone)]
pub struct PasswordResetCompleteResult {
    pub success: bool,
}

/// Session creation result (internal)
#[derive(Debug, Clone)]
struct SessionCreationResult {
    pub session_id: Uuid,
    pub access_token: String,
    pub refresh_token: String,
}
