// ADX CORE - Permission repository for authentication service
// File: backend/services/auth-service/src/repositories/permission_repository.rs

use crate::models::{Permission, PermissionStatus, CreatePermissionRequest, UpdatePermissionRequest};
use crate::repositories::{BaseRepository, PermissionRepository};
use crate::errors::{AuthResult, AuthError, map_db_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::sync::Arc;
use uuid::Uuid;
use log::{info, warn, error};

/// PostgreSQL implementation of permission repository
pub struct PostgresPermissionRepository {
    db: Arc<PgPool>,
}

impl PostgresPermissionRepository {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }

    /// Helper function to build permission search conditions
    fn build_search_conditions(
        name_filter: &Option<String>,
        resource_type: &Option<String>,
        status: &Option<PermissionStatus>,
        include_system: bool,
    ) -> (String, Vec<String>) {
        let mut conditions = Vec::new();
        let mut params = Vec::new();
        let mut param_counter = 2; // Start at 2 since tenant_id is $1

        // Base condition for tenant isolation
        conditions.push("tenant_id = $1".to_string());

        if let Some(name) = name_filter {
            conditions.push(format!("name ILIKE ${}", param_counter));
            params.push(format!("%{}%", name));
            param_counter += 1;
        }

        if let Some(resource) = resource_type {
            conditions.push(format!("resource_type = ${}", param_counter));
            params.push(resource.clone());
            param_counter += 1;
        }

        if let Some(perm_status) = status {
            conditions.push(format!("status = ${}", param_counter));
            params.push(format!("{:?}", perm_status));
            param_counter += 1;
        }

        if !include_system {
            conditions.push("is_system = false".to_string());
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        (where_clause, params)
    }
}

#[async_trait]
impl BaseRepository for PostgresPermissionRepository {
    fn get_db(&self) -> &PgPool {
        &self.db
    }

    async fn with_transaction<F, R>(&self, f: F) -> AuthResult<R>
    where
        F: for<'c> FnOnce(&'c mut sqlx::Transaction<'c, sqlx::Postgres>) ->
            std::pin::Pin<Box<dyn std::future::Future<Output = AuthResult<R>> + Send + 'c>> + Send,
        R: Send,
    {
        let mut tx = self.db.begin().await.map_err(map_db_error)?;
        let result = f(&mut tx).await;
        match result {
            Ok(value) => {
                tx.commit().await.map_err(map_db_error)?;
                Ok(value)
            }
            Err(e) => {
                tx.rollback().await.map_err(map_db_error)?;
                Err(e)
            }
        }
    }
}

#[async_trait]
impl PermissionRepository for PostgresPermissionRepository {
    /// Create a new permission
    async fn create(&self, request: CreatePermissionRequest) -> AuthResult<Permission> {
        info!("Creating permission: {} for tenant: {}", request.name, request.tenant_id);

        let permission = Permission {
            id: Uuid::new_v4(),
            tenant_id: request.tenant_id,
            name: request.name.clone(),
            display_name: request.display_name,
            description: request.description,
            resource_type: request.resource_type,
            action: request.action,
            conditions: request.conditions,
            status: PermissionStatus::Active,
            is_system: request.is_system.unwrap_or(false),
            metadata: request.metadata.unwrap_or_default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: request.created_by,
            updated_by: request.created_by,
        };

        let created_permission = sqlx::query_as!(
            Permission,
            r#"
            INSERT INTO permissions (
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status, is_system, metadata,
                created_at, updated_at, created_by, updated_by
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            "#,
            permission.id,
            permission.tenant_id,
            permission.name,
            permission.display_name,
            permission.description,
            permission.resource_type,
            permission.action,
            permission.conditions,
            permission.status as _,
            permission.is_system,
            permission.metadata,
            permission.created_at,
            permission.updated_at,
            permission.created_by,
            permission.updated_by
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Permission created successfully: {}", created_permission.id);
        Ok(created_permission)
    }

    /// Get permission by ID
    async fn get_by_id(&self, tenant_id: Uuid, permission_id: Uuid) -> AuthResult<Permission> {
        let permission = sqlx::query_as!(
            Permission,
            r#"
            SELECT
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            FROM permissions
            WHERE id = $1 AND tenant_id = $2 AND status != 'deleted'
            "#,
            permission_id,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(permission)
    }

    /// Get permission by name
    async fn get_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<Permission> {
        let permission = sqlx::query_as!(
            Permission,
            r#"
            SELECT
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            FROM permissions
            WHERE name = $1 AND tenant_id = $2 AND status != 'deleted'
            "#,
            name,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(permission)
    }

    /// Update permission
    async fn update(&self, permission_id: Uuid, update: UpdatePermissionRequest) -> AuthResult<Permission> {
        let now = Utc::now();

        let updated_permission = sqlx::query_as!(
            Permission,
            r#"
            UPDATE permissions SET
                display_name = COALESCE($2, display_name),
                description = COALESCE($3, description),
                resource_type = COALESCE($4, resource_type),
                action = COALESCE($5, action),
                conditions = COALESCE($6, conditions),
                status = COALESCE($7, status),
                metadata = COALESCE($8, metadata),
                updated_at = $9,
                updated_by = COALESCE($10, updated_by)
            WHERE id = $1 AND status != 'deleted'
            RETURNING
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            "#,
            permission_id,
            update.display_name,
            update.description,
            update.resource_type,
            update.action,
            update.conditions,
            update.status.map(|s| s as _),
            update.metadata,
            now,
            update.updated_by
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Permission updated successfully: {}", permission_id);
        Ok(updated_permission)
    }

    /// Delete permission (soft delete)
    async fn delete(&self, tenant_id: Uuid, permission_id: Uuid) -> AuthResult<()> {
        // Check if permission is used by any roles
        let role_count = sqlx::query!(
            "SELECT COUNT(*) as count FROM role_permissions WHERE permission_id = $1",
            permission_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .count
        .unwrap_or(0);

        if role_count > 0 {
            return Err(AuthError::PermissionInUse);
        }

        // Check if it's a system permission
        let permission = self.get_by_id(tenant_id, permission_id).await?;
        if permission.is_system {
            return Err(AuthError::SystemPermissionCannotBeDeleted);
        }

        let result = sqlx::query!(
            "UPDATE permissions SET status = 'deleted', updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
            permission_id,
            tenant_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::PermissionNotFound);
        }

        info!("Permission deleted successfully: {}", permission_id);
        Ok(())
    }

    /// List permissions with optional filters
    async fn list_permissions(
        &self,
        tenant_id: Uuid,
        name_filter: Option<String>,
        resource_type: Option<String>,
        status: Option<PermissionStatus>,
        include_system: bool,
        limit: i64,
        offset: i64,
    ) -> AuthResult<Vec<Permission>> {
        // For simplicity, we'll use a basic query
        // In production, you'd want to use dynamic query building
        let permissions = if let Some(name) = name_filter {
            sqlx::query_as!(
                Permission,
                r#"
                SELECT
                    id, tenant_id, name, display_name, description, resource_type,
                    action, conditions, status AS "status: _", is_system, metadata,
                    created_at, updated_at, created_by, updated_by
                FROM permissions
                WHERE tenant_id = $1
                AND name ILIKE $2
                AND ($3::text IS NULL OR resource_type = $3)
                AND ($4::text IS NULL OR status = $4)
                AND ($5 = true OR is_system = false)
                AND status != 'deleted'
                ORDER BY name ASC
                LIMIT $6 OFFSET $7
                "#,
                tenant_id,
                format!("%{}%", name),
                resource_type,
                status.map(|s| format!("{:?}", s)),
                include_system,
                limit,
                offset
            )
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?
        } else {
            sqlx::query_as!(
                Permission,
                r#"
                SELECT
                    id, tenant_id, name, display_name, description, resource_type,
                    action, conditions, status AS "status: _", is_system, metadata,
                    created_at, updated_at, created_by, updated_by
                FROM permissions
                WHERE tenant_id = $1
                AND ($2::text IS NULL OR resource_type = $2)
                AND ($3::text IS NULL OR status = $3)
                AND ($4 = true OR is_system = false)
                AND status != 'deleted'
                ORDER BY name ASC
                LIMIT $5 OFFSET $6
                "#,
                tenant_id,
                resource_type,
                status.map(|s| format!("{:?}", s)),
                include_system,
                limit,
                offset
            )
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?
        };

        Ok(permissions)
    }

    /// Check if permission exists by name
    async fn exists_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM permissions WHERE name = $1 AND tenant_id = $2 AND status != 'deleted')",
            name,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }

    /// Search permissions by name pattern
    async fn search_by_name(&self, tenant_id: Uuid, name_pattern: &str, limit: i64) -> AuthResult<Vec<Permission>> {
        let permissions = sqlx::query_as!(
            Permission,
            r#"
            SELECT
                id, tenant_id, name, display_name, description, resource_type,
                action, conditions, status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            FROM permissions
            WHERE tenant_id = $1
            AND name ILIKE $2
            AND status = 'active'
            ORDER BY name ASC
            LIMIT $3
            "#,
            tenant_id,
            format!("%{}%", name_pattern),
            limit
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(permissions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_create_permission() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: "test_permission".to_string(),
            display_name: Some("Test Permission".to_string()),
            description: Some("A test permission".to_string()),
            resource_type: Some("user".to_string()),
            action: Some("read".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let permission = repo.create(request).await.unwrap();
        assert_eq!(permission.name, "test_permission");
        assert_eq!(permission.tenant_id, tenant.id);
        assert_eq!(permission.status, PermissionStatus::Active);
        assert!(!permission.is_system);
    }

    #[tokio::test]
    async fn test_get_permission_by_name() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: "unique_permission".to_string(),
            display_name: Some("Unique Permission".to_string()),
            description: Some("A unique test permission".to_string()),
            resource_type: Some("document".to_string()),
            action: Some("write".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_permission = repo.create(request).await.unwrap();
        let retrieved_permission = repo.get_by_name(tenant.id, "unique_permission").await.unwrap();

        assert_eq!(created_permission.id, retrieved_permission.id);
        assert_eq!(created_permission.name, retrieved_permission.name);
    }

    #[tokio::test]
    async fn test_update_permission() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: "update_test_permission".to_string(),
            display_name: Some("Update Test Permission".to_string()),
            description: Some("A permission for update testing".to_string()),
            resource_type: Some("file".to_string()),
            action: Some("read".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_permission = repo.create(request).await.unwrap();

        let update_request = UpdatePermissionRequest {
            display_name: Some("Updated Permission Name".to_string()),
            description: Some("Updated description".to_string()),
            resource_type: Some("updated_resource".to_string()),
            action: Some("write".to_string()),
            conditions: None,
            status: Some(PermissionStatus::Inactive),
            metadata: None,
            updated_by: Some(user.id),
        };

        let updated_permission = repo.update(created_permission.id, update_request).await.unwrap();

        assert_eq!(updated_permission.display_name, Some("Updated Permission Name".to_string()));
        assert_eq!(updated_permission.description, Some("Updated description".to_string()));
        assert_eq!(updated_permission.resource_type, Some("updated_resource".to_string()));
        assert_eq!(updated_permission.action, Some("write".to_string()));
        assert_eq!(updated_permission.status, PermissionStatus::Inactive);
    }

    #[tokio::test]
    async fn test_list_permissions() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create test permissions
        for i in 0..5 {
            let request = CreatePermissionRequest {
                tenant_id: tenant.id,
                name: format!("test_permission_{}", i),
                display_name: Some(format!("Test Permission {}", i)),
                description: Some(format!("Test permission number {}", i)),
                resource_type: Some("test_resource".to_string()),
                action: Some("read".to_string()),
                conditions: Some(HashMap::new()),
                is_system: Some(i % 2 == 0), // Alternate between system and non-system
                metadata: Some(HashMap::new()),
                created_by: user.id,
            };
            repo.create(request).await.unwrap();
        }

        let all_permissions = repo.list_permissions(tenant.id, None, None, None, true, 10, 0).await.unwrap();
        assert_eq!(all_permissions.len(), 5);

        // Test filtering by resource type
        let filtered_permissions = repo.list_permissions(
            tenant.id,
            None,
            Some("test_resource".to_string()),
            None,
            true,
            10,
            0,
        ).await.unwrap();
        assert_eq!(filtered_permissions.len(), 5);
        assert!(filtered_permissions.iter().all(|p| p.resource_type == Some("test_resource".to_string())));

        // Test filtering by system permissions
        let non_system_permissions = repo.list_permissions(tenant.id, None, None, None, false, 10, 0).await.unwrap();
        assert!(non_system_permissions.len() < all_permissions.len());
        assert!(non_system_permissions.iter().all(|p| !p.is_system));

        // Test pagination
        let first_page = repo.list_permissions(tenant.id, None, None, None, true, 2, 0).await.unwrap();
        let second_page = repo.list_permissions(tenant.id, None, None, None, true, 2, 2).await.unwrap();
        assert_eq!(first_page.len(), 2);
        assert_eq!(second_page.len(), 2);
    }

    #[tokio::test]
    async fn test_delete_permission() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: "delete_test_permission".to_string(),
            display_name: Some("Delete Test Permission".to_string()),
            description: Some("A permission for delete testing".to_string()),
            resource_type: Some("test".to_string()),
            action: Some("delete".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_permission = repo.create(request).await.unwrap();

        repo.delete(tenant.id, created_permission.id).await.unwrap();

        let result = repo.get_by_id(tenant.id, created_permission.id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_permission_exists_by_name() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let permission_name = "existence_test_permission";

        // Should not exist initially
        let exists_before = repo.exists_by_name(tenant.id, permission_name).await.unwrap();
        assert!(!exists_before);

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: permission_name.to_string(),
            display_name: Some("Existence Test Permission".to_string()),
            description: Some("A permission for existence testing".to_string()),
            resource_type: Some("test".to_string()),
            action: Some("test".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        repo.create(request).await.unwrap();

        // Should exist after creation
        let exists_after = repo.exists_by_name(tenant.id, permission_name).await.unwrap();
        assert!(exists_after);
    }

    #[tokio::test]
    async fn test_search_permissions_by_name() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create test permissions with different names
        let permission_names = vec!["user_read", "user_write", "file_read", "file_write", "admin_access"];

        for name in permission_names {
            let request = CreatePermissionRequest {
                tenant_id: tenant.id,
                name: name.to_string(),
                display_name: Some(format!("{} Permission", name)),
                description: Some(format!("Permission for {}", name)),
                resource_type: Some("test".to_string()),
                action: Some("test".to_string()),
                conditions: Some(HashMap::new()),
                is_system: Some(false),
                metadata: Some(HashMap::new()),
                created_by: user.id,
            };
            repo.create(request).await.unwrap();
        }

        // Search for user permissions
        let user_permissions = repo.search_by_name(tenant.id, "user", 10).await.unwrap();
        assert_eq!(user_permissions.len(), 2);
        assert!(user_permissions.iter().all(|p| p.name.contains("user")));

        // Search for file permissions
        let file_permissions = repo.search_by_name(tenant.id, "file", 10).await.unwrap();
        assert_eq!(file_permissions.len(), 2);
        assert!(file_permissions.iter().all(|p| p.name.contains("file")));

        // Search with limit
        let limited_search = repo.search_by_name(tenant.id, "_", 3).await.unwrap();
        assert_eq!(limited_search.len(), 3);
    }

    #[tokio::test]
    async fn test_system_permission_protection() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresPermissionRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreatePermissionRequest {
            tenant_id: tenant.id,
            name: "system_permission".to_string(),
            display_name: Some("System Permission".to_string()),
            description: Some("A system permission".to_string()),
            resource_type: Some("system".to_string()),
            action: Some("admin".to_string()),
            conditions: Some(HashMap::new()),
            is_system: Some(true),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let system_permission = repo.create(request).await.unwrap();
        assert!(system_permission.is_system);

        // Should not be able to delete system permission
        let delete_result = repo.delete(tenant.id, system_permission.id).await;
        assert!(delete_result.is_err());
        assert!(matches!(delete_result.unwrap_err(), AuthError::SystemPermissionCannotBeDeleted));
    }
}
