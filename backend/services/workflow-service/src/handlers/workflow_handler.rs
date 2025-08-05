//! Workflow handler for the ADX CORE Workflow Service
//!
//! This module contains HTTP handlers for workflow management operations
//! including CRUD operations, execution control, and workflow lifecycle management.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

use crate::{
    models::{
        CreateWorkflowRequest, ErrorResponse, PaginatedResponse, PaginationParams,
        StartWorkflowRequest, SuccessResponse, UpdateWorkflowRequest, Workflow,
        WorkflowFilters, WorkflowSignalRequest, WorkflowQueryRequest, WorkflowQueryResult,
        WorkflowStatus, SortParams
    },
    AppState,
};

/// List workflows with filtering and pagination
pub async fn list_workflows(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
    Query(filters): Query<WorkflowFilters>,
    Query(sort): Query<SortParams>,
) -> Result<Json<PaginatedResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate pagination parameters
    if let Err(validation_errors) = pagination.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid pagination parameters: {:?}", validation_errors),
            )),
        ));
    }

    match state
        .workflow_service
        .list_workflows(pagination, filters, sort)
        .await
    {
        Ok(paginated_workflows) => Ok(Json(paginated_workflows)),
        Err(e) => {
            tracing::error!("Failed to list workflows: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to retrieve workflows",
                )),
            ))
        }
    }
}

/// Get a specific workflow by ID
pub async fn get_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
) -> Result<Json<SuccessResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    match state.workflow_service.get_workflow(workflow_id).await {
        Ok(Some(workflow)) => Ok(Json(SuccessResponse::new(workflow))),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                &format!("Workflow with ID {} not found", workflow_id),
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to get workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to retrieve workflow",
                )),
            ))
        }
    }
}

/// Create a new workflow
pub async fn create_workflow(
    State(state): State<AppState>,
    Json(request): Json<CreateWorkflowRequest>,
) -> Result<Json<SuccessResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid workflow data: {:?}", validation_errors),
            )),
        ));
    }

    match state.workflow_service.create_workflow(request).await {
        Ok(workflow) => Ok(Json(
            SuccessResponse::new(workflow).with_message("Workflow created successfully")
        )),
        Err(e) => {
            tracing::error!("Failed to create workflow: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to create workflow",
                )),
            ))
        }
    }
}

/// Update an existing workflow
pub async fn update_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<UpdateWorkflowRequest>,
) -> Result<Json<SuccessResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid workflow update data: {:?}", validation_errors),
            )),
        ));
    }

    match state
        .workflow_service
        .update_workflow(workflow_id, request)
        .await
    {
        Ok(Some(workflow)) => Ok(Json(
            SuccessResponse::new(workflow).with_message("Workflow updated successfully")
        )),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                &format!("Workflow with ID {} not found", workflow_id),
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to update workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to update workflow",
                )),
            ))
        }
    }
}

/// Delete a workflow
pub async fn delete_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
) -> Result<Json<SuccessResponse<()>>, (StatusCode, Json<ErrorResponse>)> {
    match state.workflow_service.delete_workflow(workflow_id).await {
        Ok(true) => Ok(Json(
            SuccessResponse::new(()).with_message("Workflow deleted successfully")
        )),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                &format!("Workflow with ID {} not found", workflow_id),
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to delete workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to delete workflow",
                )),
            ))
        }
    }
}

/// Start a workflow execution
pub async fn start_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<StartWorkflowRequest>,
) -> Result<Json<SuccessResponse<WorkflowExecutionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid start workflow request: {:?}", validation_errors),
            )),
        ));
    }

    // Ensure the workflow_id in the path matches the request
    if request.workflow_id != workflow_id {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "InvalidRequest",
                "Workflow ID in path does not match request body",
            )),
        ));
    }

    match state.workflow_service.start_workflow(request).await {
        Ok(execution) => {
            let response = WorkflowExecutionResponse {
                execution_id: execution.execution_id,
                run_id: execution.run_id,
                status: execution.status,
                started_at: execution.started_at,
            };
            Ok(Json(
                SuccessResponse::new(response).with_message("Workflow started successfully")
            ))
        }
        Err(e) => {
            tracing::error!("Failed to start workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to start workflow",
                )),
            ))
        }
    }
}

/// Stop a workflow execution
pub async fn stop_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<StopWorkflowRequest>,
) -> Result<Json<SuccessResponse<()>>, (StatusCode, Json<ErrorResponse>)> {
    match state
        .workflow_service
        .stop_workflow(workflow_id, request.execution_id, request.reason)
        .await
    {
        Ok(true) => Ok(Json(
            SuccessResponse::new(()).with_message("Workflow stopped successfully")
        )),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                "Workflow execution not found or already stopped",
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to stop workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to stop workflow",
                )),
            ))
        }
    }
}

/// Pause a workflow execution
pub async fn pause_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<PauseWorkflowRequest>,
) -> Result<Json<SuccessResponse<()>>, (StatusCode, Json<ErrorResponse>)> {
    match state
        .workflow_service
        .pause_workflow(workflow_id, request.execution_id)
        .await
    {
        Ok(true) => Ok(Json(
            SuccessResponse::new(()).with_message("Workflow paused successfully")
        )),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                "Workflow execution not found or cannot be paused",
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to pause workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to pause workflow",
                )),
            ))
        }
    }
}

/// Resume a paused workflow execution
pub async fn resume_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<ResumeWorkflowRequest>,
) -> Result<Json<SuccessResponse<()>>, (StatusCode, Json<ErrorResponse>)> {
    match state
        .workflow_service
        .resume_workflow(workflow_id, request.execution_id)
        .await
    {
        Ok(true) => Ok(Json(
            SuccessResponse::new(()).with_message("Workflow resumed successfully")
        )),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                "Workflow execution not found or not paused",
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to resume workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to resume workflow",
                )),
            ))
        }
    }
}

/// Send a signal to a workflow execution
pub async fn signal_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<WorkflowSignalRequest>,
) -> Result<Json<SuccessResponse<()>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid signal request: {:?}", validation_errors),
            )),
        ));
    }

    match state
        .workflow_service
        .signal_workflow(workflow_id, request)
        .await
    {
        Ok(()) => Ok(Json(
            SuccessResponse::new(()).with_message("Signal sent successfully")
        )),
        Err(e) => {
            tracing::error!("Failed to signal workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to send signal to workflow",
                )),
            ))
        }
    }
}

/// Query a workflow execution
pub async fn query_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Json(request): Json<WorkflowQueryRequest>,
) -> Result<Json<SuccessResponse<WorkflowQueryResult>>, (StatusCode, Json<ErrorResponse>)> {
    // Validate the request
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(
                "ValidationError",
                &format!("Invalid query request: {:?}", validation_errors),
            )),
        ));
    }

    match state
        .workflow_service
        .query_workflow(workflow_id, request)
        .await
    {
        Ok(result) => Ok(Json(SuccessResponse::new(result))),
        Err(e) => {
            tracing::error!("Failed to query workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to query workflow",
                )),
            ))
        }
    }
}

/// Get workflow statistics
pub async fn get_workflow_stats(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
    Query(params): Query<StatsParams>,
) -> Result<Json<SuccessResponse<WorkflowStats>>, (StatusCode, Json<ErrorResponse>)> {
    match state
        .workflow_service
        .get_workflow_statistics(workflow_id, params.period)
        .await
    {
        Ok(stats) => Ok(Json(SuccessResponse::new(stats))),
        Err(e) => {
            tracing::error!("Failed to get workflow stats for {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to retrieve workflow statistics",
                )),
            ))
        }
    }
}

/// Publish a draft workflow
pub async fn publish_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
) -> Result<Json<SuccessResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    match state.workflow_service.publish_workflow(workflow_id).await {
        Ok(Some(workflow)) => Ok(Json(
            SuccessResponse::new(workflow).with_message("Workflow published successfully")
        )),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                &format!("Workflow with ID {} not found", workflow_id),
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to publish workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to publish workflow",
                )),
            ))
        }
    }
}

/// Archive a workflow
pub async fn archive_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<Uuid>,
) -> Result<Json<SuccessResponse<Workflow>>, (StatusCode, Json<ErrorResponse>)> {
    match state.workflow_service.archive_workflow(workflow_id).await {
        Ok(Some(workflow)) => Ok(Json(
            SuccessResponse::new(workflow).with_message("Workflow archived successfully")
        )),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse::new(
                "NotFound",
                &format!("Workflow with ID {} not found", workflow_id),
            )),
        )),
        Err(e) => {
            tracing::error!("Failed to archive workflow {}: {}", workflow_id, e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse::new(
                    "InternalServerError",
                    "Failed to archive workflow",
                )),
            ))
        }
    }
}

/// Request DTOs for workflow operations
#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowExecutionResponse {
    pub execution_id: String,
    pub run_id: String,
    pub status: crate::models::ExecutionStatus,
    pub started_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StopWorkflowRequest {
    pub execution_id: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PauseWorkflowRequest {
    pub execution_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResumeWorkflowRequest {
    pub execution_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatsParams {
    pub period: Option<String>, // "hour", "day", "week", "month"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowStats {
    pub total_executions: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    pub average_duration_ms: f64,
    pub success_rate: f64,
    pub last_execution_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;
    use std::sync::Arc;

    // Mock implementations would go here for testing
    // This would require setting up mock services and test data

    #[tokio::test]
    async fn test_workflow_handler_validation() {
        // Test validation of request parameters
        let invalid_request = CreateWorkflowRequest {
            name: "".to_string(), // Invalid: too short
            description: None,
            category: crate::models::WorkflowCategory::UserManagement,
            priority: crate::models::PriorityLevel::Normal,
            definition: crate::models::WorkflowDefinition {
                version: "1.0.0".to_string(),
                name: "Test".to_string(),
                description: None,
                inputs: vec![],
                outputs: vec![],
                activities: vec![],
                flows: vec![],
                error_handlers: vec![],
                compensation_handlers: vec![],
            },
            configuration: crate::models::WorkflowConfiguration::default(),
            metadata: None,
        };

        assert!(invalid_request.validate().is_err());
    }

    #[tokio::test]
    async fn test_pagination_validation() {
        let invalid_pagination = PaginationParams {
            limit: Some(2000), // Invalid: too large
            offset: Some(0),
            cursor: None,
        };

        assert!(invalid_pagination.validate().is_err());
    }
}
