//! ADX CORE - Tenant Service Handlers
//!
//! HTTP request handlers for all tenant service API endpoints

pub mod billing;
pub mod invitations;
pub mod memberships;
pub mod tenants;

// Re-export all handler modules for easy access
pub use billing::*;
pub use invitations::*;
pub use memberships::*;
pub use tenants::*;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    models::{error_response, success_response, ApiResponse, PaginationParams},
    AppState,
};

/// Health check endpoint for tenant service
pub async fn health_check(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    // Test database connectivity
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => {},
        Err(_) => return Err(StatusCode::SERVICE_UNAVAILABLE),
    }

    // Test Redis connectivity
    match state.redis.get_connection_manager().await {
        Ok(mut conn) => {
            if redis::cmd("PING")
                .query_async::<_, String>(&mut conn)
                .await
                .is_err()
            {
                return Err(StatusCode::SERVICE_UNAVAILABLE);
            }
        }
        Err(_) => return Err(StatusCode::SERVICE_UNAVAILABLE),
    }

    Ok(Json(json!({
        "status": "healthy",
        "service": "tenant-service",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

/// Generic error handler
pub fn handle_error(error: anyhow::Error) -> (StatusCode, Json<ApiResponse<()>>) {
    tracing::error!("Handler error: {}", error);

    let status_code = if error.to_string().contains("not found") {
        StatusCode::NOT_FOUND
    } else if error.to_string().contains("unauthorized") {
        StatusCode::UNAUTHORIZED
    } else if error.to_string().contains("forbidden") {
        StatusCode::FORBIDDEN
    } else if error.to_string().contains("validation") {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };

    (
        status_code,
        Json(error_response("HANDLER_ERROR", &error.to_string())),
    )
}

/// Extract pagination parameters from query
pub fn extract_pagination(query: Query<PaginationParams>) -> PaginationParams {
    query.0
}

/// Extract tenant ID from path and validate access
pub async fn extract_and_validate_tenant_id(
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
) -> Result<Uuid, (StatusCode, Json<ApiResponse<()>>)> {
    // Validate that the user has access to this tenant
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(error_response(
                    "TENANT_ACCESS_DENIED",
                    "You don't have access to this tenant",
                )),
            ));
        }
    }

    Ok(tenant_id)
}

/// Common response wrapper for success cases
pub fn success_json<T>(data: T) -> Json<ApiResponse<T>> {
    Json(success_response(data))
}

/// Common response wrapper for error cases
pub fn error_json(code: &str, message: &str) -> Json<ApiResponse<()>> {
    Json(error_response(code, message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn test_handle_error_not_found() {
        let error = anyhow::anyhow!("Resource not found");
        let (status, _) = handle_error(error);
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_handle_error_unauthorized() {
        let error = anyhow::anyhow!("Access unauthorized");
        let (status, _) = handle_error(error);
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_handle_error_validation() {
        let error = anyhow::anyhow!("Validation failed");
        let (status, _) = handle_error(error);
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_handle_error_generic() {
        let error = anyhow::anyhow!("Something went wrong");
        let (status, _) = handle_error(error);
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }
}
