//! Execution Repository
//!
//! Handles database operations for workflow execution tracking and management.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;
use std::collections::HashMap;

use crate::models::execution::{
    WorkflowExecution, ExecutionStatus, ExecutionResult, ActivityExecution,
    CreateExecutionRequest, UpdateExecutionRequest, ExecutionListFilter,
    ExecutionMetrics, ExecutionHistory
};

/// Repository for workflow execution database operations
#[derive(Clone)]
pub struct ExecutionRepository {
    pool: PgPool,
}

impl ExecutionRepository {
    /// Create a new execution repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new workflow execution record
    pub async fn create_execution(
        &self,
        tenant_id: Uuid,
        request: CreateExecutionRequest,
    ) -> Result<WorkflowExecution> {
        let execution_id = Uuid::new_v4();
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_executions (
                id, tenant_id, workflow_id, workflow_name, workflow_version,
                temporal_workflow_id, temporal_run_id, status, input, result,
                started_by, started_at, completed_at, error_message,
                metadata, tags, duration_ms
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17
            ) RETURNING *
            "#,
            execution_id,
            tenant_id,
            request.workflow_id,
            request.workflow_name,
            request.workflow_version,
            request.temporal_workflow_id,
            request.temporal_run_id,
            ExecutionStatus::Running as i32,
            serde_json::to_value(&request.input).unwrap_or_default(),
            None::<serde_json::Value>,
            request.started_by,
            now,
            None::<DateTime<Utc>>,
            None::<String>,
            serde_json::to_value(&request.metadata).unwrap_or_default(),
            &request.tags.unwrap_or_default(),
            None::<i64>
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create workflow execution")?;

        self.row_to_execution(row).await
    }

    /// Get execution by ID
    pub async fn get_execution(
        &self,
        tenant_id: Uuid,
        execution_id: Uuid,
    ) -> Result<Option<WorkflowExecution>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_executions
            WHERE id = $1 AND tenant_id = $2
            "#,
            execution_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get execution")?;

        match row {
            Some(row) => Ok(Some(self.row_to_execution(row).await?)),
            None => Ok(None),
        }
    }

    /// Get execution by Temporal workflow ID
    pub async fn get_execution_by_temporal_id(
        &self,
        tenant_id: Uuid,
        temporal_workflow_id: &str,
    ) -> Result<Option<WorkflowExecution>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_executions
            WHERE temporal_workflow_id = $1 AND tenant_id = $2
            "#,
            temporal_workflow_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get execution by temporal ID")?;

        match row {
            Some(row) => Ok(Some(self.row_to_execution(row).await?)),
            None => Ok(None),
        }
    }

    /// Update execution status and result
    pub async fn update_execution(
        &self,
        tenant_id: Uuid,
        execution_id: Uuid,
        request: UpdateExecutionRequest,
    ) -> Result<Option<WorkflowExecution>> {
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            UPDATE workflow_executions SET
                status = COALESCE($1, status),
                result = COALESCE($2, result),
                completed_at = COALESCE($3, completed_at),
                error_message = COALESCE($4, error_message),
                metadata = COALESCE($5, metadata),
                duration_ms = COALESCE($6, duration_ms),
                updated_at = $7
            WHERE id = $8 AND tenant_id = $9
            RETURNING *
            "#,
            request.status.map(|s| s as i32),
            request.result.map(|r| serde_json::to_value(r)).transpose()?,
            request.completed_at,
            request.error_message,
            request.metadata.map(|m| serde_json::to_value(m)).transpose()?,
            request.duration_ms,
            now,
            execution_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to update execution")?;

        match row {
            Some(row) => Ok(Some(self.row_to_execution(row).await?)),
            None => Ok(None),
        }
    }

    /// Complete execution with result
    pub async fn complete_execution(
        &self,
        tenant_id: Uuid,
        execution_id: Uuid,
        status: ExecutionStatus,
        result: Option<ExecutionResult>,
        error_message: Option<String>,
    ) -> Result<bool> {
        let now = Utc::now();

        // Calculate duration if we have a started_at time
        let duration_query = sqlx::query!(
            "SELECT started_at FROM workflow_executions WHERE id = $1 AND tenant_id = $2",
            execution_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await?;

        let duration_ms = if let Some(row) = duration_query {
            Some((now - row.started_at).num_milliseconds())
        } else {
            None
        };

        let result_value = sqlx::query!(
            r#"
            UPDATE workflow_executions SET
                status = $1,
                result = $2,
                completed_at = $3,
                error_message = $4,
                duration_ms = $5,
                updated_at = $6
            WHERE id = $7 AND tenant_id = $8
            "#,
            status as i32,
            result.map(|r| serde_json::to_value(r)).transpose()?,
            now,
            error_message,
            duration_ms,
            now,
            execution_id,
            tenant_id
        )
        .execute(&self.pool)
        .await
        .context("Failed to complete execution")?;

        Ok(result_value.rows_affected() > 0)
    }

    /// List executions with filtering and pagination
    pub async fn list_executions(
        &self,
        tenant_id: Uuid,
        filter: ExecutionListFilter,
    ) -> Result<Vec<WorkflowExecution>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            "SELECT * FROM workflow_executions WHERE tenant_id = "
        );
        query_builder.push_bind(tenant_id);

        // Apply filters
        if let Some(workflow_id) = filter.workflow_id {
            query_builder.push(" AND workflow_id = ");
            query_builder.push_bind(workflow_id);
        }

        if let Some(status) = filter.status {
            query_builder.push(" AND status = ");
            query_builder.push_bind(status as i32);
        }

        if let Some(started_by) = filter.started_by {
            query_builder.push(" AND started_by = ");
            query_builder.push_bind(started_by);
        }

        if let Some(started_after) = filter.started_after {
            query_builder.push(" AND started_at > ");
            query_builder.push_bind(started_after);
        }

        if let Some(started_before) = filter.started_before {
            query_builder.push(" AND started_at < ");
            query_builder.push_bind(started_before);
        }

        if let Some(workflow_name) = filter.workflow_name {
            query_builder.push(" AND workflow_name ILIKE ");
            query_builder.push_bind(format!("%{}%", workflow_name));
        }

        // Add ordering
        query_builder.push(" ORDER BY ");
        match filter.sort_by.as_deref().unwrap_or("started_at") {
            "workflow_name" => query_builder.push("workflow_name"),
            "status" => query_builder.push("status"),
            "completed_at" => query_builder.push("completed_at"),
            "duration_ms" => query_builder.push("duration_ms"),
            _ => query_builder.push("started_at"),
        };

        match filter.sort_order.as_deref().unwrap_or("desc") {
            "asc" => query_builder.push(" ASC"),
            _ => query_builder.push(" DESC"),
        }

        // Add pagination
        if let Some(limit) = filter.limit {
            query_builder.push(" LIMIT ");
            query_builder.push_bind(limit as i64);
        }

        if let Some(offset) = filter.offset {
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset as i64);
        }

        let query = query_builder.build();
        let rows = query.fetch_all(&self.pool).await
            .context("Failed to list executions")?;

        let mut executions = Vec::new();
        for row in rows {
            executions.push(self.row_to_execution(row).await?);
        }

        Ok(executions)
    }

    /// Get execution count for filters
    pub async fn get_execution_count(
        &self,
        tenant_id: Uuid,
        filter: ExecutionListFilter,
    ) -> Result<i64> {
        let mut query_builder = sqlx::QueryBuilder::new(
            "SELECT COUNT(*) FROM workflow_executions WHERE tenant_id = "
        );
        query_builder.push_bind(tenant_id);

        // Apply same filters as list_executions
        if let Some(workflow_id) = filter.workflow_id {
            query_builder.push(" AND workflow_id = ");
            query_builder.push_bind(workflow_id);
        }

        if let Some(status) = filter.status {
            query_builder.push(" AND status = ");
            query_builder.push_bind(status as i32);
        }

        if let Some(started_by) = filter.started_by {
            query_builder.push(" AND started_by = ");
            query_builder.push_bind(started_by);
        }

        if let Some(started_after) = filter.started_after {
            query_builder.push(" AND started_at > ");
            query_builder.push_bind(started_after);
        }

        if let Some(started_before) = filter.started_before {
            query_builder.push(" AND started_at < ");
            query_builder.push_bind(started_before);
        }

        let query = query_builder.build_query_scalar::<i64>();
        let count = query.fetch_one(&self.pool).await
            .context("Failed to get execution count")?;

        Ok(count)
    }

    /// Get executions by status
    pub async fn get_executions_by_status(
        &self,
        tenant_id: Uuid,
        status: ExecutionStatus,
        limit: Option<u32>,
    ) -> Result<Vec<WorkflowExecution>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_executions
            WHERE tenant_id = $1 AND status = $2
            ORDER BY started_at DESC
            LIMIT $3
            "#,
            tenant_id,
            status as i32,
            limit.unwrap_or(100) as i64
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get executions by status")?;

        let mut executions = Vec::new();
        for row in rows {
            executions.push(self.row_to_execution(row).await?);
        }

        Ok(executions)
    }

    /// Get execution metrics for a time period
    pub async fn get_execution_metrics(
        &self,
        tenant_id: Uuid,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<ExecutionMetrics> {
        let metrics_row = sqlx::query!(
            r#"
            SELECT
                COUNT(*) as total_executions,
                COUNT(CASE WHEN status = $3 THEN 1 END) as successful_executions,
                COUNT(CASE WHEN status = $4 THEN 1 END) as failed_executions,
                COUNT(CASE WHEN status = $5 THEN 1 END) as running_executions,
                COUNT(CASE WHEN status = $6 THEN 1 END) as cancelled_executions,
                AVG(duration_ms) as avg_duration_ms,
                MAX(duration_ms) as max_duration_ms,
                MIN(duration_ms) as min_duration_ms
            FROM workflow_executions
            WHERE tenant_id = $1
            AND started_at >= $2
            AND started_at <= $7
            "#,
            tenant_id,
            start_time,
            ExecutionStatus::Completed as i32,
            ExecutionStatus::Failed as i32,
            ExecutionStatus::Running as i32,
            ExecutionStatus::Cancelled as i32,
            end_time
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get execution metrics")?;

        Ok(ExecutionMetrics {
            total_executions: metrics_row.total_executions.unwrap_or(0) as u64,
            successful_executions: metrics_row.successful_executions.unwrap_or(0) as u64,
            failed_executions: metrics_row.failed_executions.unwrap_or(0) as u64,
            running_executions: metrics_row.running_executions.unwrap_or(0) as u64,
            cancelled_executions: metrics_row.cancelled_executions.unwrap_or(0) as u64,
            avg_duration_ms: metrics_row.avg_duration_ms.map(|d| d as f64),
            max_duration_ms: metrics_row.max_duration_ms,
            min_duration_ms: metrics_row.min_duration_ms,
            period_start: start_time,
            period_end: end_time,
        })
    }

    /// Get execution statistics by workflow
    pub async fn get_execution_stats_by_workflow(
        &self,
        tenant_id: Uuid,
    ) -> Result<HashMap<String, ExecutionMetrics>> {
        let rows = sqlx::query!(
            r#"
            SELECT
                workflow_name,
                COUNT(*) as total_executions,
                COUNT(CASE WHEN status = $2 THEN 1 END) as successful_executions,
                COUNT(CASE WHEN status = $3 THEN 1 END) as failed_executions,
                COUNT(CASE WHEN status = $4 THEN 1 END) as running_executions,
                COUNT(CASE WHEN status = $5 THEN 1 END) as cancelled_executions,
                AVG(duration_ms) as avg_duration_ms,
                MAX(duration_ms) as max_duration_ms,
                MIN(duration_ms) as min_duration_ms
            FROM workflow_executions
            WHERE tenant_id = $1
            GROUP BY workflow_name
            "#,
            tenant_id,
            ExecutionStatus::Completed as i32,
            ExecutionStatus::Failed as i32,
            ExecutionStatus::Running as i32,
            ExecutionStatus::Cancelled as i32
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get execution stats by workflow")?;

        let mut stats = HashMap::new();
        for row in rows {
            let metrics = ExecutionMetrics {
                total_executions: row.total_executions.unwrap_or(0) as u64,
                successful_executions: row.successful_executions.unwrap_or(0) as u64,
                failed_executions: row.failed_executions.unwrap_or(0) as u64,
                running_executions: row.running_executions.unwrap_or(0) as u64,
                cancelled_executions: row.cancelled_executions.unwrap_or(0) as u64,
                avg_duration_ms: row.avg_duration_ms.map(|d| d as f64),
                max_duration_ms: row.max_duration_ms,
                min_duration_ms: row.min_duration_ms,
                period_start: Utc::now() - chrono::Duration::days(30), // Default to last 30 days
                period_end: Utc::now(),
            };
            stats.insert(row.workflow_name, metrics);
        }

        Ok(stats)
    }

    /// Create activity execution record
    pub async fn create_activity_execution(
        &self,
        tenant_id: Uuid,
        execution_id: Uuid,
        activity: ActivityExecution,
    ) -> Result<ActivityExecution> {
        let activity_id = Uuid::new_v4();

        let row = sqlx::query!(
            r#"
            INSERT INTO activity_executions (
                id, execution_id, tenant_id, activity_name, status,
                input, output, error_message, attempt, max_attempts,
                started_at, completed_at, duration_ms
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13
            ) RETURNING *
            "#,
            activity_id,
            execution_id,
            tenant_id,
            activity.activity_name,
            activity.status as i32,
            serde_json::to_value(&activity.input).ok(),
            serde_json::to_value(&activity.output).ok(),
            activity.error_message,
            activity.attempt,
            activity.max_attempts,
            activity.started_at,
            activity.completed_at,
            activity.duration_ms
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create activity execution")?;

        Ok(ActivityExecution {
            id: row.id,
            execution_id: row.execution_id,
            activity_name: row.activity_name,
            status: match row.status {
                0 => ExecutionStatus::Running,
                1 => ExecutionStatus::Completed,
                2 => ExecutionStatus::Failed,
                3 => ExecutionStatus::Cancelled,
                _ => ExecutionStatus::Running,
            },
            input: row.input.and_then(|v| serde_json::from_value(v).ok()),
            output: row.output.and_then(|v| serde_json::from_value(v).ok()),
            error_message: row.error_message,
            attempt: row.attempt,
            max_attempts: row.max_attempts,
            started_at: row.started_at,
            completed_at: row.completed_at,
            duration_ms: row.duration_ms,
        })
    }

    /// Get activities for execution
    pub async fn get_execution_activities(
        &self,
        tenant_id: Uuid,
        execution_id: Uuid,
    ) -> Result<Vec<ActivityExecution>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM activity_executions
            WHERE execution_id = $1 AND tenant_id = $2
            ORDER BY started_at ASC
            "#,
            execution_id,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get execution activities")?;

        let mut activities = Vec::new();
        for row in rows {
            activities.push(ActivityExecution {
                id: row.id,
                execution_id: row.execution_id,
                activity_name: row.activity_name,
                status: match row.status {
                    0 => ExecutionStatus::Running,
                    1 => ExecutionStatus::Completed,
                    2 => ExecutionStatus::Failed,
                    3 => ExecutionStatus::Cancelled,
                    _ => ExecutionStatus::Running,
                },
                input: row.input.and_then(|v| serde_json::from_value(v).ok()),
                output: row.output.and_then(|v| serde_json::from_value(v).ok()),
                error_message: row.error_message,
                attempt: row.attempt,
                max_attempts: row.max_attempts,
                started_at: row.started_at,
                completed_at: row.completed_at,
                duration_ms: row.duration_ms,
            });
        }

        Ok(activities)
    }

    /// Delete old executions (cleanup)
    pub async fn delete_old_executions(
        &self,
        tenant_id: Uuid,
        older_than: DateTime<Utc>,
    ) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            DELETE FROM workflow_executions
            WHERE tenant_id = $1 AND started_at < $2
            "#,
            tenant_id,
            older_than
        )
        .execute(&self.pool)
        .await
        .context("Failed to delete old executions")?;

        Ok(result.rows_affected())
    }

    /// Health check for repository
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database health check failed")?;

        Ok(())
    }

    /// Convert database row to WorkflowExecution model
    async fn row_to_execution(&self, row: sqlx::postgres::PgRow) -> Result<WorkflowExecution> {
        let status_value: i32 = row.try_get("status")?;
        let status = match status_value {
            0 => ExecutionStatus::Running,
            1 => ExecutionStatus::Completed,
            2 => ExecutionStatus::Failed,
            3 => ExecutionStatus::Cancelled,
            _ => ExecutionStatus::Running,
        };

        let input: serde_json::Value = row.try_get("input")?;
        let result: Option<serde_json::Value> = row.try_get("result")?;
        let metadata: serde_json::Value = row.try_get("metadata")?;

        Ok(WorkflowExecution {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            workflow_id: row.try_get("workflow_id")?,
            workflow_name: row.try_get("workflow_name")?,
            workflow_version: row.try_get("workflow_version")?,
            temporal_workflow_id: row.try_get("temporal_workflow_id")?,
            temporal_run_id: row.try_get("temporal_run_id")?,
            status,
            input: serde_json::from_value(input).unwrap_or_default(),
            result: result.and_then(|r| serde_json::from_value(r).ok()),
            started_by: row.try_get("started_by")?,
            started_at: row.try_get("started_at")?,
            completed_at: row.try_get("completed_at")?,
            error_message: row.try_get("error_message")?,
            metadata: serde_json::from_value(metadata).unwrap_or_default(),
            tags: row.try_get("tags")?,
            duration_ms: row.try_get("duration_ms")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::execution::ExecutionStatus;

    async fn setup_test_db() -> PgPool {
        // This would set up a test database
        // For now, return a mock or skip tests
        todo!("Setup test database")
    }

    #[tokio::test]
    #[ignore] // Ignore until test DB is set up
    async fn test_create_execution() {
        let pool = setup_test_db().await;
        let repo = ExecutionRepository::new(pool);
        let tenant_id = Uuid::new_v4();

        let request = CreateExecutionRequest {
            workflow_id: Uuid::new_v4(),
            workflow_name: "Test Workflow".to_string(),
            workflow_version: 1,
            temporal_workflow_id: "test-workflow-123".to_string(),
            temporal_run_id: "test-run-456".to_string(),
            input: serde_json::json!({"test": "input"}),
            started_by: Uuid::new_v4(),
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            tags: Some(vec!["test".to_string()]),
        };

        let execution = repo.create_execution(tenant_id, request).await.unwrap();
        assert_eq!(execution.workflow_name, "Test Workflow");
        assert_eq!(execution.status, ExecutionStatus::Running);
        assert_eq!(execution.tenant_id, tenant_id);
    }

    #[tokio::test]
    #[ignore]
    async fn test_complete_execution() {
        let pool = setup_test_db().await;
        let repo = ExecutionRepository::new(pool);
        let tenant_id = Uuid::new_v4();
        let execution_id = Uuid::new_v4();

        let result = ExecutionResult {
            success: true,
            output: Some(serde_json::json!({"result": "success"})),
            error: None,
        };

        let completed = repo.complete_execution(
            tenant_id,
            execution_id,
            ExecutionStatus::Completed,
            Some(result),
            None,
        ).await.unwrap();

        assert!(!completed); // Should be false for non-existent execution
    }

    #[tokio::test]
    #[ignore]
    async fn test_get_execution_metrics() {
        let pool = setup_test_db().await;
        let repo = ExecutionRepository::new(pool);
        let tenant_id = Uuid::new_v4();

        let start_time = Utc::now() - chrono::Duration::days(7);
        let end_time = Utc::now();

        let metrics = repo.get_execution_metrics(tenant_id, start_time, end_time).await.unwrap();
        assert_eq!(metrics.total_executions, 0); // No executions in test
        assert_eq!(metrics.period_start, start_time);
        assert_eq!(metrics.period_end, end_time);
    }
}
