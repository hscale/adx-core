//! Template Repository
//!
//! Handles database operations for workflow template storage and management.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;
use std::collections::HashMap;

use crate::models::template::{
    WorkflowTemplate, TemplateCategory, TemplateStatus, TemplateMetadata,
    CreateTemplateRequest, UpdateTemplateRequest, TemplateListFilter,
    TemplateVariable, TemplateValidation
};

/// Repository for workflow template database operations
#[derive(Clone)]
pub struct TemplateRepository {
    pool: PgPool,
}

impl TemplateRepository {
    /// Create a new template repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new workflow template
    pub async fn create_template(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        request: CreateTemplateRequest,
    ) -> Result<WorkflowTemplate> {
        let template_id = Uuid::new_v4();
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_templates (
                id, tenant_id, created_by, name, description, category,
                template_definition, variables, validation_rules, version,
                status, metadata, tags, is_public, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16
            ) RETURNING *
            "#,
            template_id,
            tenant_id,
            user_id,
            request.name,
            request.description,
            request.category.to_string(),
            serde_json::to_value(&request.template_definition)?,
            serde_json::to_value(&request.variables).unwrap_or_default(),
            serde_json::to_value(&request.validation_rules).unwrap_or_default(),
            request.version.unwrap_or(1),
            TemplateStatus::Draft as i32,
            serde_json::to_value(&request.metadata).unwrap_or_default(),
            &request.tags.unwrap_or_default(),
            request.is_public.unwrap_or(false),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create workflow template")?;

        self.row_to_template(row).await
    }

    /// Get template by ID
    pub async fn get_template(&self, tenant_id: Uuid, template_id: Uuid) -> Result<Option<WorkflowTemplate>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_templates
            WHERE id = $1 AND (tenant_id = $2 OR is_public = true)
            "#,
            template_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get template")?;

        match row {
            Some(row) => Ok(Some(self.row_to_template(row).await?)),
            None => Ok(None),
        }
    }

    /// Get template by name
    pub async fn get_template_by_name(
        &self,
        tenant_id: Uuid,
        name: &str,
    ) -> Result<Option<WorkflowTemplate>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM workflow_templates
            WHERE name = $1 AND (tenant_id = $2 OR is_public = true)
            ORDER BY version DESC
            LIMIT 1
            "#,
            name,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get template by name")?;

        match row {
            Some(row) => Ok(Some(self.row_to_template(row).await?)),
            None => Ok(None),
        }
    }

    /// Update template
    pub async fn update_template(
        &self,
        tenant_id: Uuid,
        template_id: Uuid,
        request: UpdateTemplateRequest,
    ) -> Result<Option<WorkflowTemplate>> {
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            UPDATE workflow_templates SET
                name = COALESCE($1, name),
                description = COALESCE($2, description),
                category = COALESCE($3, category),
                template_definition = COALESCE($4, template_definition),
                variables = COALESCE($5, variables),
                validation_rules = COALESCE($6, validation_rules),
                version = COALESCE($7, version),
                status = COALESCE($8, status),
                metadata = COALESCE($9, metadata),
                tags = COALESCE($10, tags),
                is_public = COALESCE($11, is_public),
                updated_at = $12
            WHERE id = $13 AND tenant_id = $14
            RETURNING *
            "#,
            request.name,
            request.description,
            request.category.map(|c| c.to_string()),
            request.template_definition.map(|d| serde_json::to_value(d)).transpose()?,
            request.variables.map(|v| serde_json::to_value(v)).transpose()?,
            request.validation_rules.map(|r| serde_json::to_value(r)).transpose()?,
            request.version,
            request.status.map(|s| s as i32),
            request.metadata.map(|m| serde_json::to_value(m)).transpose()?,
            request.tags.as_ref().map(|t| t.as_slice()),
            request.is_public,
            now,
            template_id,
            tenant_id
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to update template")?;

        match row {
            Some(row) => Ok(Some(self.row_to_template(row).await?)),
            None => Ok(None),
        }
    }

    /// Delete template
    pub async fn delete_template(&self, tenant_id: Uuid, template_id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            r#"
            DELETE FROM workflow_templates
            WHERE id = $1 AND tenant_id = $2
            "#,
            template_id,
            tenant_id
        )
        .execute(&self.pool)
        .await
        .context("Failed to delete template")?;

        Ok(result.rows_affected() > 0)
    }

    /// List templates with filtering and pagination
    pub async fn list_templates(
        &self,
        tenant_id: Uuid,
        filter: TemplateListFilter,
    ) -> Result<Vec<WorkflowTemplate>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            "SELECT * FROM workflow_templates WHERE (tenant_id = "
        );
        query_builder.push_bind(tenant_id);
        query_builder.push(" OR is_public = true)");

        // Apply filters
        if let Some(category) = filter.category {
            query_builder.push(" AND category = ");
            query_builder.push_bind(category.to_string());
        }

        if let Some(status) = filter.status {
            query_builder.push(" AND status = ");
            query_builder.push_bind(status as i32);
        }

        if let Some(name_pattern) = filter.name_pattern {
            query_builder.push(" AND name ILIKE ");
            query_builder.push_bind(format!("%{}%", name_pattern));
        }

        if let Some(created_by) = filter.created_by {
            query_builder.push(" AND created_by = ");
            query_builder.push_bind(created_by);
        }

        if let Some(tags) = filter.tags {
            if !tags.is_empty() {
                query_builder.push(" AND tags && ");
                query_builder.push_bind(tags);
            }
        }

        if let Some(is_public) = filter.is_public {
            query_builder.push(" AND is_public = ");
            query_builder.push_bind(is_public);
        }

        // Add ordering
        query_builder.push(" ORDER BY ");
        match filter.sort_by.as_deref().unwrap_or("created_at") {
            "name" => query_builder.push("name"),
            "category" => query_builder.push("category"),
            "status" => query_builder.push("status"),
            "updated_at" => query_builder.push("updated_at"),
            _ => query_builder.push("created_at"),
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
            .context("Failed to list templates")?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(self.row_to_template(row).await?);
        }

        Ok(templates)
    }

    /// Get template count for tenant
    pub async fn get_template_count(&self, tenant_id: Uuid) -> Result<i64> {
        let row = sqlx::query!(
            r#"
            SELECT COUNT(*) as count FROM workflow_templates
            WHERE tenant_id = $1 OR is_public = true
            "#,
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get template count")?;

        Ok(row.count.unwrap_or(0))
    }

    /// Get templates by category
    pub async fn get_templates_by_category(
        &self,
        tenant_id: Uuid,
        category: TemplateCategory,
    ) -> Result<Vec<WorkflowTemplate>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_templates
            WHERE (tenant_id = $1 OR is_public = true) AND category = $2
            ORDER BY created_at DESC
            "#,
            tenant_id,
            category.to_string()
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get templates by category")?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(self.row_to_template(row).await?);
        }

        Ok(templates)
    }

    /// Update template status
    pub async fn update_template_status(
        &self,
        tenant_id: Uuid,
        template_id: Uuid,
        status: TemplateStatus,
    ) -> Result<bool> {
        let result = sqlx::query!(
            r#"
            UPDATE workflow_templates
            SET status = $1, updated_at = $2
            WHERE id = $3 AND tenant_id = $4
            "#,
            status as i32,
            Utc::now(),
            template_id,
            tenant_id
        )
        .execute(&self.pool)
        .await
        .context("Failed to update template status")?;

        Ok(result.rows_affected() > 0)
    }

    /// Create new version of template
    pub async fn create_template_version(
        &self,
        tenant_id: Uuid,
        template_id: Uuid,
        template_definition: serde_json::Value,
        user_id: Uuid,
    ) -> Result<WorkflowTemplate> {
        let new_version_id = Uuid::new_v4();
        let now = Utc::now();

        // Get current template to copy base information
        let current = self.get_template(tenant_id, template_id).await?
            .context("Template not found")?;

        let new_version = current.version + 1;

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_templates (
                id, tenant_id, created_by, name, description, category,
                template_definition, variables, validation_rules, version,
                status, metadata, tags, is_public, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16
            ) RETURNING *
            "#,
            new_version_id,
            tenant_id,
            user_id,
            current.name,
            current.description,
            current.category.to_string(),
            serde_json::to_value(&template_definition)?,
            serde_json::to_value(&current.variables).unwrap_or_default(),
            serde_json::to_value(&current.validation_rules).unwrap_or_default(),
            new_version,
            TemplateStatus::Draft as i32,
            serde_json::to_value(&current.metadata).unwrap_or_default(),
            &current.tags,
            current.is_public,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create template version")?;

        self.row_to_template(row).await
    }

    /// Get template versions
    pub async fn get_template_versions(
        &self,
        tenant_id: Uuid,
        name: &str,
    ) -> Result<Vec<WorkflowTemplate>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_templates
            WHERE name = $1 AND (tenant_id = $2 OR is_public = true)
            ORDER BY version DESC
            "#,
            name,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get template versions")?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(self.row_to_template(row).await?);
        }

        Ok(templates)
    }

    /// Search templates by tags
    pub async fn search_templates_by_tags(
        &self,
        tenant_id: Uuid,
        tags: Vec<String>,
    ) -> Result<Vec<WorkflowTemplate>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM workflow_templates
            WHERE (tenant_id = $1 OR is_public = true) AND tags && $2
            ORDER BY created_at DESC
            "#,
            tenant_id,
            &tags
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to search templates by tags")?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(self.row_to_template(row).await?);
        }

        Ok(templates)
    }

    /// Get popular templates (most used)
    pub async fn get_popular_templates(
        &self,
        tenant_id: Uuid,
        limit: Option<u32>,
    ) -> Result<Vec<WorkflowTemplate>> {
        let rows = sqlx::query!(
            r#"
            SELECT wt.*, COUNT(we.id) as usage_count
            FROM workflow_templates wt
            LEFT JOIN workflow_executions we ON wt.name = we.workflow_name
            WHERE (wt.tenant_id = $1 OR wt.is_public = true)
            AND wt.status = $2
            GROUP BY wt.id
            ORDER BY usage_count DESC, wt.created_at DESC
            LIMIT $3
            "#,
            tenant_id,
            TemplateStatus::Published as i32,
            limit.unwrap_or(10) as i64
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get popular templates")?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(self.row_to_template(row).await?);
        }

        Ok(templates)
    }

    /// Get template statistics by category
    pub async fn get_template_statistics(&self, tenant_id: Uuid) -> Result<HashMap<String, i64>> {
        let rows = sqlx::query!(
            r#"
            SELECT category, COUNT(*) as count
            FROM workflow_templates
            WHERE tenant_id = $1 OR is_public = true
            GROUP BY category
            "#,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get template statistics")?;

        let mut stats = HashMap::new();
        for row in rows {
            stats.insert(row.category, row.count.unwrap_or(0));
        }

        Ok(stats)
    }

    /// Validate template variables against definition
    pub async fn validate_template_variables(
        &self,
        template_id: Uuid,
        variables: &HashMap<String, serde_json::Value>,
    ) -> Result<Vec<String>> {
        let template = self.get_template(Uuid::nil(), template_id).await?
            .context("Template not found")?;

        let mut validation_errors = Vec::new();

        // Check required variables
        for template_var in &template.variables {
            if template_var.required && !variables.contains_key(&template_var.name) {
                validation_errors.push(format!("Required variable '{}' is missing", template_var.name));
            }

            // Validate variable types and constraints
            if let Some(value) = variables.get(&template_var.name) {
                if let Err(error) = self.validate_variable_value(template_var, value) {
                    validation_errors.push(error);
                }
            }
        }

        // Check for unexpected variables
        for var_name in variables.keys() {
            if !template.variables.iter().any(|v| &v.name == var_name) {
                validation_errors.push(format!("Unknown variable '{}'", var_name));
            }
        }

        Ok(validation_errors)
    }

    /// Health check for repository
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database health check failed")?;

        Ok(())
    }

    /// Validate individual variable value
    fn validate_variable_value(
        &self,
        template_var: &TemplateVariable,
        value: &serde_json::Value,
    ) -> Result<(), String> {
        // Type validation
        match template_var.variable_type.as_str() {
            "string" => {
                if !value.is_string() {
                    return Err(format!("Variable '{}' must be a string", template_var.name));
                }
            }
            "number" => {
                if !value.is_number() {
                    return Err(format!("Variable '{}' must be a number", template_var.name));
                }
            }
            "boolean" => {
                if !value.is_boolean() {
                    return Err(format!("Variable '{}' must be a boolean", template_var.name));
                }
            }
            "array" => {
                if !value.is_array() {
                    return Err(format!("Variable '{}' must be an array", template_var.name));
                }
            }
            "object" => {
                if !value.is_object() {
                    return Err(format!("Variable '{}' must be an object", template_var.name));
                }
            }
            _ => {}
        }

        // Additional validation rules
        if let Some(validation) = &template_var.validation {
            if let Some(min_length) = validation.min_length {
                if let Some(str_val) = value.as_str() {
                    if str_val.len() < min_length {
                        return Err(format!(
                            "Variable '{}' must be at least {} characters long",
                            template_var.name, min_length
                        ));
                    }
                }
            }

            if let Some(max_length) = validation.max_length {
                if let Some(str_val) = value.as_str() {
                    if str_val.len() > max_length {
                        return Err(format!(
                            "Variable '{}' must be at most {} characters long",
                            template_var.name, max_length
                        ));
                    }
                }
            }

            if let Some(pattern) = &validation.pattern {
                if let Some(str_val) = value.as_str() {
                    let regex = regex::Regex::new(pattern).map_err(|_| {
                        format!("Invalid regex pattern for variable '{}'", template_var.name)
                    })?;
                    if !regex.is_match(str_val) {
                        return Err(format!(
                            "Variable '{}' does not match required pattern",
                            template_var.name
                        ));
                    }
                }
            }

            if let Some(allowed_values) = &validation.allowed_values {
                if !allowed_values.contains(value) {
                    return Err(format!(
                        "Variable '{}' must be one of the allowed values",
                        template_var.name
                    ));
                }
            }
        }

        Ok(())
    }

    /// Convert database row to WorkflowTemplate model
    async fn row_to_template(&self, row: sqlx::postgres::PgRow) -> Result<WorkflowTemplate> {
        let template_definition: serde_json::Value = row.try_get("template_definition")?;
        let variables: Vec<TemplateVariable> = serde_json::from_value(
            row.try_get::<serde_json::Value, _>("variables")?
        ).unwrap_or_default();
        let validation_rules: Vec<TemplateValidation> = serde_json::from_value(
            row.try_get::<serde_json::Value, _>("validation_rules")?
        ).unwrap_or_default();
        let metadata: TemplateMetadata = serde_json::from_value(
            row.try_get::<serde_json::Value, _>("metadata")?
        ).unwrap_or_default();

        let category_str: String = row.try_get("category")?;
        let category = TemplateCategory::from_string(&category_str)
            .unwrap_or(TemplateCategory::General);

        let status_value: i32 = row.try_get("status")?;
        let status = match status_value {
            0 => TemplateStatus::Draft,
            1 => TemplateStatus::Published,
            2 => TemplateStatus::Archived,
            _ => TemplateStatus::Draft,
        };

        Ok(WorkflowTemplate {
            id: row.try_get("id")?,
            tenant_id: row.try_get("tenant_id")?,
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            category,
            template_definition,
            variables,
            validation_rules,
            version: row.try_get("version")?,
            status,
            metadata,
            tags: row.try_get("tags")?,
            is_public: row.try_get("is_public")?,
            created_by: row.try_get("created_by")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::template::{TemplateCategory, TemplateStatus};

    async fn setup_test_db() -> PgPool {
        // This would set up a test database
        // For now, return a mock or skip tests
        todo!("Setup test database")
    }

    #[tokio::test]
    #[ignore] // Ignore until test DB is set up
    async fn test_create_template() {
        let pool = setup_test_db().await;
        let repo = TemplateRepository::new(pool);
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let request = CreateTemplateRequest {
            name: "Test Template".to_string(),
            description: Some("A test template".to_string()),
            category: TemplateCategory::UserManagement,
            template_definition: serde_json::json!({
                "steps": [
                    {
                        "id": "step1",
                        "name": "Test Step",
                        "type": "activity",
                        "activity_name": "test_activity"
                    }
                ]
            }),
            variables: Some(vec![
                TemplateVariable {
                    name: "user_name".to_string(),
                    description: Some("User name".to_string()),
                    variable_type: "string".to_string(),
                    required: true,
                    default_value: None,
                    validation: None,
                }
            ]),
            validation_rules: None,
            version: None,
            metadata: None,
            tags: Some(vec!["test".to_string()]),
            is_public: Some(false),
        };

        let template = repo.create_template(tenant_id, user_id, request).await.unwrap();
        assert_eq!(template.name, "Test Template");
        assert_eq!(template.tenant_id, tenant_id);
        assert_eq!(template.created_by, user_id);
        assert_eq!(template.version, 1);
        assert_eq!(template.status, TemplateStatus::Draft);
        assert_eq!(template.category, TemplateCategory::UserManagement);
    }

    #[tokio::test]
    #[ignore]
    async fn test_validate_template_variables() {
        let pool = setup_test_db().await;
        let repo = TemplateRepository::new(pool);
        let template_id = Uuid::new_v4();

        let mut variables = HashMap::new();
        variables.insert("user_name".to_string(), serde_json::Value::String("test".to_string()));
        variables.insert("age".to_string(), serde_json::Value::Number(serde_json::Number::from(25)));

        let errors = repo.validate_template_variables(template_id, &variables).await.unwrap();
        // This would validate based on actual template in database
        assert!(errors.is_empty());
    }
}
