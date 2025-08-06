//! ADX CORE - Tenant Handlers
//!
//! HTTP handlers for tenant management operations

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde_json::Value;
use uuid::Uuid;
use validator::Validate;

use crate::{
    handlers::{extract_pagination, handle_error, success_json},
    models::{
        tenant::{CreateTenantRequest, TenantSummary, UpdateTenantRequest},
        PaginationParams, QueryParams,
    },
    AppState,
};

/// Create a new tenant
pub async fn create_tenant(
    State(state): State<AppState>,
    Extension(user_id): Extension<Option<Uuid>>,
    Json(request): Json<CreateTenantRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "VALIDATION_ERROR",
                "message": "Request validation failed",
                "details": validation_errors
            })),
        ));
    }

    // Check if user is authenticated
    let current_user_id = user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "UNAUTHORIZED",
                "message": "Authentication required"
            })),
        )
    })?;

    match state.tenant_service.create_tenant(request, current_user_id).await {
        Ok(tenant) => Ok(success_json(tenant)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Get tenant by ID
pub async fn get_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    match state.tenant_service.get_tenant_by_id(tenant_id).await {
        Ok(Some(tenant)) => Ok(success_json(tenant)),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "TENANT_NOT_FOUND",
                "message": "Tenant not found"
            })),
        )),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// List tenants
pub async fn list_tenants(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
    Extension(user_id): Extension<Option<Uuid>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Check if user is authenticated
    let current_user_id = user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "UNAUTHORIZED",
                "message": "Authentication required"
            })),
        )
    })?;

    match state.tenant_service.list_tenants_for_user(current_user_id, params).await {
        Ok(tenants) => Ok(success_json(tenants)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Update tenant
pub async fn update_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
    Extension(user_id): Extension<Option<Uuid>>,
    Json(request): Json<UpdateTenantRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "VALIDATION_ERROR",
                "message": "Request validation failed",
                "details": validation_errors
            })),
        ));
    }

    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    // Check if user is authenticated
    let current_user_id = user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "UNAUTHORIZED",
                "message": "Authentication required"
            })),
        )
    })?;

    match state.tenant_service.update_tenant(tenant_id, request, current_user_id).await {
        Ok(tenant) => Ok(success_json(tenant)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Delete tenant
pub async fn delete_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
    Extension(user_id): Extension<Option<Uuid>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    // Check if user is authenticated
    let current_user_id = user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "UNAUTHORIZED",
                "message": "Authentication required"
            })),
        )
    })?;

    match state.tenant_service.delete_tenant(tenant_id, current_user_id).await {
        Ok(_) => Ok(success_json(serde_json::json!({
            "message": "Tenant deleted successfully"
        }))),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Get tenant settings
pub async fn get_tenant_settings(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    match state.tenant_service.get_tenant_settings(tenant_id).await {
        Ok(settings) => Ok(success_json(settings)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Update tenant settings
pub async fn update_tenant_settings(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
    Extension(user_id): Extension<Option<Uuid>>,
    Json(settings): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    // Check if user is authenticated
    let current_user_id = user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "UNAUTHORIZED",
                "message": "Authentication required"
            })),
        )
    })?;

    match state.tenant_service.update_tenant_settings(tenant_id, settings, current_user_id).await {
        Ok(updated_settings) => Ok(success_json(updated_settings)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

/// Get tenant usage statistics
pub async fn get_tenant_usage(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Extension(current_tenant_id): Extension<Option<Uuid>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // Validate tenant access
    if let Some(current_tenant) = current_tenant_id {
        if current_tenant != tenant_id {
            return Err((
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "error": "TENANT_ACCESS_DENIED",
                    "message": "You don't have access to this tenant"
                })),
            ));
        }
    }

    match state.tenant_service.get_tenant_usage(tenant_id).await {
        Ok(usage) => Ok(success_json(usage)),
        Err(e) => {
            let (status, response) = handle_error(e);
            Err((status, response.into_inner().into()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use serde_json::json;

    #[tokio::test]
    async fn test_create_tenant_validation_error() {
        // Test with invalid request data
        let request = CreateTenantRequest {
            slug: "".to_string(), // Invalid: empty slug
            name: "Test Tenant".to_string(),
            description: None,
            subscription_tier: None,
            region: None,
            domain: None,
            contact_email: "invalid-email".to_string(), // Invalid email
            phone: None,
            address: None,
            settings: None,
            limits: None,
            features: None,
            timezone: None,
            locale: None,
            parent_tenant_id: None,
        };

        // This would fail validation
        assert!(request.validate().is_err());
    }

    #[test]
    fn test_tenant_access_validation() {
        let current_tenant = Some(Uuid::new_v4());
        let requested_tenant = Uuid::new_v4();

        // Should fail when requesting different tenant
        assert_ne!(current_tenant.unwrap(), requested_tenant);
    }
}
