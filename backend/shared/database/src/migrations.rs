//! Database migration utilities

use crate::{DatabaseError, DatabaseResult};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;

/// Migration information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Migration {
    /// Migration version
    pub version: String,
    /// Migration name
    pub name: String,
    /// Migration description
    pub description: String,
    /// SQL to apply the migration
    pub up_sql: String,
    /// SQL to rollback the migration
    pub down_sql: String,
    /// Whether this migration is applied
    pub applied: bool,
    /// When the migration was applied
    pub applied_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Migration runner
pub struct MigrationRunner {
    pool: PgPool,
    migrations: Vec<Migration>,
}

impl MigrationRunner {
    /// Create a new migration runner
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            migrations: Vec::new(),
        }
    }

    /// Add a migration
    pub fn add_migration(mut self, migration: Migration) -> Self {
        self.migrations.push(migration);
        self
    }

    /// Initialize the migrations table
    pub async fn init(&self) -> DatabaseResult<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS __adx_migrations (
                version VARCHAR(255) PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                description TEXT,
                applied_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get applied migrations
    pub async fn get_applied_migrations(&self) -> DatabaseResult<Vec<String>> {
        let rows = sqlx::query_scalar!(
            "SELECT version FROM __adx_migrations ORDER BY applied_at"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    /// Check if a migration is applied
    pub async fn is_migration_applied(&self, version: &str) -> DatabaseResult<bool> {
        let exists = sqlx::query_scalar!(
            "SELECT EXISTS(SELECT 1 FROM __adx_migrations WHERE version = $1)",
            version
        )
        .fetch_one(&self.pool)
        .await?
        .unwrap_or(false);

        Ok(exists)
    }

    /// Apply pending migrations
    pub async fn migrate(&self) -> DatabaseResult<Vec<String>> {
        self.init().await?;
        let applied_migrations = self.get_applied_migrations().await?;
        let mut newly_applied = Vec::new();

        for migration in &self.migrations {
            if !applied_migrations.contains(&migration.version) {
                self.apply_migration(migration).await?;
                newly_applied.push(migration.version.clone());
            }
        }

        Ok(newly_applied)
    }

    /// Apply a single migration
    async fn apply_migration(&self, migration: &Migration) -> DatabaseResult<()> {
        let mut tx = self.pool.begin().await?;

        // Execute the migration SQL
        sqlx::query(&migration.up_sql).execute(&mut *tx).await?;

        // Record the migration as applied
        sqlx::query!(
            "INSERT INTO __adx_migrations (version, name, description) VALUES ($1, $2, $3)",
            migration.version,
            migration.name,
            migration.description
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        tracing::info!("Applied migration: {} - {}", migration.version, migration.name);
        Ok(())
    }

    /// Rollback a migration
    pub async fn rollback(&self, version: &str) -> DatabaseResult<()> {
        let migration = self
            .migrations
            .iter()
            .find(|m| m.version == version)
            .ok_or_else(|| {
                DatabaseError::MigrationError(format!("Migration {} not found", version))
            })?;

        if !self.is_migration_applied(version).await? {
            return Err(DatabaseError::MigrationError(format!(
                "Migration {} is not applied",
                version
            )));
        }

        let mut tx = self.pool.begin().await?;

        // Execute the rollback SQL
        sqlx::query(&migration.down_sql).execute(&mut *tx).await?;

        // Remove the migration record
        sqlx::query!("DELETE FROM __adx_migrations WHERE version = $1", version)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        tracing::info!("Rolled back migration: {} - {}", migration.version, migration.name);
        Ok(())
    }
}

/// Helper to create common migrations
pub struct MigrationBuilder;

impl MigrationBuilder {
    /// Create initial tables migration
    pub fn create_initial_tables() -> Migration {
        Migration {
            version: "001_initial_tables".to_string(),
            name: "Create Initial Tables".to_string(),
            description: "Create basic tenant, user, and system tables".to_string(),
            up_sql: r#"
                -- Enable UUID extension
                CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

                -- Tenants table
                CREATE TABLE tenants (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    name VARCHAR(255) NOT NULL,
                    slug VARCHAR(100) UNIQUE NOT NULL,
                    domain VARCHAR(255),
                    is_active BOOLEAN NOT NULL DEFAULT true,
                    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    deleted_at TIMESTAMP WITH TIME ZONE
                );

                -- Users table
                CREATE TABLE users (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    tenant_id UUID NOT NULL REFERENCES tenants(id),
                    email VARCHAR(255) NOT NULL,
                    display_name VARCHAR(255) NOT NULL,
                    password_hash VARCHAR(255),
                    email_verified BOOLEAN NOT NULL DEFAULT false,
                    is_active BOOLEAN NOT NULL DEFAULT true,
                    is_admin BOOLEAN NOT NULL DEFAULT false,
                    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    deleted_at TIMESTAMP WITH TIME ZONE,
                    UNIQUE(tenant_id, email)
                );

                -- Files table
                CREATE TABLE files (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    tenant_id UUID NOT NULL REFERENCES tenants(id),
                    uploaded_by UUID NOT NULL REFERENCES users(id),
                    filename VARCHAR(255) NOT NULL,
                    mime_type VARCHAR(100) NOT NULL,
                    size_bytes BIGINT NOT NULL,
                    storage_path VARCHAR(500) NOT NULL,
                    status VARCHAR(50) NOT NULL DEFAULT 'uploading',
                    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    deleted_at TIMESTAMP WITH TIME ZONE
                );

                -- Create indexes for performance
                CREATE INDEX idx_users_tenant_id ON users(tenant_id);
                CREATE INDEX idx_users_email ON users(email);
                CREATE INDEX idx_files_tenant_id ON files(tenant_id);
                CREATE INDEX idx_files_uploaded_by ON files(uploaded_by);
            "#.to_string(),
            down_sql: r#"
                DROP TABLE IF EXISTS files;
                DROP TABLE IF EXISTS users;
                DROP TABLE IF EXISTS tenants;
                DROP EXTENSION IF EXISTS "uuid-ossp";
            "#.to_string(),
            applied: false,
            applied_at: None,
        }
    }

    /// Create workflow tables migration
    pub fn create_workflow_tables() -> Migration {
        Migration {
            version: "002_workflow_tables".to_string(),
            name: "Create Workflow Tables".to_string(),
            description: "Create workflow and execution tracking tables".to_string(),
            up_sql: r#"
                -- Workflow definitions table
                CREATE TABLE workflow_definitions (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    tenant_id UUID NOT NULL REFERENCES tenants(id),
                    created_by UUID NOT NULL REFERENCES users(id),
                    name VARCHAR(255) NOT NULL,
                    workflow_type VARCHAR(100) NOT NULL,
                    version VARCHAR(50) NOT NULL,
                    definition JSONB NOT NULL,
                    is_active BOOLEAN NOT NULL DEFAULT true,
                    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    deleted_at TIMESTAMP WITH TIME ZONE
                );

                -- Workflow executions table
                CREATE TABLE workflow_executions (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    workflow_definition_id UUID NOT NULL REFERENCES workflow_definitions(id),
                    tenant_id UUID NOT NULL REFERENCES tenants(id),
                    started_by UUID NOT NULL REFERENCES users(id),
                    workflow_id VARCHAR(255) NOT NULL,
                    run_id VARCHAR(255) NOT NULL,
                    status VARCHAR(50) NOT NULL DEFAULT 'running',
                    input JSONB,
                    output JSONB,
                    error JSONB,
                    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
                    completed_at TIMESTAMP WITH TIME ZONE,
                    UNIQUE(workflow_id, run_id)
                );

                -- Create indexes
                CREATE INDEX idx_workflow_definitions_tenant_id ON workflow_definitions(tenant_id);
                CREATE INDEX idx_workflow_executions_tenant_id ON workflow_executions(tenant_id);
                CREATE INDEX idx_workflow_executions_status ON workflow_executions(status);
            "#.to_string(),
            down_sql: r#"
                DROP TABLE IF EXISTS workflow_executions;
                DROP TABLE IF EXISTS workflow_definitions;
            "#.to_string(),
            applied: false,
            applied_at: None,
        }
    }

    /// Create audit tables migration
    pub fn create_audit_tables() -> Migration {
        Migration {
            version: "003_audit_tables".to_string(),
            name: "Create Audit Tables".to_string(),
            description: "Create audit logging tables for compliance".to_string(),
            up_sql: r#"
                -- Audit logs table
                CREATE TABLE audit_logs (
                    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                    tenant_id UUID NOT NULL REFERENCES tenants(id),
                    user_id UUID REFERENCES users(id),
                    action VARCHAR(100) NOT NULL,
                    resource_type VARCHAR(100) NOT NULL,
                    resource_id VARCHAR(255),
                    context JSONB,
                    client_ip INET,
                    user_agent TEXT,
                    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
                );

                -- Create indexes for audit logs
                CREATE INDEX idx_audit_logs_tenant_id ON audit_logs(tenant_id);
                CREATE INDEX idx_audit_logs_user_id ON audit_logs(user_id);
                CREATE INDEX idx_audit_logs_timestamp ON audit_logs(timestamp);
                CREATE INDEX idx_audit_logs_action ON audit_logs(action);
            "#.to_string(),
            down_sql: r#"
                DROP TABLE IF EXISTS audit_logs;
            "#.to_string(),
            applied: false,
            applied_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_creation() {
        let migration = MigrationBuilder::create_initial_tables();
        assert_eq!(migration.version, "001_initial_tables");
        assert!(!migration.up_sql.is_empty());
        assert!(!migration.down_sql.is_empty());
        assert!(!migration.applied);
    }

    #[test]
    fn test_migration_serialization() {
        let migration = Migration {
            version: "test_001".to_string(),
            name: "Test Migration".to_string(),
            description: "A test migration".to_string(),
            up_sql: "CREATE TABLE test();".to_string(),
            down_sql: "DROP TABLE test;".to_string(),
            applied: false,
            applied_at: None,
        };

        let serialized = serde_json::to_string(&migration).unwrap();
        let deserialized: Migration = serde_json::from_str(&serialized).unwrap();

        assert_eq!(migration.version, deserialized.version);
        assert_eq!(migration.name, deserialized.name);
        assert_eq!(migration.applied, deserialized.applied);
    }
}
