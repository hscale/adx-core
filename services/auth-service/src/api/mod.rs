//! API Layer for Authentication Service
//!
//! This module provides RESTful endpoints for all authentication operations,
//! including user authentication, MFA, session management, and administration.

use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::services::ServiceFactory;

// Re-export all API modules
pub use auth::*;
pub use dto::*;
pub use error::*;
pub use middleware::*;

mod auth;
mod dto;
mod error;
mod middleware;
mod mfa;
mod session;
mod user;
mod admin;
mod system;

// ============================================================================
// API DOCUMENTATION
// ============================================================================

#[derive(OpenApi)]
#[openapi(
    paths(
        auth::login,
        auth::register,
        auth::logout,
        auth::refresh_token,
        auth::forgot_password,
        auth::reset_password,
        mfa::setup_mfa,
        mfa::verify_mfa,
        mfa::disable_mfa,
        mfa::get_backup_codes,
        mfa::verify_backup_code,
        session::get_sessions,
        session::terminate_session,
        session::terminate_all_sessions,
        user::get_profile,
        user::update_profile,
        user::change_password,
        admin::list_users,
        admin::create_user,
        admin::update_user,
        admin::delete_user,
        admin::assign_role,
        admin::remove_role,
        system::health_check,
        system::metrics,
        system::version,
    ),
    components(
        schemas(
            // Authentication DTOs
            LoginRequest,
            LoginResponse,
            RegisterRequest,
            RegisterResponse,
            RefreshTokenRequest,
            RefreshTokenResponse,
            ForgotPasswordRequest,
            ForgotPasswordResponse,
            ResetPasswordRequest,
            ResetPasswordResponse,

            // MFA DTOs
            SetupMfaRequest,
            SetupMfaResponse,
            VerifyMfaRequest,
            VerifyMfaResponse,
            BackupCodesResponse,

            // Session DTOs
            SessionInfo,
            SessionsResponse,

            // User DTOs
            UserProfile,
            UpdateProfileRequest,
            ChangePasswordRequest,

            // Admin DTOs
            CreateUserRequest,
            UpdateUserRequest,
            UserListResponse,
            AssignRoleRequest,

            // System DTOs
            HealthResponse,
            MetricsResponse,
            VersionResponse,

            // Common DTOs
            ApiResponse,
            ApiError,
            ValidationError,
        )
    ),
    tags(
        (name = "authentication", description = "User authentication operations"),
        (name = "mfa", description = "Multi-factor authentication operations"),
        (name = "session", description = "Session management operations"),
        (name = "user", description = "User profile and account operations"),
        (name = "admin", description = "Administrative operations"),
        (name = "system", description = "System health and metrics"),
    ),
    info(
        title = "ADX Core Authentication API",
        version = "1.0.0",
        description = "Enterprise-grade authentication service API with MFA, session management, and comprehensive security features.",
        contact(
            name = "ADX Core Team",
            email = "api@adxcore.com"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    servers(
        (url = "/api/v1", description = "API v1")
    ),
    security(
        ("bearer_token" = [])
    )
)]
pub struct ApiDoc;

// ============================================================================
// APPLICATION STATE
// ============================================================================

/// Application state containing all service dependencies
#[derive(Clone)]
pub struct AppState {
    pub services: Arc<ServiceFactory>,
}

impl AppState {
    /// Create new application state
    pub fn new(services: Arc<ServiceFactory>) -> Self {
        Self { services }
    }
}

// ============================================================================
// ROUTER CONFIGURATION
// ============================================================================

/// Create the main API router with all routes and middleware
pub fn create_router(state: AppState) -> Router {
    let api_routes = Router::new()
        // Authentication routes
        .nest("/auth", auth::routes())
        // MFA routes
        .nest("/mfa", mfa::routes())
        // Session management routes
        .nest("/sessions", session::routes())
        // User management routes
        .nest("/user", user::routes())
        // Admin routes (requires admin role)
        .nest("/admin", admin::routes())
        // System routes
        .nest("/system", system::routes())
        .with_state(state.clone());

    // Create main router with middleware stack
    Router::new()
        .nest("/api/v1", api_routes)
        // Swagger UI for API documentation
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        // Health check endpoint (no auth required)
        .route("/health", get(system::health_check))
        .route("/metrics", get(system::metrics))
        .route("/version", get(system::version))
        .with_state(state)
        .layer(create_middleware_stack())
}

/// Create the middleware stack for all routes
fn create_middleware_stack() -> ServiceBuilder<tower::layer::util::Stack<
    tower::layer::util::Stack<
        tower::layer::util::Stack<
            tower::layer::util::Stack<
                SetRequestIdLayer<MakeRequestUuid>,
                PropagateRequestIdLayer,
            >,
            TraceLayer,
        >,
        CorsLayer,
    >,
    tower_governor::GovernorLayer,
>> {
    ServiceBuilder::new()
        // Request ID generation and propagation
        .layer(SetRequestIdLayer::new(
            tower_http::request_id::HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::new(
            tower_http::request_id::HeaderName::from_static("x-request-id"),
        ))
        // Distributed tracing
        .layer(TraceLayer::new_for_http())
        // CORS configuration
        .layer(
            CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods([
                    axum::http::Method::GET,
                    axum::http::Method::POST,
                    axum::http::Method::PUT,
                    axum::http::Method::DELETE,
                    axum::http::Method::PATCH,
                ])
                .allow_headers(tower_http::cors::Any),
        )
        // Rate limiting
        .layer(tower_governor::GovernorLayer::new(
            &tower_governor::governor::GovernorConfig::default(),
        ))
}

// ============================================================================
// COMMON API UTILITIES
// ============================================================================

/// Extract tenant ID from request headers
pub fn extract_tenant_id(headers: &axum::http::HeaderMap) -> Result<uuid::Uuid, ApiError> {
    headers
        .get("x-tenant-id")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| uuid::Uuid::parse_str(s).ok())
        .ok_or_else(|| ApiError::BadRequest {
            message: "Missing or invalid x-tenant-id header".to_string(),
        })
}

/// Extract user context from JWT token
pub async fn extract_user_context(
    headers: &axum::http::HeaderMap,
    services: &ServiceFactory,
) -> Result<(uuid::Uuid, uuid::Uuid), ApiError> {
    let token = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::Unauthorized {
            message: "Missing or invalid authorization header".to_string(),
        })?;

    // TODO: Validate token using token service and extract user_id and tenant_id
    // For now, return placeholder values
    Ok((uuid::Uuid::new_v4(), uuid::Uuid::new_v4()))
}

/// Create standardized API response
pub fn api_response<T: Serialize>(data: T) -> Json<ApiResponse<T>> {
    Json(ApiResponse {
        success: true,
        data,
        error: None,
        metadata: ResponseMetadata {
            timestamp: chrono::Utc::now(),
            request_id: uuid::Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    })
}

/// Create standardized error response
pub fn error_response(error: ApiError) -> (StatusCode, Json<ApiErrorResponse>) {
    let status = error.status_code();
    let response = ApiErrorResponse {
        success: false,
        error: error.clone(),
        metadata: ResponseMetadata {
            timestamp: chrono::Utc::now(),
            request_id: uuid::Uuid::new_v4(),
            version: "1.0.0".to_string(),
        },
    };
    (status, Json(response))
}

/// Validate request payload
pub fn validate_request<T>(request: &T) -> Result<(), ApiError>
where
    T: validator::Validate,
{
    request.validate().map_err(|errors| ApiError::ValidationFailed {
        errors: errors
            .field_errors()
            .iter()
            .map(|(field, errors)| ValidationError {
                field: field.to_string(),
                message: errors
                    .iter()
                    .map(|e| e.message.as_ref().unwrap_or(&std::borrow::Cow::Borrowed("Invalid value")).to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
            })
            .collect(),
    })
}

// ============================================================================
// RESPONSE METADATA
// ============================================================================

/// Response metadata for all API responses
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ResponseMetadata {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub request_id: uuid::Uuid,
    pub version: String,
}
