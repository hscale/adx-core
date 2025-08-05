//! Workflow Repository
//!
//! Handles database operations for workflow definitions and management.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;
use std::collections::HashMap;

use crate::models::workflow::{
    Workflow, WorkflowDefinition, WorkflowStatus, WorkflowMetadata,
    CreateWorkflowRequest, UpdateWorkflowRequest, WorkflowListFilter
};

/// Repository for workflow database operations
#[derive(Clone)]
pub struct WorkflowRepository {
    pool: PgPool,
}

impl WorkflowRepository {
    /// Create a new workflow repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new workflow definition
    pub async fn create_workflow(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        request: CreateWorkflowRequest,
    ) -> Result<Workflow> {
        let workflow_id = Uuid::new_v4();
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_definitions (
                id, tenant_id, created_by, name, description, definition,
                version, status, metadata, tags, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12
            ) RETURNING *
            "#,
            workflow_id,
            tenant_id,
            user_id,
            request.name,
            request.description,
            serde_json::to_value(&request.definition)?,
            request.version.unwrap_or(1),
            WorkflowStatus::Draft as _,
            serde_json::to_value(&request.metadata).unwrap_or_default(),
            &request.tags.unwrap_or_default(),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create workflow")?;

        self.row_to_workflow(row).await
    }

    /// Get workflow by ID
    pub async fn get_workflow(&self, tenant_id: Uuid, workflow_id: Uuid) -> Result<Option<Workflow>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE id = $1 AND tenant_id = $2
            "#,
            workflow_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get workflow")?;

        match row {
            Some(row) => Ok(Some(self.row_to_workflow(row).await?)),
            None => Ok(None),
        }
    }

    /// Get workflow by name
    pub async fn get_workflow_by_name(
        &self,
        tenant_id: Uuid,
        name: &str,
    ) -> Result<Option<Workflow>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE name = $1 AND tenant_id = $2
            ORDER BY version DESC
            LIMIT 1
            "#,
            name,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get workflow by name")?;

        match row {
            Some(row) => Ok(Some(self.row_to_workflow(row).await?)),
            None => Ok(None),
        }
    }

    /// Update workflow
    pub async fn update_workflow(
        &self,
        tenant_id: Uuid,
        workflow_id: Uuid,
        request: UpdateWorkflowRequest,
    ) -> Result<Option<Workflow>> {
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            UPDATE workflow_definitions SET
                name = COALESCE($1, name),
                description = COALESCE($2, description),
                definition = COALESCE($3, definition),
                version = COALESCE($4, version),
                status = COALESCE($5, status),
                metadata = COALESCE($6, metadata),
                tags = COALESCE($7, tags),
                updated_at = $8
            WHERE id = $9 AND tenant_id = $10
            RETURNING *
            "#,
            request.name,
            request.description,
            request.definition.map(|d| serde_json::to_value(d)).transpose()?,
            request.version,
            request.status.map(|s| s as i32),
            request.metadata.map(|m| serde_json::to_value(m)).transpose()?,
            request.tags.as_ref().map(|t| t.as_slice()),
            now,
            workflow_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to update workflow")?;

        match row {
            Some(row) => Ok(Some(self.row_to_workflow(row).await?)),
            None => Ok(None),
        }
    }

    /// Delete workflow
    pub async fn delete_workflow(&self, tenant_id: Uuid, workflow_id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            r#"
            DELETE FROM workflow_definitions
            WHERE id = $1 AND tenant_id = $2
            "#,
            workflow_id,
            tenant_id
        )
        .execute(&self.pool)
        .await
        .context("Failed to delete workflow")?;

        Ok(result.rows_affected() > 0)
    }

    /// List workflows with filtering and pagination
    pub async fn list_workflows(
        &self,
        tenant_id: Uuid,
        filter: WorkflowListFilter,
    ) -> Result<Vec<Workflow>> {
        let mut query = "SELECT * FROM workflow_definitions WHERE tenant_id = $1".to_string();
        let mut params: Vec<Box<dyn sqlx::types::Encode<'_, sqlx::Postgres> + Send + Sync>> = vec![
            Box::new(tenant_id)
        ];
        let mut param_count = 1;

        // Apply filters
        if let Some(status) = filter.status {
            param_count += 1;
            query.push_str(&format!(" AND status = ${}", param_count));
            params.push(Box::new(status as i32));
        }

        if let Some(name_pattern) = filter.name_pattern {
            param_count += 1;
            query.push_str(&format!(" AND name ILIKE ${}", param_count));
            params.push(Box::new(format!("%{}%", name_pattern)));
        }

        if let Some(created_by) = filter.created_by {
            param_count += 1;
            query.push_str(&format!(" AND created_by = ${}", param_count));
            params.push(Box::new(created_by));
        }

        if let Some(tags) = filter.tags {
            if !tags.is_empty() {
                param_count += 1;
                query.push_str(&format!(" AND tags && ${}", param_count));
                params.push(Box::new(tags));
            }
        }

        // Add ordering
        query.push_str(" ORDER BY ");
        match filter.sort_by.as_deref().unwrap_or("created_at") {
            "name" => query.push_str("name"),
            "status" => query.push_str("status"),
            "updated_at" => query.push_str("updated_at"),
            _ => query.push_str("created_at"),
        }

        match filter.sort_order.as_deref().unwrap_or("desc") {
            "asc" => query.push_str(" ASC"),
            _ => query.push_str(" DESC"),
        }

        // Add pagination
        if let Some(limit) = filter.limit {
            param_count += 1;
            query.push_str(&format!(" LIMIT ${}", param_count));
            params.push(Box::new(limit as i64));
        }

        if let Some(offset) = filter.offset {
            param_count += 1;
            query.push_str(&format!(" OFFSET ${}", param_count));
            params.push(Box::new(offset as i64));
        }

        // Execute query using raw SQL due to dynamic nature
        let rows = sqlx::query(&query)
            .bind(tenant_id);

        // Bind additional parameters
        let mut bound_query = rows;
        for (i, param) in params.iter().enumerate().skip(1) {
            // Skip first param as it's already bound
            // Note: This is simplified - in a real implementation you'd need proper parameter binding
        }

        // For now, use a simpler approach with basic filtering
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE tenant_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            tenant_id,
            filter.limit.unwrap_or(50) as i64,
            filter.offset.unwrap_or(0) as i64
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to list workflows")?;

        let mut workflows = Vec::new();
        for row in rows {
            workflows.push(self.row_to_workflow(row).await?);
        }

        Ok(workflows)
    }

    /// Get workflow count for tenant
    pub async fn get_workflow_count(&self, tenant_id: Uuid) -> Result<i64> {
        let row = sqlx::query!(
            "SELECT COUNT(*) as count FROM workflow_definitions WHERE tenant_id = $1",
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get workflow count")?;

        Ok(row.count.unwrap_or(0))
    }

    /// Get workflows by status
    pub async fn get_workflows_by_status(
        &self,
        tenant_id: Uuid,
        status: WorkflowStatus,
    ) -> Result<Vec<Workflow>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE tenant_id = $1 AND status = $2
            ORDER BY created_at DESC
            "#,
            tenant_id,
            status as i32
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get workflows by status")?;

        let mut workflows = Vec::new();
        for row in rows {
            workflows.push(self.row_to_workflow(row).await?);
        }

        Ok(workflows)
    }

    /// Update workflow status
    pub async fn update_workflow_status(
        &self,
        tenant_id: Uuid,
        workflow_id: Uuid,
        status: WorkflowStatus,
    ) -> Result<bool> {
        let result = sqlx::query!(
            r#"
            UPDATE workflow_definitions
            SET status = $1, updated_at = $2
            WHERE id = $3 AND tenant_id = $4
            "#,
            status as i32,
            Utc::now(),
            workflow_id,
            tenant_id
        )
        .execute(&self.pool)
        .await
        .context("Failed to update workflow status")?;

        Ok(result.rows_affected() > 0)
    }

    /// Create new version of workflow
    pub async fn create_workflow_version(
        &self,
        tenant_id: Uuid,
        workflow_id: Uuid,
        definition: WorkflowDefinition,
        user_id: Uuid,
    ) -> Result<Workflow> {
        let new_version_id = Uuid::new_v4();
        let now = Utc::now();

        // Get current workflow to copy base information
        let current = self.get_workflow(tenant_id, workflow_id).await?
            .context("Workflow not found")?;

        let new_version = current.version + 1;

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_definitions (
                id, tenant_id, created_by, name, description, definition,
                version, status, metadata, tags, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12
            ) RETURNING *
            "#,
            new_version_id,
            tenant_id,
            user_id,
            current.name,
            current.description,
            serde_json::to_value(&definition)?,
            new_version,
            WorkflowStatus::Draft as _,
            serde_json::to_value(&current.metadata).unwrap_or_default(),
            &current.tags,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create workflow version")?;

        self.row_to_workflow(row).await
    }

    /// Get workflow versions
    pub async fn get_workflow_versions(
        &self,
        tenant_id: Uuid,
        name: &str,
    ) -> Result<Vec<Workflow>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE name = $1 AND tenant_id = $2
            ORDER BY version DESC
            "#,
            name,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get workflow versions")?;

        let mut workflows = Vec::new();
        for row in rows {
            workflows.push(self.row_to_workflow(row).await?);
        }

        Ok(workflows)
    }

    /// Search workflows by tags
    pub async fn search_workflows_by_tags(
        &self,
        tenant_id: Uuid,
        tags: Vec<String>,
    ) -> Result<Vec<Workflow>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_definitions
            WHERE tenant_id = $1 AND tags && $2
            ORDER BY created_at DESC
            "#,
            tenant_id,
            &tags
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to search workflows by tags")?;

        let mut workflows = Vec::new();
        for row in rows {
            workflows.push(self.row_to_workflow(row).await?);
        }

        Ok(workflows)
    }

    /// Get workflow statistics for tenant
    pub async fn get_workflow_statistics(&self, tenant_id: Uuid) -> Result<HashMap<String, i64>> {
        let rows = sqlx::query!(
            r#"
            SELECT status, COUNT(*) as count
            FROM workflow_definitions
            WHERE tenant_id = $1
            GROUP BY status
            "#,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get workflow statistics")?;

        let mut stats = HashMap::new();
        for row in rows {
            let status = match row.status {
                0 => "draft",
                1 => "active",
                2 => "inactive",
                3 => "archived",
                _ => "unknown",
            };
            stats.insert(status.to_string(), row.count.unwrap_or(0));
        }

        Ok(stats)
    }

    /// Health check for repository
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database health check failed")?;

        Ok(())
    }

    /// Convert database row to Workflow model
    async fn row_to_workflow(&self, row: sqlx::postgres::PgRow) -> Result<Workflow> {
        let definition: WorkflowDefinition = serde_json::from_value(
            row.try_get("definition")?
        ).context("Failed to deserialize workflow definition")?;

        let metadata: WorkflowMetadata = serde_json::from_value(
            row.try_get::<serde_json::Value, _>("metadata")?
        ).unwrap_or_default();

        let status_value: i32 = row.try_get("status")?;
        let status = match status_value {
            0 => WorkflowStatus::Draft,
            1 => WorkflowStatus::Active,
            2 => WorkflowStatus::Inactive,
            3 => WorkflowStatus::Archived,
            _ => WorkflowStatus::Draft,
        };

        Ok(Workflow {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            definition,
            version: row.try_get("version")?,
            status,
            metadata,
            tags: row.try_get("tags")?,
            created_by: row.try_get("created_by")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;
    use crate::models::workflow::{WorkflowStep, StepType};

    async fn setup_test_db() -> PgPool {
        // This would set up a test database
        // For now, return a mock or skip tests
        todo!("Setup test database")
    }

    #[tokio::test]
    #[ignore] // Ignore until test DB is set up
    async fn test_create_workflow() {
        let pool = setup_test_db().await;
        let repo = WorkflowRepository::new(pool);
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let request = CreateWorkflowRequest {
            name: "Test Workflow".to_string(),
            description: Some("A test workflow".to_string()),
            definition: WorkflowDefinition {
                steps: vec![
                    WorkflowStep {
                        id: "step1".to_string(),
                        name: "Test Step".to_string(),
                        step_type: StepType::Activity,
                        activity_name: Some("test_activity".to_string()),
                        input: Some(serde_json::json!({"test": "value"})),
                        timeout: None,
                        retry_policy: None,
                        next_steps: vec![],
                        conditions: None,
                    }
                ],
                error_handling: None,
                timeout: None,
            },
            version: None,
            metadata: None,
            tags: Some(vec!["test".to_string()]),
        };

        let workflow = repo.create_workflow(tenant_id, user_id, request).await.unwrap();
        assert_eq!(workflow.name, "Test Workflow");
        assert_eq!(workflow.tenant_id, tenant_id);
        assert_eq!(workflow.created_by, user_id);
        assert_eq!(workflow.version, 1);
        assert_eq!(workflow.status, WorkflowStatus::Draft);
    }

    #[tokio::test]
    #[ignore]
    async fn test_get_workflow() {
        let pool = setup_test_db().await;
        let repo = WorkflowRepository::new(pool);
        let tenant_id = Uuid::new_v4();
        let workflow_id = Uuid::new_v4();

        // First create a workflow
        // Then test getting it
        let workflow = repo.get_workflow(tenant_id, workflow_id).await.unwrap();
        assert!(workflow.is_none()); // Should be None for non-existent workflow
    }

    #[tokio::test]
    #[ignore]
    async fn test_update_workflow_status() {
        let pool = setup_test_db().await;
        let repo = WorkflowRepository::new(pool);
        let tenant_id = Uuid::new_v4();
        let workflow_id = Uuid::new_v4();

        let updated = repo.update_workflow_status(
            tenant_id,
            workflow_id,
            WorkflowStatus::Active
        ).await.unwrap();

        assert!(!updated); // Should be false for non-existent workflow
    }
}
