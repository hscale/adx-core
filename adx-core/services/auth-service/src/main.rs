use adx_shared::{init_tracing, ApiResponse, DatabaseManager, ResponseMetadata, TenantId, UserId};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use rbac::types::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

mod auth;
mod jwt;
mod rbac;

use jwt::JwtService;
use rbac::RbacService;

#[derive(Clone)]
pub struct AppState {
    pub jwt_service: Arc<JwtService>,
    pub rbac_service: Arc<RbacService>,
}

#[tokio::main]
async fn main() {
    init_tracing();

    let jwt_service = Arc::new(JwtService::new("dev_secret_key"));

    // Initialize database connection (placeholder for now)
    let db = Arc::new(
        adx_shared::DatabaseManager::new()
            .await
            .expect("Database connection failed"),
    );
    let rbac_service = Arc::new(RbacService::new(db));

    let app_state = AppState {
        jwt_service,
        rbac_service,
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/validate", post(validate_token))
        // RBAC endpoints
        .route("/api/v1/auth/permissions/check", post(check_permission))
        .route("/api/v1/auth/users/:user_id/roles", get(get_user_roles))
        .route("/api/v1/auth/roles/:role_id/assign", post(assign_role))
        .route("/api/v1/auth/audit/permissions", post(audit_permissions))
        .route("/api/v1/auth/review/access", post(start_access_review))
        .route(
            "/api/v1/auth/incident/security",
            post(handle_security_incident),
        )
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081").await.unwrap();
    tracing::info!(
        "Auth Service listening on {}",
        listener.local_addr().unwrap()
    );
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "Auth Service OK"
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    pub tenant_id: TenantId,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub user_id: UserId,
}

async fn login(
    State(app_state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, StatusCode> {
    // Mock authentication - replace with actual user validation
    let user_id = Uuid::new_v4();
    let roles = vec!["user".to_string()];

    let access_token = app_state
        .jwt_service
        .generate_access_token(user_id, request.tenant_id, roles)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let refresh_token = app_state
        .jwt_service
        .generate_refresh_token(user_id, request.tenant_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = LoginResponse {
        access_token,
        refresh_token,
        expires_in: 3600,
        user_id,
    };

    Ok(Json(ApiResponse {
        data: response,
        metadata: ResponseMetadata {
            correlation_id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            version: "1.0.0".to_string(),
        },
    }))
}

#[derive(Debug, Deserialize)]
pub struct ValidateTokenRequest {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct ValidateTokenResponse {
    pub valid: bool,
    pub user_id: Option<UserId>,
    pub tenant_id: Option<TenantId>,
    pub roles: Vec<String>,
}

async fn validate_token(
    State(app_state): State<AppState>,
    Json(request): Json<ValidateTokenRequest>,
) -> Result<Json<ApiResponse<ValidateTokenResponse>>, StatusCode> {
    match app_state.jwt_service.validate_token(&request.token) {
        Ok(claims) => {
            let response = ValidateTokenResponse {
                valid: true,
                user_id: Some(claims.sub),
                tenant_id: Some(claims.tenant_id),
                roles: claims.roles,
            };

            Ok(Json(ApiResponse {
                data: response,
                metadata: ResponseMetadata {
                    correlation_id: Uuid::new_v4(),
                    timestamp: chrono::Utc::now(),
                    version: "1.0.0".to_string(),
                },
            }))
        }
        Err(_) => {
            let response = ValidateTokenResponse {
                valid: false,
                user_id: None,
                tenant_id: None,
                roles: vec![],
            };

            Ok(Json(ApiResponse {
                data: response,
                metadata: ResponseMetadata {
                    correlation_id: Uuid::new_v4(),
                    timestamp: chrono::Utc::now(),
                    version: "1.0.0".to_string(),
                },
            }))
        }
    }
}

// ============================================================================
// RBAC ENDPOINT HANDLERS - Fast Permission Checks and Workflow Triggers
// ============================================================================

/// Fast permission check endpoint (< 10ms target)
/// Used by all services for authorization decisions
async fn check_permission(
    State(app_state): State<AppState>,
    Json(request): Json<PermissionCheckRequest>,
) -> Result<Json<ApiResponse<PermissionCheckResponse>>, StatusCode> {
    match app_state.rbac_service.check_permission(request).await {
        Ok(response) => Ok(Json(ApiResponse {
            data: response,
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Get user roles and effective permissions
async fn get_user_roles(
    State(app_state): State<AppState>,
    Path(user_id): Path<UserId>,
    Json(tenant_request): Json<TenantRequest>,
) -> Result<Json<ApiResponse<UserRolesResponse>>, StatusCode> {
    match app_state
        .rbac_service
        .get_user_roles(user_id, tenant_request.tenant_id)
        .await
    {
        Ok(response) => Ok(Json(ApiResponse {
            data: response,
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Complex role assignment - triggers Temporal workflow
async fn assign_role(
    State(app_state): State<AppState>,
    Path(_role_id): Path<Uuid>,
    Json(request): Json<RoleAssignmentInput>,
) -> Result<Json<ApiResponse<WorkflowStartResponse>>, StatusCode> {
    match app_state.rbac_service.assign_role_workflow(request).await {
        Ok(workflow_id) => Ok(Json(ApiResponse {
            data: WorkflowStartResponse {
                workflow_id,
                status: "started".to_string(),
                message: "Role assignment workflow started. Check status via workflow ID."
                    .to_string(),
            },
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Permission audit - triggers comprehensive audit workflow
async fn audit_permissions(
    State(app_state): State<AppState>,
    Json(request): Json<PermissionAuditInput>,
) -> Result<Json<ApiResponse<WorkflowStartResponse>>, StatusCode> {
    match app_state
        .rbac_service
        .audit_permissions_workflow(request)
        .await
    {
        Ok(workflow_id) => Ok(Json(ApiResponse {
            data: WorkflowStartResponse {
                workflow_id,
                status: "started".to_string(),
                message:
                    "Permission audit workflow started. Results will be available when complete."
                        .to_string(),
            },
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Access review - triggers periodic access certification workflow
async fn start_access_review(
    State(app_state): State<AppState>,
    Json(request): Json<AccessReviewInput>,
) -> Result<Json<ApiResponse<WorkflowStartResponse>>, StatusCode> {
    match app_state.rbac_service.access_review_workflow(request).await {
        Ok(workflow_id) => Ok(Json(ApiResponse {
            data: WorkflowStartResponse {
                workflow_id,
                status: "started".to_string(),
                message: "Access review workflow started. Reviewers will be notified.".to_string(),
            },
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Security incident response - triggers automated security workflow
async fn handle_security_incident(
    State(app_state): State<AppState>,
    Json(request): Json<SecurityIncidentInput>,
) -> Result<Json<ApiResponse<WorkflowStartResponse>>, StatusCode> {
    match app_state.rbac_service.security_incident_workflow(request).await {
        Ok(workflow_id) => Ok(Json(ApiResponse {
            data: WorkflowStartResponse {
                workflow_id,
                status: "started".to_string(),
                message: "Security incident response workflow started. Immediate actions are being taken.".to_string(),
            },
            metadata: ResponseMetadata {
                correlation_id: Uuid::new_v4(),
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
            },
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// ============================================================================
// SUPPORTING TYPES FOR ENDPOINTS
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct TenantRequest {
    pub tenant_id: TenantId,
}

#[derive(Debug, Serialize)]
pub struct WorkflowStartResponse {
    pub workflow_id: String,
    pub status: String,
    pub message: String,
}
