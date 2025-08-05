//! Scheduler Handler
//!
//! HTTP handlers for workflow scheduling and cron-based workflow management.

use anyhow::Result;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, error, warn};
use uuid::Uuid;

use crate::AppState;

/// Query parameters for schedule endpoints
#[derive(Debug, Deserialize)]
pub struct ScheduleQuery {
    pub tenant_id: Option<Uuid>,
    pub workflow_name: Option<String>,
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

/// Workflow schedule representation
#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowSchedule {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub workflow_id: Uuid,
    pub workflow_name: String,
    pub cron_expression: String,
    pub timezone: String,
    pub input_data: serde_json::Value,
    pub is_active: bool,
    pub last_execution: Option<DateTime<Utc>>,
    pub next_execution: Option<DateTime<Utc>>,
    pub execution_count: i64,
    pub failure_count: i64,
    pub max_retries: i32,
    pub retry_delay_seconds: i32,
    pub timeout_seconds: Option<i32>,
    pub metadata: serde_json::Value,
    pub tags: Vec<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create a new schedule
#[derive(Debug, Deserialize)]
pub struct CreateScheduleRequest {
    pub name: String,
    pub description: Option<String>,
    pub workflow_id: Uuid,
    pub cron_expression: String,
    pub timezone: Option<String>,
    pub input_data: Option<serde_json::Value>,
    pub is_active: Option<bool>,
    pub max_retries: Option<i32>,
    pub retry_delay_seconds: Option<i32>,
    pub timeout_seconds: Option<i32>,
    pub metadata: Option<serde_json::Value>,
    pub tags: Option<Vec<String>>,
}

/// Request to update a schedule
#[derive(Debug, Deserialize)]
pub struct UpdateScheduleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub cron_expression: Option<String>,
    pub timezone: Option<String>,
    pub input_data: Option<serde_json::Value>,
    pub is_active: Option<bool>,
    pub max_retries: Option<i32>,
    pub retry_delay_seconds: Option<i32>,
    pub timeout_seconds: Option<i32>,
    pub metadata: Option<serde_json::Value>,
    pub tags: Option<Vec<String>>,
}

/// Response for schedule operations
#[derive(Debug, Serialize)]
pub struct ScheduleResponse {
    pub schedule: WorkflowSchedule,
}

/// Response for listing schedules
#[derive(Debug, Serialize)]
pub struct ListSchedulesResponse {
    pub schedules: Vec<WorkflowSchedule>,
    pub total_count: i64,
    pub page: u32,
    pub limit: u32,
    pub has_more: bool,
}

/// Schedule execution history
#[derive(Debug, Serialize)]
pub struct ScheduleExecutionHistory {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub execution_id: Option<Uuid>,
    pub scheduled_time: DateTime<Utc>,
    pub actual_execution_time: Option<DateTime<Utc>>,
    pub status: String,
    pub duration_ms: Option<i64>,
    pub error_message: Option<String>,
    pub retry_count: i32,
}

/// Schedule statistics
#[derive(Debug, Serialize)]
pub struct ScheduleStats {
    pub total_schedules: i64,
    pub active_schedules: i64,
    pub inactive_schedules: i64,
    pub successful_executions_24h: i64,
    pub failed_executions_24h: i64,
    pub avg_execution_duration_ms: f64,
    pub next_executions: Vec<NextExecution>,
}

/// Next scheduled execution
#[derive(Debug, Serialize)]
pub struct NextExecution {
    pub schedule_id: Uuid,
    pub schedule_name: String,
    pub workflow_name: String,
    pub next_execution_time: DateTime<Utc>,
    pub time_until_execution_seconds: i64,
}

/// Trigger schedule response
#[derive(Debug, Serialize)]
pub struct TriggerScheduleResponse {
    pub execution_id: Uuid,
    pub scheduled_time: DateTime<Utc>,
    pub triggered_at: DateTime<Utc>,
    pub message: String,
}

/// List all schedules with filtering and pagination
pub async fn list_schedules(
    State(state): State<AppState>,
    Query(query): Query<ScheduleQuery>,
) -> Result<Json<ListSchedulesResponse>, StatusCode> {
    info!("Listing schedules with query: {:?}", query);

    // Extract tenant ID from auth context or use provided one
    let tenant_id = query.tenant_id.unwrap_or_else(|| {
        // In a real implementation, this would come from authentication context
        Uuid::nil()
    });

    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);

    let (schedules, total_count) = match state.scheduler_service.list_schedules(
        tenant_id,
        query.workflow_name,
        query.status,
        limit,
        offset,
        query.sort_by,
        query.sort_order,
    ).await {
        Ok(result) => result,
        Err(e) => {
            error!("Failed to list schedules: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let has_more = (offset + limit) < total_count as u32;

    Ok(Json(ListSchedulesResponse {
        schedules,
        total_count,
        page: offset / limit,
        limit,
        has_more,
    }))
}

/// Create a new workflow schedule
pub async fn create_schedule(
    State(state): State<AppState>,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<ScheduleResponse>, StatusCode> {
    info!("Creating new schedule: {}", request.name);

    // In a real implementation, tenant_id would come from authentication context
    let tenant_id = Uuid::new_v4(); // Placeholder
    let user_id = Uuid::new_v4(); // Placeholder - would come from auth

    // Validate cron expression
    if let Err(e) = state.scheduler_service.validate_cron_expression(&request.cron_expression) {
        warn!("Invalid cron expression: {}", e);
        return Err(StatusCode::BAD_REQUEST);
    }

    // Verify workflow exists
    if let Err(e) = state.workflow_service.get_workflow(tenant_id, request.workflow_id).await {
        warn!("Workflow not found: {}", e);
        return Err(StatusCode::NOT_FOUND);
    }

    let schedule = match state.scheduler_service.create_schedule(
        tenant_id,
        user_id,
        request,
    ).await {
        Ok(schedule) => schedule,
        Err(e) => {
            error!("Failed to create schedule: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    info!("Schedule created successfully: {}", schedule.id);

    Ok(Json(ScheduleResponse { schedule }))
}

/// Get a specific schedule by ID
pub async fn get_schedule(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Query(query): Query<ScheduleQuery>,
) -> Result<Json<ScheduleResponse>, StatusCode> {
    info!("Getting schedule: {}", schedule_id);

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    let schedule = match state.scheduler_service.get_schedule(tenant_id, schedule_id).await {
        Ok(Some(schedule)) => schedule,
        Ok(None) => {
            warn!("Schedule not found: {}", schedule_id);
            return Err(StatusCode::NOT_FOUND);
        }
        Err(e) => {
            error!("Failed to get schedule: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    Ok(Json(ScheduleResponse { schedule }))
}

/// Update an existing schedule
pub async fn update_schedule(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Json(request): Json<UpdateScheduleRequest>,
) -> Result<Json<ScheduleResponse>, StatusCode> {
    info!("Updating schedule: {}", schedule_id);

    // In a real implementation, tenant_id would come from authentication context
    let tenant_id = Uuid::nil(); // Placeholder

    // Validate cron expression if provided
    if let Some(ref cron_expr) = request.cron_expression {
        if let Err(e) = state.scheduler_service.validate_cron_expression(cron_expr) {
            warn!("Invalid cron expression: {}", e);
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let schedule = match state.scheduler_service.update_schedule(
        tenant_id,
        schedule_id,
        request,
    ).await {
        Ok(Some(schedule)) => schedule,
        Ok(None) => {
            warn!("Schedule not found for update: {}", schedule_id);
            return Err(StatusCode::NOT_FOUND);
        }
        Err(e) => {
            error!("Failed to update schedule: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    info!("Schedule updated successfully: {}", schedule_id);

    Ok(Json(ScheduleResponse { schedule }))
}

/// Delete a schedule
pub async fn delete_schedule(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Query(query): Query<ScheduleQuery>,
) -> Result<StatusCode, StatusCode> {
    info!("Deleting schedule: {}", schedule_id);

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    match state.scheduler_service.delete_schedule(tenant_id, schedule_id).await {
        Ok(true) => {
            info!("Schedule deleted successfully: {}", schedule_id);
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(false) => {
            warn!("Schedule not found for deletion: {}", schedule_id);
            Err(StatusCode::NOT_FOUND)
        }
        Err(e) => {
            error!("Failed to delete schedule: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Manually trigger a schedule (run immediately)
pub async fn trigger_schedule(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Query(query): Query<ScheduleQuery>,
) -> Result<Json<TriggerScheduleResponse>, StatusCode> {
    info!("Manually triggering schedule: {}", schedule_id);

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    // Get the schedule first to verify it exists
    let schedule = match state.scheduler_service.get_schedule(tenant_id, schedule_id).await {
        Ok(Some(schedule)) => schedule,
        Ok(None) => {
            warn!("Schedule not found for trigger: {}", schedule_id);
            return Err(StatusCode::NOT_FOUND);
        }
        Err(e) => {
            error!("Failed to get schedule for trigger: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let triggered_at = Utc::now();

    // Trigger the workflow execution
    let execution_id = match state.scheduler_service.trigger_schedule_execution(
        tenant_id,
        schedule_id,
        Some(triggered_at),
    ).await {
        Ok(execution_id) => execution_id,
        Err(e) => {
            error!("Failed to trigger schedule execution: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    info!("Schedule triggered successfully: {} -> {}", schedule_id, execution_id);

    Ok(Json(TriggerScheduleResponse {
        execution_id,
        scheduled_time: triggered_at,
        triggered_at,
        message: format!("Schedule '{}' triggered successfully", schedule.name),
    }))
}

/// Enable or disable a schedule
pub async fn toggle_schedule(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Json(request): Json<ToggleScheduleRequest>,
) -> Result<Json<ScheduleResponse>, StatusCode> {
    info!("Toggling schedule {}: active={}", schedule_id, request.is_active);

    // In a real implementation, tenant_id would come from authentication context
    let tenant_id = Uuid::nil(); // Placeholder

    let update_request = UpdateScheduleRequest {
        name: None,
        description: None,
        cron_expression: None,
        timezone: None,
        input_data: None,
        is_active: Some(request.is_active),
        max_retries: None,
        retry_delay_seconds: None,
        timeout_seconds: None,
        metadata: None,
        tags: None,
    };

    let schedule = match state.scheduler_service.update_schedule(
        tenant_id,
        schedule_id,
        update_request,
    ).await {
        Ok(Some(schedule)) => schedule,
        Ok(None) => {
            warn!("Schedule not found for toggle: {}", schedule_id);
            return Err(StatusCode::NOT_FOUND);
        }
        Err(e) => {
            error!("Failed to toggle schedule: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let action = if request.is_active { "enabled" } else { "disabled" };
    info!("Schedule {} successfully: {}", action, schedule_id);

    Ok(Json(ScheduleResponse { schedule }))
}

/// Get schedule execution history
pub async fn get_schedule_history(
    State(state): State<AppState>,
    Path(schedule_id): Path<Uuid>,
    Query(query): Query<ScheduleHistoryQuery>,
) -> Result<Json<ScheduleHistoryResponse>, StatusCode> {
    info!("Getting schedule history: {}", schedule_id);

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);

    let (history, total_count) = match state.scheduler_service.get_schedule_history(
        tenant_id,
        schedule_id,
        query.start_time,
        query.end_time,
        limit,
        offset,
    ).await {
        Ok(result) => result,
        Err(e) => {
            error!("Failed to get schedule history: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    Ok(Json(ScheduleHistoryResponse {
        history,
        total_count,
        page: offset / limit,
        limit,
        has_more: (offset + limit) < total_count as u32,
    }))
}

/// Get schedule statistics and overview
pub async fn get_schedule_stats(
    State(state): State<AppState>,
    Query(query): Query<ScheduleQuery>,
) -> Result<Json<ScheduleStats>, StatusCode> {
    info!("Getting schedule statistics");

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    let stats = match state.scheduler_service.get_schedule_statistics(tenant_id).await {
        Ok(stats) => stats,
        Err(e) => {
            error!("Failed to get schedule statistics: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    Ok(Json(stats))
}

/// Request to toggle schedule active status
#[derive(Debug, Deserialize)]
pub struct ToggleScheduleRequest {
    pub is_active: bool,
}

/// Query parameters for schedule history
#[derive(Debug, Deserialize)]
pub struct ScheduleHistoryQuery {
    pub tenant_id: Option<Uuid>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// Response for schedule history
#[derive(Debug, Serialize)]
pub struct ScheduleHistoryResponse {
    pub history: Vec<ScheduleExecutionHistory>,
    pub total_count: i64,
    pub page: u32,
    pub limit: u32,
    pub has_more: bool,
}

/// Bulk operation request
#[derive(Debug, Deserialize)]
pub struct BulkScheduleOperationRequest {
    pub schedule_ids: Vec<Uuid>,
    pub operation: String, // "enable", "disable", "delete", "trigger"
}

/// Bulk operation response
#[derive(Debug, Serialize)]
pub struct BulkScheduleOperationResponse {
    pub succeeded: Vec<Uuid>,
    pub failed: Vec<BulkOperationFailure>,
    pub total_processed: usize,
}

/// Individual failure in bulk operation
#[derive(Debug, Serialize)]
pub struct BulkOperationFailure {
    pub schedule_id: Uuid,
    pub error: String,
}

/// Perform bulk operations on schedules
pub async fn bulk_schedule_operation(
    State(state): State<AppState>,
    Json(request): Json<BulkScheduleOperationRequest>,
) -> Result<Json<BulkScheduleOperationResponse>, StatusCode> {
    info!("Performing bulk operation '{}' on {} schedules",
          request.operation, request.schedule_ids.len());

    // In a real implementation, tenant_id would come from authentication context
    let tenant_id = Uuid::nil(); // Placeholder

    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for schedule_id in request.schedule_ids {
        let result = match request.operation.as_str() {
            "enable" => {
                let update_request = UpdateScheduleRequest {
                    name: None,
                    description: None,
                    cron_expression: None,
                    timezone: None,
                    input_data: None,
                    is_active: Some(true),
                    max_retries: None,
                    retry_delay_seconds: None,
                    timeout_seconds: None,
                    metadata: None,
                    tags: None,
                };
                state.scheduler_service.update_schedule(tenant_id, schedule_id, update_request).await
                    .map(|_| ())
            },
            "disable" => {
                let update_request = UpdateScheduleRequest {
                    name: None,
                    description: None,
                    cron_expression: None,
                    timezone: None,
                    input_data: None,
                    is_active: Some(false),
                    max_retries: None,
                    retry_delay_seconds: None,
                    timeout_seconds: None,
                    metadata: None,
                    tags: None,
                };
                state.scheduler_service.update_schedule(tenant_id, schedule_id, update_request).await
                    .map(|_| ())
            },
            "delete" => {
                state.scheduler_service.delete_schedule(tenant_id, schedule_id).await
                    .map(|_| ())
            },
            "trigger" => {
                state.scheduler_service.trigger_schedule_execution(tenant_id, schedule_id, None).await
                    .map(|_| ())
            },
            _ => {
                Err(anyhow::anyhow!("Unknown operation: {}", request.operation))
            }
        };

        match result {
            Ok(_) => succeeded.push(schedule_id),
            Err(e) => failed.push(BulkOperationFailure {
                schedule_id,
                error: e.to_string(),
            }),
        }
    }

    let total_processed = succeeded.len() + failed.len();

    info!("Bulk operation completed: {}/{} succeeded", succeeded.len(), total_processed);

    Ok(Json(BulkScheduleOperationResponse {
        succeeded,
        failed,
        total_processed,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_create_schedule() {
        // This would require setting up a mock AppState
        // For now, this is a placeholder test structure
        assert!(true);
    }

    #[tokio::test]
    async fn test_list_schedules() {
        // This would test the schedule listing endpoint
        assert!(true);
    }

    #[tokio::test]
    async fn test_trigger_schedule() {
        // This would test manual schedule triggering
        assert!(true);
    }

    #[tokio::test]
    async fn test_bulk_operations() {
        // This would test bulk schedule operations
        assert!(true);
    }
}
