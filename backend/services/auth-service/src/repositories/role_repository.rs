// ADX CORE - Role repository for authentication service
// File: backend/services/auth-service/src/repositories/role_repository.rs

use crate::models::{Role, RoleStatus, CreateRoleRequest, UpdateRoleRequest, RoleWithPermissions};
use crate::repositories::{BaseRepository, RoleRepository};
use crate::errors::{AuthResult, AuthError, map_db_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::sync::Arc;
use uuid::Uuid;
use log::{info, warn, error};

/// PostgreSQL implementation of role repository
pub struct PostgresRoleRepository {
    db: Arc<PgPool>,
}

impl PostgresRoleRepository {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }

    /// Helper function to build role search conditions
    fn build_search_conditions(
        name_filter: &Option<String>,
        status: &Option<RoleStatus>,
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

        if let Some(role_status) = status {
            conditions.push(format!("status = ${}", param_counter));
            params.push(format!("{:?}", role_status));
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
impl BaseRepository for PostgresRoleRepository {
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
impl RoleRepository for PostgresRoleRepository {
    /// Create a new role
    async fn create(&self, request: CreateRoleRequest) -> AuthResult<Role> {
        info!("Creating role: {} for tenant: {}", request.name, request.tenant_id);

        let role = Role {
            id: Uuid::new_v4(),
            tenant_id: request.tenant_id,
            name: request.name.clone(),
            display_name: request.display_name,
            description: request.description,
            status: RoleStatus::Active,
            is_system: request.is_system.unwrap_or(false),
            metadata: request.metadata.unwrap_or_default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: request.created_by,
            updated_by: request.created_by,
        };

        let created_role = sqlx::query_as!(
            Role,
            r#"
            INSERT INTO roles (
                id, tenant_id, name, display_name, description, status,
                is_system, metadata, created_at, updated_at, created_by, updated_by
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING
                id, tenant_id, name, display_name, description,
                status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            "#,
            role.id,
            role.tenant_id,
            role.name,
            role.display_name,
            role.description,
            role.status as _,
            role.is_system,
            role.metadata,
            role.created_at,
            role.updated_at,
            role.created_by,
            role.updated_by
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Role created successfully: {}", created_role.id);
        Ok(created_role)
    }

    /// Get role by ID
    async fn get_by_id(&self, tenant_id: Uuid, role_id: Uuid) -> AuthResult<Role> {
        let role = sqlx::query_as!(
            Role,
            r#"
            SELECT
                id, tenant_id, name, display_name, description,
                status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            FROM roles
            WHERE id = $1 AND tenant_id = $2 AND status != 'deleted'
            "#,
            role_id,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(role)
    }

    /// Get role by name
    async fn get_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<Role> {
        let role = sqlx::query_as!(
            Role,
            r#"
            SELECT
                id, tenant_id, name, display_name, description,
                status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            FROM roles
            WHERE name = $1 AND tenant_id = $2 AND status != 'deleted'
            "#,
            name,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(role)
    }

    /// Update role
    async fn update(&self, role_id: Uuid, update: UpdateRoleRequest) -> AuthResult<Role> {
        let now = Utc::now();

        let updated_role = sqlx::query_as!(
            Role,
            r#"
            UPDATE roles SET
                display_name = COALESCE($2, display_name),
                description = COALESCE($3, description),
                status = COALESCE($4, status),
                metadata = COALESCE($5, metadata),
                updated_at = $6,
                updated_by = COALESCE($7, updated_by)
            WHERE id = $1 AND status != 'deleted'
            RETURNING
                id, tenant_id, name, display_name, description,
                status AS "status: _", is_system, metadata,
                created_at, updated_at, created_by, updated_by
            "#,
            role_id,
            update.display_name,
            update.description,
            update.status.map(|s| s as _),
            update.metadata,
            now,
            update.updated_by
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Role updated successfully: {}", role_id);
        Ok(updated_role)
    }

    /// Delete role (soft delete)
    async fn delete(&self, tenant_id: Uuid, role_id: Uuid) -> AuthResult<()> {
        // Check if role has any users assigned
        let user_count = sqlx::query!(
            "SELECT COUNT(*) as count FROM user_roles WHERE role_id = $1",
            role_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .count
        .unwrap_or(0);

        if user_count > 0 {
            return Err(AuthError::RoleInUse);
        }

        // Check if it's a system role
        let role = self.get_by_id(tenant_id, role_id).await?;
        if role.is_system {
            return Err(AuthError::SystemRoleCannotBeDeleted);
        }

        let result = sqlx::query!(
            "UPDATE roles SET status = 'deleted', updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
            role_id,
            tenant_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::RoleNotFound);
        }

        // Also remove all role permissions
        sqlx::query!(
            "DELETE FROM role_permissions WHERE role_id = $1",
            role_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Role deleted successfully: {}", role_id);
        Ok(())
    }

    /// List roles with optional filters
    async fn list_roles(
        &self,
        tenant_id: Uuid,
        name_filter: Option<String>,
        status: Option<RoleStatus>,
        include_system: bool,
        limit: i64,
        offset: i64,
    ) -> AuthResult<Vec<Role>> {
        // For simplicity, we'll use a basic query
        // In production, you'd want to use dynamic query building
        let roles = if let Some(name) = name_filter {
            sqlx::query_as!(
                Role,
                r#"
                SELECT
                    id, tenant_id, name, display_name, description,
                    status AS "status: _", is_system, metadata,
                    created_at, updated_at, created_by, updated_by
                FROM roles
                WHERE tenant_id = $1
                AND name ILIKE $2
                AND ($3::text IS NULL OR status = $3)
                AND ($4 = true OR is_system = false)
                AND status != 'deleted'
                ORDER BY name ASC
                LIMIT $5 OFFSET $6
                "#,
                tenant_id,
                format!("%{}%", name),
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
                Role,
                r#"
                SELECT
                    id, tenant_id, name, display_name, description,
                    status AS "status: _", is_system, metadata,
                    created_at, updated_at, created_by, updated_by
                FROM roles
                WHERE tenant_id = $1
                AND ($2::text IS NULL OR status = $2)
                AND ($3 = true OR is_system = false)
                AND status != 'deleted'
                ORDER BY name ASC
                LIMIT $4 OFFSET $5
                "#,
                tenant_id,
                status.map(|s| format!("{:?}", s)),
                include_system,
                limit,
                offset
            )
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?
        };

        Ok(roles)
    }

    /// Check if role exists by name
    async fn exists_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM roles WHERE name = $1 AND tenant_id = $2 AND status != 'deleted')",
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

    /// Get role permissions
    async fn get_role_permissions(&self, role_id: Uuid) -> AuthResult<Vec<String>> {
        let permissions = sqlx::query!(
            r#"
            SELECT p.name
            FROM permissions p
            JOIN role_permissions rp ON p.id = rp.permission_id
            WHERE rp.role_id = $1 AND p.status = 'active'
            ORDER BY p.name
            "#,
            role_id
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .map(|row| row.name)
        .collect();

        Ok(permissions)
    }

    /// Assign permission to role
    async fn assign_permission(&self, role_id: Uuid, permission_id: Uuid) -> AuthResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO role_permissions (role_id, permission_id, created_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (role_id, permission_id) DO NOTHING
            "#,
            role_id,
            permission_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Permission {} assigned to role {}", permission_id, role_id);
        Ok(())
    }

    /// Remove permission from role
    async fn remove_permission(&self, role_id: Uuid, permission_id: Uuid) -> AuthResult<()> {
        let result = sqlx::query!(
            "DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2",
            role_id,
            permission_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::PermissionNotAssigned);
        }

        info!("Permission {} removed from role {}", permission_id, role_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_create_role() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: "test_role".to_string(),
            display_name: Some("Test Role".to_string()),
            description: Some("A test role".to_string()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let role = repo.create(request).await.unwrap();
        assert_eq!(role.name, "test_role");
        assert_eq!(role.tenant_id, tenant.id);
        assert_eq!(role.status, RoleStatus::Active);
        assert!(!role.is_system);
    }

    #[tokio::test]
    async fn test_get_role_by_name() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: "unique_role".to_string(),
            display_name: Some("Unique Role".to_string()),
            description: Some("A unique test role".to_string()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_role = repo.create(request).await.unwrap();
        let retrieved_role = repo.get_by_name(tenant.id, "unique_role").await.unwrap();

        assert_eq!(created_role.id, retrieved_role.id);
        assert_eq!(created_role.name, retrieved_role.name);
    }

    #[tokio::test]
    async fn test_update_role() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: "update_test_role".to_string(),
            display_name: Some("Update Test Role".to_string()),
            description: Some("A role for update testing".to_string()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_role = repo.create(request).await.unwrap();

        let update_request = UpdateRoleRequest {
            display_name: Some("Updated Role Name".to_string()),
            description: Some("Updated description".to_string()),
            status: Some(RoleStatus::Inactive),
            metadata: None,
            updated_by: Some(user.id),
        };

        let updated_role = repo.update(created_role.id, update_request).await.unwrap();

        assert_eq!(updated_role.display_name, Some("Updated Role Name".to_string()));
        assert_eq!(updated_role.description, Some("Updated description".to_string()));
        assert_eq!(updated_role.status, RoleStatus::Inactive);
    }

    #[tokio::test]
    async fn test_list_roles() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create test roles
        for i in 0..5 {
            let request = CreateRoleRequest {
                tenant_id: tenant.id,
                name: format!("test_role_{}", i),
                display_name: Some(format!("Test Role {}", i)),
                description: Some(format!("Test role number {}", i)),
                is_system: Some(i % 2 == 0), // Alternate between system and non-system
                metadata: Some(HashMap::new()),
                created_by: user.id,
            };
            repo.create(request).await.unwrap();
        }

        let all_roles = repo.list_roles(tenant.id, None, None, true, 10, 0).await.unwrap();
        assert_eq!(all_roles.len(), 5);

        // Test filtering by system roles
        let non_system_roles = repo.list_roles(tenant.id, None, None, false, 10, 0).await.unwrap();
        assert!(non_system_roles.len() < all_roles.len());
        assert!(non_system_roles.iter().all(|r| !r.is_system));

        // Test pagination
        let first_page = repo.list_roles(tenant.id, None, None, true, 2, 0).await.unwrap();
        let second_page = repo.list_roles(tenant.id, None, None, true, 2, 2).await.unwrap();
        assert_eq!(first_page.len(), 2);
        assert_eq!(second_page.len(), 2);
    }

    #[tokio::test]
    async fn test_delete_role() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: "delete_test_role".to_string(),
            display_name: Some("Delete Test Role".to_string()),
            description: Some("A role for delete testing".to_string()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let created_role = repo.create(request).await.unwrap();

        repo.delete(tenant.id, created_role.id).await.unwrap();

        let result = repo.get_by_id(tenant.id, created_role.id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_role_exists_by_name() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let role_name = "existence_test_role";

        // Should not exist initially
        let exists_before = repo.exists_by_name(tenant.id, role_name).await.unwrap();
        assert!(!exists_before);

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: role_name.to_string(),
            display_name: Some("Existence Test Role".to_string()),
            description: Some("A role for existence testing".to_string()),
            is_system: Some(false),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        repo.create(request).await.unwrap();

        // Should exist after creation
        let exists_after = repo.exists_by_name(tenant.id, role_name).await.unwrap();
        assert!(exists_after);
    }

    #[tokio::test]
    async fn test_system_role_protection() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresRoleRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateRoleRequest {
            tenant_id: tenant.id,
            name: "system_role".to_string(),
            display_name: Some("System Role".to_string()),
            description: Some("A system role".to_string()),
            is_system: Some(true),
            metadata: Some(HashMap::new()),
            created_by: user.id,
        };

        let system_role = repo.create(request).await.unwrap();
        assert!(system_role.is_system);

        // Should not be able to delete system role
        let delete_result = repo.delete(tenant.id, system_role.id).await;
        assert!(delete_result.is_err());
        assert!(matches!(delete_result.unwrap_err(), AuthError::SystemRoleCannotBeDeleted));
    }
}
