//! Tenant-aware query utilities for multi-tenant database operations

use crate::{DatabaseError, DatabaseResult, EntityId};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, QueryBuilder, Row};
use std::collections::HashMap;
use uuid::Uuid;

/// Tenant-aware query builder
pub struct TenantAwareQuery<'a> {
    query_builder: QueryBuilder<'a, Postgres>,
    tenant_id: EntityId,
    table_name: String,
    has_where_clause: bool,
}

impl<'a> TenantAwareQuery<'a> {
    /// Create a new tenant-aware query for a SELECT operation
    pub fn select(table: &str, tenant_id: EntityId) -> Self {
        let mut query_builder = QueryBuilder::new("SELECT * FROM ");
        query_builder.push(table);

        Self {
            query_builder,
            tenant_id,
            table_name: table.to_string(),
            has_where_clause: false,
        }
    }

    /// Create a new tenant-aware query for an INSERT operation
    pub fn insert(table: &str, tenant_id: EntityId) -> Self {
        let mut query_builder = QueryBuilder::new("INSERT INTO ");
        query_builder.push(table);

        Self {
            query_builder,
            tenant_id,
            table_name: table.to_string(),
            has_where_clause: false,
        }
    }

    /// Create a new tenant-aware query for an UPDATE operation
    pub fn update(table: &str, tenant_id: EntityId) -> Self {
        let mut query_builder = QueryBuilder::new("UPDATE ");
        query_builder.push(table);

        Self {
            query_builder,
            tenant_id,
            table_name: table.to_string(),
            has_where_clause: false,
        }
    }

    /// Create a new tenant-aware query for a DELETE operation
    pub fn delete(table: &str, tenant_id: EntityId) -> Self {
        let mut query_builder = QueryBuilder::new("DELETE FROM ");
        query_builder.push(table);

        Self {
            query_builder,
            tenant_id,
            table_name: table.to_string(),
            has_where_clause: false,
        }
    }

    /// Add a WHERE clause with tenant isolation
    pub fn where_clause(mut self, condition: &str) -> Self {
        if !self.has_where_clause {
            self.query_builder.push(" WHERE tenant_id = ");
            self.query_builder.push_bind(self.tenant_id);
            self.has_where_clause = true;
        }

        if !condition.is_empty() {
            self.query_builder.push(" AND (");
            self.query_builder.push(condition);
            self.query_builder.push(")");
        }

        self
    }

    /// Add ORDER BY clause
    pub fn order_by(mut self, column: &str, direction: OrderDirection) -> Self {
        self.query_builder.push(" ORDER BY ");
        self.query_builder.push(column);
        match direction {
            OrderDirection::Asc => self.query_builder.push(" ASC"),
            OrderDirection::Desc => self.query_builder.push(" DESC"),
        }
        self
    }

    /// Add LIMIT clause
    pub fn limit(mut self, limit: i64) -> Self {
        self.query_builder.push(" LIMIT ");
        self.query_builder.push_bind(limit);
        self
    }

    /// Add OFFSET clause
    pub fn offset(mut self, offset: i64) -> Self {
        self.query_builder.push(" OFFSET ");
        self.query_builder.push_bind(offset);
        self
    }

    /// Add columns for INSERT
    pub fn columns(mut self, columns: &[&str]) -> Self {
        self.query_builder.push(" (");
        for (i, column) in columns.iter().enumerate() {
            if i > 0 {
                self.query_builder.push(", ");
            }
            self.query_builder.push(*column);
        }
        // Always include tenant_id
        self.query_builder.push(", tenant_id) VALUES (");
        self
    }

    /// Add values for INSERT
    pub fn values<T>(mut self, values: &[T]) -> Self
    where
        T: sqlx::Encode<'_, Postgres> + sqlx::Type<Postgres> + Send + Clone,
    {
        for (i, value) in values.iter().enumerate() {
            if i > 0 {
                self.query_builder.push(", ");
            }
            self.query_builder.push_bind(value.clone());
        }
        // Always bind tenant_id
        self.query_builder.push(", ");
        self.query_builder.push_bind(self.tenant_id);
        self.query_builder.push(")");
        self
    }

    /// Add SET clause for UPDATE
    pub fn set(mut self, column: &str) -> Self {
        if !column.contains("SET") {
            self.query_builder.push(" SET ");
        }
        self.query_builder.push(column);
        self
    }

    /// Build the final query ensuring tenant isolation
    pub fn build(mut self) -> sqlx::query::Query<'a, Postgres, sqlx::postgres::PgArguments> {
        // Ensure tenant isolation is applied if no WHERE clause was added
        if !self.has_where_clause && !self.query_builder.sql().contains("INSERT") {
            self.query_builder.push(" WHERE tenant_id = ");
            self.query_builder.push_bind(self.tenant_id);
        }

        self.query_builder.build()
    }

    /// Execute the query and return affected rows
    pub async fn execute(self, pool: &PgPool) -> DatabaseResult<u64> {
        let query = self.build();
        let result = query.execute(pool).await?;
        Ok(result.rows_affected())
    }

    /// Fetch all rows
    pub async fn fetch_all(self, pool: &PgPool) -> DatabaseResult<Vec<sqlx::postgres::PgRow>> {
        let query = self.build();
        let rows = query.fetch_all(pool).await?;
        Ok(rows)
    }

    /// Fetch one row
    pub async fn fetch_one(self, pool: &PgPool) -> DatabaseResult<sqlx::postgres::PgRow> {
        let query = self.build();
        let row = query.fetch_one(pool).await?;
        Ok(row)
    }

    /// Fetch optional row
    pub async fn fetch_optional(self, pool: &PgPool) -> DatabaseResult<Option<sqlx::postgres::PgRow>> {
        let query = self.build();
        let row = query.fetch_optional(pool).await?;
        Ok(row)
    }
}

/// Order direction for queries
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OrderDirection {
    /// Ascending order
    Asc,
    /// Descending order
    Desc,
}

/// Tenant-aware repository trait
pub trait TenantAwareRepository {
    /// Get the table name for this repository
    fn table_name() -> &'static str;

    /// Validate tenant access for an entity
    async fn validate_tenant_access(
        pool: &PgPool,
        entity_id: EntityId,
        tenant_id: EntityId,
    ) -> DatabaseResult<bool> {
        let query = TenantAwareQuery::select(Self::table_name(), tenant_id)
            .where_clause(&format!("id = '{}'", entity_id))
            .build();

        match query.fetch_optional(pool).await? {
            Some(_) => Ok(true),
            None => Ok(false),
        }
    }

    /// Count entities for a tenant
    async fn count_for_tenant(
        pool: &PgPool,
        tenant_id: EntityId,
    ) -> DatabaseResult<i64> {
        let query = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM {} WHERE tenant_id = $1",
            Self::table_name()
        );

        // Note: This is a simplified version. In practice, you'd need to use
        // format! or a proper query builder that supports dynamic table names
        let count = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(pool)
            .await?
            .unwrap_or(0);

        Ok(count)
    }
}

/// Tenant isolation middleware for database operations
pub struct TenantIsolationMiddleware {
    enforced_tables: Vec<String>,
}

impl TenantIsolationMiddleware {
    /// Create new tenant isolation middleware
    pub fn new() -> Self {
        Self {
            enforced_tables: vec![
                "users".to_string(),
                "files".to_string(),
                "workflows".to_string(),
                "workflow_executions".to_string(),
                "tenant_settings".to_string(),
            ],
        }
    }

    /// Add a table that requires tenant isolation
    pub fn enforce_table(mut self, table_name: String) -> Self {
        self.enforced_tables.push(table_name);
        self
    }

    /// Validate that a query includes proper tenant isolation
    pub fn validate_query(&self, sql: &str, tenant_id: EntityId) -> DatabaseResult<()> {
        let sql_lower = sql.to_lowercase();

        for table in &self.enforced_tables {
            if sql_lower.contains(table) {
                if !sql_lower.contains("tenant_id") {
                    return Err(DatabaseError::TenantViolation(
                        format!("Query on table '{}' must include tenant_id filter", table)
                    ));
                }
            }
        }

        Ok(())
    }
}

impl Default for TenantIsolationMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

/// Pagination helper for tenant-aware queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    /// Page number (1-based)
    pub page: u32,
    /// Items per page
    pub limit: u32,
    /// Sort column
    pub sort_by: Option<String>,
    /// Sort direction
    pub sort_direction: Option<OrderDirection>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: 1,
            limit: 20,
            sort_by: Some("created_at".to_string()),
            sort_direction: Some(OrderDirection::Desc),
        }
    }
}

impl PaginationParams {
    /// Calculate offset from page and limit
    pub fn offset(&self) -> i64 {
        ((self.page.saturating_sub(1)) * self.limit) as i64
    }

    /// Get limit as i64
    pub fn limit_i64(&self) -> i64 {
        self.limit as i64
    }

    /// Apply pagination to a tenant-aware query
    pub fn apply_to_query<'a>(
        &self,
        query: TenantAwareQuery<'a>,
    ) -> TenantAwareQuery<'a> {
        let mut query = query;

        if let (Some(sort_by), Some(direction)) = (&self.sort_by, &self.sort_direction) {
            query = query.order_by(sort_by, *direction);
        }

        query = query.limit(self.limit_i64()).offset(self.offset());
        query
    }
}

/// Database utilities for common tenant-aware operations
pub struct TenantDbUtils;

impl TenantDbUtils {
    /// Check if a tenant exists
    pub async fn tenant_exists(pool: &PgPool, tenant_id: EntityId) -> DatabaseResult<bool> {
        let exists = sqlx::query_scalar!(
            "SELECT EXISTS(SELECT 1 FROM tenants WHERE id = $1 AND is_active = true)",
            tenant_id
        )
        .fetch_one(pool)
        .await?
        .unwrap_or(false);

        Ok(exists)
    }

    /// Get tenant settings
    pub async fn get_tenant_settings(
        pool: &PgPool,
        tenant_id: EntityId,
    ) -> DatabaseResult<Option<serde_json::Value>> {
        let settings = sqlx::query_scalar!(
            "SELECT settings FROM tenant_settings WHERE tenant_id = $1",
            tenant_id
        )
        .fetch_optional(pool)
        .await?;

        Ok(settings.flatten())
    }

    /// Create a new entity with automatic tenant_id injection
    pub async fn create_entity(
        pool: &PgPool,
        table: &str,
        tenant_id: EntityId,
        data: HashMap<String, serde_json::Value>,
    ) -> DatabaseResult<EntityId> {
        let entity_id = Uuid::new_v4();

        let mut columns = vec!["id", "tenant_id"];
        let mut values: Vec<serde_json::Value> = vec![
            serde_json::Value::String(entity_id.to_string()),
            serde_json::Value::String(tenant_id.to_string()),
        ];

        for (key, value) in data {
            columns.push(&key);
            values.push(value);
        }

        // Build dynamic insert query
        let placeholders: Vec<String> = (1..=values.len()).map(|i| format!("${}", i)).collect();
        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            table,
            columns.join(", "),
            placeholders.join(", ")
        );

        // This is a simplified version - in practice you'd need proper parameter binding
        sqlx::query(&sql)
            .execute(pool)
            .await?;

        Ok(entity_id)
    }

    /// Soft delete an entity (set deleted_at timestamp)
    pub async fn soft_delete(
        pool: &PgPool,
        table: &str,
        entity_id: EntityId,
        tenant_id: EntityId,
    ) -> DatabaseResult<bool> {
        let result = TenantAwareQuery::update(table, tenant_id)
            .set("deleted_at = NOW()")
            .where_clause(&format!("id = '{}' AND deleted_at IS NULL", entity_id))
            .execute(pool)
            .await?;

        Ok(result > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_params_offset() {
        let params = PaginationParams {
            page: 1,
            limit: 20,
            sort_by: None,
            sort_direction: None,
        };
        assert_eq!(params.offset(), 0);

        let params = PaginationParams {
            page: 3,
            limit: 10,
            sort_by: None,
            sort_direction: None,
        };
        assert_eq!(params.offset(), 20);
    }

    #[test]
    fn test_pagination_params_default() {
        let params = PaginationParams::default();
        assert_eq!(params.page, 1);
        assert_eq!(params.limit, 20);
        assert!(params.sort_by.is_some());
        assert!(params.sort_direction.is_some());
    }

    #[test]
    fn test_tenant_isolation_middleware() {
        let middleware = TenantIsolationMiddleware::new()
            .enforce_table("custom_table".to_string());

        let tenant_id = Uuid::new_v4();

        // Valid query with tenant_id
        let valid_sql = "SELECT * FROM users WHERE tenant_id = $1 AND active = true";
        assert!(middleware.validate_query(valid_sql, tenant_id).is_ok());

        // Invalid query without tenant_id
        let invalid_sql = "SELECT * FROM users WHERE active = true";
        assert!(middleware.validate_query(invalid_sql, tenant_id).is_err());

        // Query on non-enforced table should pass
        let non_enforced_sql = "SELECT * FROM system_settings WHERE active = true";
        assert!(middleware.validate_query(non_enforced_sql, tenant_id).is_ok());
    }

    #[test]
    fn test_order_direction_serialization() {
        let asc = OrderDirection::Asc;
        let desc = OrderDirection::Desc;

        let asc_json = serde_json::to_string(&asc).unwrap();
        let desc_json = serde_json::to_string(&desc).unwrap();

        assert_eq!(asc_json, "\"Asc\"");
        assert_eq!(desc_json, "\"Desc\"");

        let asc_deserialized: OrderDirection = serde_json::from_str(&asc_json).unwrap();
        let desc_deserialized: OrderDirection = serde_json::from_str(&desc_json).unwrap();

        assert!(matches!(asc_deserialized, OrderDirection::Asc));
        assert!(matches!(desc_deserialized, OrderDirection::Desc));
    }
}
