//! Authentication API endpoints
//!
//! This module provides RESTful endpoints for user authentication operations,
//! including login, registration, logout, password reset, and token management.

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info, instrument, warn};
use utoipa::OpenApi;
use uuid::Uuid;
use validator::Validate;

use crate::api::{
    dto::*,
    error::ApiError,
    middleware::RequireAuth,
    AppState,
};
use crate::services::{
    authentication_service::{
        AuthenticationRequest, AuthenticationService, PasswordResetCompleteRequest,
        PasswordResetInitiateRequest, RefreshTokenResult, RegistrationRequest,
    },
    ServiceContext, ServiceError,
};

/// Create authentication routes
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
        .route("/logout", post(logout))
        .route("/refresh", post(refresh_token))
        .route("/forgot-password", post(forgot_password))
        .route("/reset-password", post(reset_password))
        .route("/verify-email", post(verify_email))
        .route("/resend-verification", post(resend_verification))
        .route("/check-email", get(check_email_availability))
        .route("/validate-token", get(validate_token))
}

/// User login endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "authentication",
    summary = "Authenticate user",
    description = "Authenticate user with email and password, with optional MFA verification",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = ApiResponse<LoginResponse>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 401, description = "Authentication failed", body = ApiErrorResponse),
        (status =423, description = "Account locked", body = ApiErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state, request), fields(email = %request.email))]
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!("Processing login request");

    // Validate request
    if let Err(e) = request.validate() {
        return Err(map_validation_error(e));
    }

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // Create service context
    let context = ServiceContext::new(tenant_id)
        .with_request_info(
            extract_ip_address(&headers),
            extract_user_agent(&headers),
        );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Create authentication request
    let auth_request = AuthenticationRequest {
        email: request.email.clone(),
        password: request.password,
        tenant_id,
        mfa_code: request.mfa_code,
        remember_me: request.remember_me,
        device_fingerprint: request.device_fingerprint,
    };

    // Perform authentication
    match auth_service.authenticate(auth_request, context).await {
        Ok(result) => {
            info!(
                user_id = %result.user_id,
                success = result.success,
                mfa_required = result.mfa_required,
                "Authentication completed"
            );

            let response = LoginResponse {
                access_token: result.access_token,
                refresh_token: result.refresh_token,
                expires_in: result.expires_in.map(|e| e as u64),
                user_id: result.user_id,
                mfa_required: result.mfa_required,
                mfa_token: result.mfa_token,
                session_id: result.session_id,
                user_profile: None, // TODO: Fetch user profile
            };

            Ok(api_response(response))
        }
        Err(e) => {
            warn!(error = %e, email = %request.email, "Authentication failed");
            Err(map_service_error(e))
        }
    }
}

/// User registration endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "authentication",
    summary = "Register new user",
    description = "Register a new user account with email verification",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = ApiResponse<RegisterResponse>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 409, description = "Email already exists", body = ApiErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state, request), fields(email = %request.email))]
pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<RegisterResponse>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!("Processing registration request");

    // Validate request
    if let Err(e) = request.validate() {
        return Err(map_validation_error(e));
    }

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // Create service context
    let context = ServiceContext::new(tenant_id)
        .with_request_info(
            extract_ip_address(&headers),
            extract_user_agent(&headers),
        );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Create registration request
    let reg_request = RegistrationRequest {
        email: request.email.clone(),
        password: request.password,
        name: request.name,
        tenant_id,
    };

    // Perform registration
    match auth_service.register(reg_request, context).await {
        Ok(result) => {
            info!(user_id = %result.user_id, "User registration successful");

            let response = RegisterResponse {
                user_id: result.user_id,
                email_verification_required: result.email_verification_required,
                message: if result.email_verification_required {
                    "Account created successfully. Please check your email for verification instructions.".to_string()
                } else {
                    "Account created successfully. You can now sign in.".to_string()
                },
            };

            Ok(api_response(response))
        }
        Err(e) => {
            warn!(error = %e, email = %request.email, "Registration failed");
            Err(map_service_error(e))
        }
    }
}

/// User logout endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "authentication",
    summary = "Logout user",
    description = "Logout user and invalidate session",
    responses(
        (status = 200, description = "Logout successful", body = ApiResponse<serde_json::Value>),
        (status = 401, description = "Unauthorized", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security(("bearer_token" = []))
)]
#[instrument(skip(state))]
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    RequireAuth(user_context): RequireAuth,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!(user_id = %user_context.user_id, "Processing logout request");

    // Create service context
    let context = ServiceContext::with_user(
        user_context.tenant_id,
        user_context.user_id,
        user_context.session_id,
    ).with_request_info(
        extract_ip_address(&headers),
        extract_user_agent(&headers),
    );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Perform logout
    match auth_service.logout(user_context.session_id.unwrap_or_default(), context).await {
        Ok(_) => {
            info!(user_id = %user_context.user_id, "Logout successful");
            Ok(api_response(serde_json::json!({
                "message": "Logout successful"
            })))
        }
        Err(e) => {
            warn!(error = %e, user_id = %user_context.user_id, "Logout failed");
            Err(map_service_error(e))
        }
    }
}

/// Token refresh endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "authentication",
    summary = "Refresh access token",
    description = "Refresh access token using refresh token",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "Token refreshed successfully", body = ApiResponse<RefreshTokenResponse>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 401, description = "Invalid refresh token", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state, request))]
pub async fn refresh_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RefreshTokenRequest>,
) -> Result<Json<ApiResponse<RefreshTokenResponse>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!("Processing token refresh request");

    // Validate request
    if let Err(e) = request.validate() {
        return Err(map_validation_error(e));
    }

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // Create service context
    let context = ServiceContext::new(tenant_id)
        .with_request_info(
            extract_ip_address(&headers),
            extract_user_agent(&headers),
        );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Perform token refresh
    match auth_service.refresh_token(request.refresh_token, context).await {
        Ok(result) => {
            info!("Token refresh successful");

            let response = RefreshTokenResponse {
                access_token: result.access_token,
                expires_in: result.expires_in as u64,
                refresh_token: None, // TODO: Implement token rotation
            };

            Ok(api_response(response))
        }
        Err(e) => {
            warn!(error = %e, "Token refresh failed");
            Err(map_service_error(e))
        }
    }
}

/// Forgot password endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/forgot-password",
    tag = "authentication",
    summary = "Initiate password reset",
    description = "Send password reset email to user",
    request_body = ForgotPasswordRequest,
    responses(
        (status = 200, description = "Password reset email sent", body = ApiResponse<ForgotPasswordResponse>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state, request), fields(email = %request.email))]
pub async fn forgot_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ForgotPasswordRequest>,
) -> Result<Json<ApiResponse<ForgotPasswordResponse>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!("Processing forgot password request");

    // Validate request
    if let Err(e) = request.validate() {
        return Err(map_validation_error(e));
    }

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // Create service context
    let context = ServiceContext::new(tenant_id)
        .with_request_info(
            extract_ip_address(&headers),
            extract_user_agent(&headers),
        );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Create password reset request
    let reset_request = PasswordResetInitiateRequest {
        email: request.email.clone(),
        tenant_id,
    };

    // Initiate password reset
    match auth_service.initiate_password_reset(reset_request, context).await {
        Ok(result) => {
            info!(email = %request.email, "Password reset initiated");

            let response = ForgotPasswordResponse {
                message: result.message,
            };

            Ok(api_response(response))
        }
        Err(e) => {
            warn!(error = %e, email = %request.email, "Password reset initiation failed");
            Err(map_service_error(e))
        }
    }
}

/// Reset password endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/reset-password",
    tag = "authentication",
    summary = "Complete password reset",
    description = "Reset password using reset token",
    request_body = ResetPasswordRequest,
    responses(
        (status = 200, description = "Password reset successful", body = ApiResponse<ResetPasswordResponse>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 401, description = "Invalid reset token", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state, request))]
pub async fn reset_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ResetPasswordRequest>,
) -> Result<Json<ApiResponse<ResetPasswordResponse>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!("Processing password reset request");

    // Validate request
    if let Err(e) = request.validate() {
        return Err(map_validation_error(e));
    }

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // Create service context
    let context = ServiceContext::new(tenant_id)
        .with_request_info(
            extract_ip_address(&headers),
            extract_user_agent(&headers),
        );

    // Get authentication service
    let auth_service = state.services.authentication_service();

    // Create password reset complete request
    let reset_request = PasswordResetCompleteRequest {
        token: request.token,
        new_password: request.new_password,
    };

    // Complete password reset
    match auth_service.complete_password_reset(reset_request, context).await {
        Ok(result) => {
            info!("Password reset completed successfully");

            let response = ResetPasswordResponse {
                success: result.success,
                message: "Password reset successfully. You can now sign in with your new password.".to_string(),
            };

            Ok(api_response(response))
        }
        Err(e) => {
            warn!(error = %e, "Password reset completion failed");
            Err(map_service_error(e))
        }
    }
}

/// Email verification endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/verify-email",
    tag = "authentication",
    summary = "Verify email address",
    description = "Verify user email address using verification token",
    responses(
        (status = 200, description = "Email verified successfully", body = ApiResponse<serde_json::Value>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 401, description = "Invalid verification token", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state))]
pub async fn verify_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<VerifyEmailParams>,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!(token = %params.token, "Processing email verification request");

    // TODO: Implement email verification using token service
    Ok(api_response(serde_json::json!({
        "message": "Email verified successfully"
    })))
}

/// Resend verification email endpoint
#[utoipa::path(
    post,
    path = "/api/v1/auth/resend-verification",
    tag = "authentication",
    summary = "Resend verification email",
    description = "Resend email verification to user",
    responses(
        (status = 200, description = "Verification email sent", body = ApiResponse<serde_json::Value>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security(("bearer_token" = []))
)]
#[instrument(skip(state))]
pub async fn resend_verification(
    State(state): State<AppState>,
    headers: HeaderMap,
    RequireAuth(user_context): RequireAuth,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!(user_id = %user_context.user_id, "Processing resend verification request");

    // TODO: Implement resend verification using email service
    Ok(api_response(serde_json::json!({
        "message": "Verification email sent"
    })))
}

/// Check email availability endpoint
#[utoipa::path(
    get,
    path = "/api/v1/auth/check-email",
    tag = "authentication",
    summary = "Check email availability",
    description = "Check if email address is available for registration",
    params(
        ("email" = String, Query, description = "Email address to check")
    ),
    responses(
        (status = 200, description = "Email availability checked", body = ApiResponse<serde_json::Value>),
        (status = 400, description = "Invalid request", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security()
)]
#[instrument(skip(state))]
pub async fn check_email_availability(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<CheckEmailParams>,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!(email = %params.email, "Checking email availability");

    // Extract tenant ID from headers
    let tenant_id = extract_tenant_id(&headers)?;

    // TODO: Implement email availability check using user service
    Ok(api_response(serde_json::json!({
        "available": true,
        "email": params.email
    })))
}

/// Validate token endpoint
#[utoipa::path(
    get,
    path = "/api/v1/auth/validate-token",
    tag = "authentication",
    summary = "Validate access token",
    description = "Validate JWT access token and return user information",
    responses(
        (status = 200, description = "Token is valid", body = ApiResponse<serde_json::Value>),
        (status = 401, description = "Invalid token", body = ApiErrorResponse),
        (status = 500, description = "Internal server error", body = ApiErrorResponse)
    ),
    security(("bearer_token" = []))
)]
#[instrument(skip(state))]
pub async fn validate_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    RequireAuth(user_context): RequireAuth,
) -> Result<Json<ApiResponse<serde_json::Value>>, (StatusCode, Json<ApiErrorResponse>)> {
    info!(user_id = %user_context.user_id, "Validating token");

    Ok(api_response(serde_json::json!({
        "valid": true,
        "user_id": user_context.user_id,
        "tenant_id": user_context.tenant_id,
        "expires_at": user_context.expires_at
    })))
}

// ============================================================================
// HELPER TYPES AND FUNCTIONS
// ============================================================================

#[derive(Debug, Deserialize)]
struct VerifyEmailParams {
    token: String,
}

#[derive(Debug, Deserialize)]
struct CheckEmailParams {
    email: String,
}

/// User context extracted from JWT token
#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub session_id: Option<Uuid>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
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

/// Extract tenant ID from headers
fn extract_tenant_id(headers: &HeaderMap) -> Result<Uuid, (StatusCode, Json<ApiErrorResponse>)> {
    headers
        .get("x-tenant-id")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| {
            let error = ApiError::BadRequest {
                message: "Missing or invalid x-tenant-id header".to_string(),
            };
            error_response(error)
        })
}

/// Create standardized API response
fn api_response<T: Serialize>(data: T) -> Json<ApiResponse<T>> {
    Json(ApiResponse {
        success: true,
        data,
        error: None,
        metadata: ResponseMetadata {
            timestamp: chrono::Utc::now(),
            request_id: Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    })
}

/// Create standardized error response
fn error_response(error: ApiError) -> (StatusCode, Json<ApiErrorResponse>) {
    let status = error.status_code();
    let response = ApiErrorResponse {
        success: false,
        error: error.clone(),
        metadata: ResponseMetadata {
            timestamp: chrono::Utc::now(),
            request_id: Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    };
    (status, Json(response))
}

/// Map validation errors to API error response
fn map_validation_error(
    errors: validator::ValidationErrors,
) -> (StatusCode, Json<ApiErrorResponse>) {
    let validation_errors = errors
        .field_errors()
        .iter()
        .map(|(field, errors)| ValidationError {
            field: field.to_string(),
            message: errors
                .iter()
                .map(|e| {
                    e.message
                        .as_ref()
                        .unwrap_or(&std::borrow::Cow::Borrowed("Invalid value"))
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(", "),
        })
        .collect();

    let error = ApiError::ValidationFailed {
        errors: validation_errors,
    };
    error_response(error)
}

/// Map service errors to API error response
fn map_service_error(error: ServiceError) -> (StatusCode, Json<ApiErrorResponse>) {
    let api_error = match error {
        ServiceError::AuthenticationFailed { message } => ApiError::Unauthorized { message },
        ServiceError::AuthorizationDenied { message } => ApiError::Forbidden { message },
        ServiceError::ValidationError { message } => ApiError::BadRequest { message },
        ServiceError::RateLimitExceeded { message } => ApiError::RateLimited { retry_after: None },
        ServiceError::AccountLocked { reason } => ApiError::Forbidden { message: reason },
        ServiceError::AccountSuspended { reason } => ApiError::Forbidden { message: reason },
        ServiceError::TokenExpired => ApiError::Unauthorized {
            message: "Token expired".to_string(),
        },
        ServiceError::TokenInvalid => ApiError::Unauthorized {
            message: "Invalid token".to_string(),
        },
        ServiceError::UserNotFound => ApiError::NotFound {
            message: "User not found".to_string(),
        },
        ServiceError::EmailAlreadyExists => ApiError::Conflict {
            message: "Email already exists".to_string(),
        },
        ServiceError::UsernameAlreadyExists => ApiError::Conflict {
            message: "Username already exists".to_string(),
        },
        ServiceError::PasswordPolicyViolation => ApiError::BadRequest {
            message: "Password does not meet policy requirements".to_string(),
        },
        ServiceError::TenantAccessDenied => ApiError::Forbidden {
            message: "Tenant access denied".to_string(),
        },
        _ => ApiError::InternalError {
            message: "Internal server error".to_string(),
        },
    };

    error_response(api_error)
}
