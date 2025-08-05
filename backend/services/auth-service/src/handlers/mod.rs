// ADX CORE - Authentication Service Handlers
// HTTP request handlers for authentication and authorization endpoints
// Implements RESTful API with multi-tenant security and Temporal workflow integration

pub mod auth;
pub mod health;
pub mod sessions;
pub mod users;

use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::middleware::{auth_middleware, rate_limit_middleware, tenant_middleware};

// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub temporal_client: Arc<temporal_client::Client>,
    pub redis_client: redis::Client,
    pub config: crate::config::Config,
}

// Create all routes for the authentication service
pub fn create_routes(state: AppState) -> Router {
    Router::new()
        // Health check endpoint
        .route("/health", get(health::health_check))
        .route("/ready", get(health::readiness_check))
        // Authentication endpoints
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/refresh", post(auth::refresh_token))
        .route("/auth/register", post(auth::register))
        .route("/auth/verify", post(auth::verify_email))
        .route("/auth/reset-password", post(auth::reset_password))
        .route("/auth/change-password", post(auth::change_password))
        // User management endpoints
        .route("/users", get(users::list_users))
        .route("/users", post(users::create_user))
        .route("/users/:id", get(users::get_user))
        .route("/users/:id", put(users::update_user))
        .route("/users/:id", delete(users::delete_user))
        .route("/users/:id/permissions", get(users::get_user_permissions))
        .route(
            "/users/:id/permissions",
            put(users::update_user_permissions),
        )
        // Session management endpoints
        .route("/sessions", get(sessions::list_sessions))
        .route("/sessions/:id", delete(sessions::revoke_session))
        .route("/sessions/current", get(sessions::get_current_session))
        // Apply middleware layers
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    rate_limit_middleware,
                ))
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    tenant_middleware,
                ))
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
        )
        .with_state(state)
}

// Common response types
pub type ApiResult<T> = Result<Json<T>, ApiError>;
pub type ApiResponse = Result<Json<Value>, ApiError>;

// Common error type for API responses
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    InternalServerError(String),
    ValidationError(String),
    DatabaseError(sqlx::Error),
    TemporalError(String),
    RedisError(redis::RedisError),
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            ApiError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            ApiError::InternalServerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::DatabaseError(err) => {
                tracing::error!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Database error".to_string(),
                )
            }
            ApiError::TemporalError(msg) => {
                tracing::error!("Temporal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
            ApiError::RedisError(err) => {
                tracing::error!("Redis error: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Cache error".to_string())
            }
        };

        let body = Json(json!({
            "error": error_message,
            "status": status.as_u16()
        }));

        (status, body).into_response()
    }
}

// Helper function to create success responses
pub fn success_response<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({
        "success": true,
        "data": data
    }))
}

// Helper function to create paginated responses
pub fn paginated_response<T: serde::Serialize>(
    data: Vec<T>,
    page: u32,
    per_page: u32,
    total: u64,
) -> Json<Value> {
    Json(json!({
        "success": true,
        "data": data,
        "pagination": {
            "page": page,
            "per_page": per_page,
            "total": total,
            "total_pages": (total as f64 / per_page as f64).ceil() as u64
        }
    }))
}
