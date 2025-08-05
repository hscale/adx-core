//! Repositories module for ADX CORE Authentication Service
//!
//! This module contains all data access layer implementations that handle
//! database operations for the authentication service.
//!
//! Repositories are organized by domain:
//! - UserRepository: User data access and management
//! - SessionRepository: Session storage and retrieval
//! - AuditRepository: Security audit logging
//! - TokenRepository: Token blacklist and management
//! - RoleRepository: Role-based access control
//! - PermissionRepository: Permission management
//! - MfaRepository: Multi-factor authentication data

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{
    AuthResult, Pagination, PaginatedResponse, User, UserProfile, UserSearchCriteria,
    UserStatistics, VerificationStatus, Status
};

pub mod user_repository;
pub mod session_repository;
pub mod audit_repository;
pub mod token_repository;
pub mod role_repository;
pub mod permission_repository;
pub mod mfa_repository;

pub use user_repository::*;
pub use session_repository::*;
pub use audit_repository::*;
pub use token_repository::*;
pub use role_repository::*;
pub use permission_repository::*;
pub use mfa_repository::*;

/// User repository trait defining all user data operations
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Create a new user
    async fn create(&self, user: User) -> AuthResult<User>;

    /// Get user by ID
    async fn get_by_id(&self, tenant_id: Uuid, user_id: Uuid) -> AuthResult<User>;

    /// Get user by email
    async fn get_by_email(&self, tenant_id: Uuid, email: &str) -> AuthResult<User>;

    /// Get user by username
    async fn get_by_username(&self, tenant_id: Uuid, username: &str) -> AuthResult<User>;

    /// Update user
    async fn update(&self, user: User) -> AuthResult<User>;

    /// Delete user (soft delete)
    async fn delete(&self, tenant_id: Uuid, user_id: Uuid) -> AuthResult<()>;

    /// Check if user exists by email
    async fn exists_by_email(&self, tenant_id: Uuid, email: &str) -> AuthResult<bool>;

    /// Check if user exists by username
    async fn exists_by_username(&self, tenant_id: Uuid, username: &str) -> AuthResult<bool>;

    /// Search users with criteria and pagination
    async fn search_users(
        &self,
        tenant_id: Uuid,
        criteria: UserSearchCriteria,
        pagination: Pagination,
    ) -> AuthResult<(Vec<User>, u64)>;

    /// Search users by query string
    async fn search_by_query(
        &self,
        tenant_id: Uuid,
        query: &str,
        limit: usize,
    ) -> AuthResult<Vec<User>>;

    /// Get user statistics
    async fn get_user_statistics(&self, tenant_id: Uuid) -> AuthResult<UserStatistics>;

    /// Get password history for user
    async fn get_password_history(
        &self,
        user_id: Uuid,
        limit: usize,
    ) -> AuthResult<Vec<crate::services::password_service::PasswordHistory>>;

    /// Assign role to user
    async fn assign_role(&self, user_id: Uuid, role_id: Uuid, assigned_by: Uuid) -> AuthResult<()>;

    /// Remove role from user
    async fn remove_role(&self, user_id: Uuid, role_id: Uuid) -> AuthResult<()>;

    /// Check if user has role
    async fn has_role(&self, user_id: Uuid, role_id: Uuid) -> AuthResult<bool>;

    /// Get user roles
    async fn get_user_roles(&self, user_id: Uuid) -> AuthResult<Vec<crate::services::user_service::UserRoleAssignment>>;

    /// Get user permissions (aggregated from roles)
    async fn get_user_permissions(&self, user_id: Uuid) -> AuthResult<Vec<String>>;

    /// Check if user has permission
    async fn has_permission(&self, user_id: Uuid, permission: &str) -> AuthResult<bool>;
}

/// Session repository trait for session management
#[async_trait]
pub trait SessionRepository: Send + Sync {
    /// Create a new session
    async fn create(&self, session: crate::models::Session) -> AuthResult<crate::models::Session>;

    /// Get session by ID
    async fn get_by_id(&self, session_id: &str) -> AuthResult<crate::models::Session>;

    /// Get session by token
    async fn get_by_token(&self, token: &str) -> AuthResult<crate::models::Session>;

    /// Update session
    async fn update(&self, session: crate::models::Session) -> AuthResult<crate::models::Session>;

    /// Delete session
    async fn delete(&self, session_id: &str) -> AuthResult<()>;

    /// Get sessions for user
    async fn get_user_sessions(&self, user_id: Uuid) -> AuthResult<Vec<crate::models::Session>>;

    /// Delete all sessions for user
    async fn delete_user_sessions(&self, user_id: Uuid) -> AuthResult<()>;

    /// Get active sessions count
    async fn get_active_sessions_count(&self, user_id: Uuid) -> AuthResult<u64>;

    /// Clean up expired sessions
    async fn cleanup_expired_sessions(&self) -> AuthResult<u64>;

    /// Check if session exists
    async fn exists(&self, session_id: &str) -> AuthResult<bool>;
}

/// Audit repository trait for security logging
#[async_trait]
pub trait AuditRepository: Send + Sync {
    /// Log an audit event
    async fn log_event(&self, event: crate::models::AuditEvent) -> AuthResult<()>;

    /// Get audit events with pagination
    async fn get_events(
        &self,
        tenant_id: Uuid,
        pagination: Pagination,
    ) -> AuthResult<PaginatedResponse<crate::models::AuditEvent>>;

    /// Search audit events
    async fn search_events(
        &self,
        tenant_id: Uuid,
        criteria: crate::models::AuditSearchCriteria,
        pagination: Pagination,
    ) -> AuthResult<PaginatedResponse<crate::models::AuditEvent>>;

    /// Get events for user
    async fn get_user_events(
        &self,
        user_id: Uuid,
        pagination: Pagination,
    ) -> AuthResult<PaginatedResponse<crate::models::AuditEvent>>;

    /// Get security statistics
    async fn get_security_statistics(&self, tenant_id: Uuid) -> AuthResult<crate::models::SecurityStatistics>;
}

/// Token repository trait for token blacklisting
#[async_trait]
pub trait TokenRepository: Send + Sync {
    /// Add token to blacklist
    async fn blacklist_token(&self, token_id: &str, expires_at: DateTime<Utc>) -> AuthResult<()>;

    /// Check if token is blacklisted
    async fn is_blacklisted(&self, token_id: &str) -> AuthResult<bool>;

    /// Remove expired tokens from blacklist
    async fn cleanup_expired_tokens(&self) -> AuthResult<u64>;

    /// Store password reset token
    async fn store_reset_token(
        &self,
        token: &crate::services::password_service::PasswordResetToken,
    ) -> AuthResult<()>;

    /// Get password reset token
    async fn get_reset_token(&self, token: &str) -> AuthResult<crate::services::password_service::PasswordResetToken>;

    /// Mark reset token as used
    async fn mark_reset_token_used(&self, token: &str) -> AuthResult<()>;

    /// Store email verification token
    async fn store_verification_token(&self, user_id: Uuid, token: &str, expires_at: DateTime<Utc>) -> AuthResult<()>;

    /// Get email verification token
    async fn get_verification_token(&self, token: &str) -> AuthResult<(Uuid, DateTime<Utc>)>;

    /// Remove verification token
    async fn remove_verification_token(&self, token: &str) -> AuthResult<()>;
}

/// Role repository trait for role management
#[async_trait]
pub trait RoleRepository: Send + Sync {
    /// Create a new role
    async fn create(&self, role: crate::models::Role) -> AuthResult<crate::models::Role>;

    /// Get role by ID
    async fn get_by_id(&self, tenant_id: Uuid, role_id: Uuid) -> AuthResult<crate::models::Role>;

    /// Get role by name
    async fn get_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<crate::models::Role>;

    /// Update role
    async fn update(&self, role: crate::models::Role) -> AuthResult<crate::models::Role>;

    /// Delete role
    async fn delete(&self, tenant_id: Uuid, role_id: Uuid) -> AuthResult<()>;

    /// List roles with pagination
    async fn list_roles(
        &self,
        tenant_id: Uuid,
        pagination: Pagination,
    ) -> AuthResult<PaginatedResponse<crate::models::Role>>;

    /// Check if role exists by name
    async fn exists_by_name(&self, tenant_id: Uuid, name: &str) -> AuthResult<bool>;

    /// Get role permissions
    async fn get_role_permissions(&self, role_id: Uuid) -> AuthResult<Vec<crate::models::Permission>>;

    /// Assign permission to role
    async fn assign_permission(&self, role_id: Uuid, permission_id: Uuid) -> AuthResult<()>;

    /// Remove permission from role
    async fn remove_permission(&self, role_id: Uuid, permission_id: Uuid) -> AuthResult<()>;
}

/// Permission repository trait for permission management
#[async_trait]
pub trait PermissionRepository: Send + Sync {
    /// Create a new permission
    async fn create(&self, permission: crate::models::Permission) -> AuthResult<crate::models::Permission>;

    /// Get permission by ID
    async fn get_by_id(&self, permission_id: Uuid) -> AuthResult<crate::models::Permission>;

    /// Get permission by name
    async fn get_by_name(&self, name: &str) -> AuthResult<crate::models::Permission>;

    /// Update permission
    async fn update(&self, permission: crate::models::Permission) -> AuthResult<crate::models::Permission>;

    /// Delete permission
    async fn delete(&self, permission_id: Uuid) -> AuthResult<()>;

    /// List permissions with pagination
    async fn list_permissions(&self, pagination: Pagination) -> AuthResult<PaginatedResponse<crate::models::Permission>>;

    /// Check if permission exists by name
    async fn exists_by_name(&self, name: &str) -> AuthResult<bool>;

    /// Search permissions by name pattern
    async fn search_by_name(&self, pattern: &str, limit: usize) -> AuthResult<Vec<crate::models::Permission>>;
}

/// MFA repository trait for multi-factor authentication
#[async_trait]
pub trait MfaRepository: Send + Sync {
    /// Save MFA configuration for user
    async fn save_mfa_config(&self, config: crate::models::MfaConfig) -> AuthResult<()>;

    /// Get MFA configuration for user
    async fn get_mfa_config(&self, user_id: Uuid) -> AuthResult<Option<crate::models::MfaConfig>>;

    /// Delete MFA configuration for user
    async fn delete_mfa_config(&self, user_id: Uuid) -> AuthResult<()>;

    /// Store backup codes
    async fn store_backup_codes(&self, user_id: Uuid, codes: Vec<String>) -> AuthResult<()>;

    /// Get backup codes
    async fn get_backup_codes(&self, user_id: Uuid) -> AuthResult<Vec<String>>;

    /// Mark backup code as used
    async fn mark_backup_code_used(&self, user_id: Uuid, code: &str) -> AuthResult<()>;

    /// Store MFA attempt
    async fn store_mfa_attempt(&self, attempt: crate::models::MfaAttempt) -> AuthResult<()>;

    /// Get recent MFA attempts
    async fn get_recent_attempts(&self, user_id: Uuid, minutes: u32) -> AuthResult<Vec<crate::models::MfaAttempt>>;

    /// Clean up old MFA attempts
    async fn cleanup_old_attempts(&self, days: u32) -> AuthResult<u64>;
}

/// Repository factory for creating all repositories
pub struct RepositoryFactory {
    /// Database connection pool
    db: Arc<sqlx::PgPool>,

    /// Redis client
    redis: Arc<redis::Client>,
}

impl RepositoryFactory {
    /// Create a new repository factory
    pub fn new(db: Arc<sqlx::PgPool>, redis: Arc<redis::Client>) -> Self {
        Self { db, redis }
    }

    /// Create user repository
    pub fn create_user_repository(&self) -> Arc<dyn UserRepository> {
        Arc::new(PostgresUserRepository::new(self.db.clone()))
    }

    /// Create session repository
    pub fn create_session_repository(&self) -> Arc<dyn SessionRepository> {
        Arc::new(RedisSessionRepository::new(self.db.clone(), self.redis.clone()))
    }

    /// Create audit repository
    pub fn create_audit_repository(&self) -> Arc<dyn AuditRepository> {
        Arc::new(PostgresAuditRepository::new(self.db.clone()))
    }

    /// Create token repository
    pub fn create_token_repository(&self) -> Arc<dyn TokenRepository> {
        Arc::new(RedisTokenRepository::new(self.redis.clone()))
    }

    /// Create role repository
    pub fn create_role_repository(&self) -> Arc<dyn RoleRepository> {
        Arc::new(PostgresRoleRepository::new(self.db.clone()))
    }

    /// Create permission repository
    pub fn create_permission_repository(&self) -> Arc<dyn PermissionRepository> {
        Arc::new(PostgresPermissionRepository::new(self.db.clone()))
    }

    /// Create MFA repository
    pub fn create_mfa_repository(&self) -> Arc<dyn MfaRepository> {
        Arc::new(PostgresMfaRepository::new(self.db.clone()))
    }
}

/// Base repository trait with common functionality
#[async_trait]
pub trait BaseRepository {
    /// Get database connection
    fn get_db(&self) -> &sqlx::PgPool;

    /// Execute within transaction
    async fn with_transaction<F, R>(&self, f: F) -> AuthResult<R>
    where
        F: for<'c> FnOnce(&mut sqlx::Transaction<'c, sqlx::Postgres>) -> std::pin::Pin<Box<dyn std::future::Future<Output = AuthResult<R>> + Send + 'c>> + Send,
        R: Send;

    /// Check tenant isolation
    async fn check_tenant_access(&self, tenant_id: Uuid, resource_tenant_id: Uuid) -> AuthResult<()> {
        if tenant_id != resource_tenant_id {
            return Err(crate::models::AuthError::PermissionDenied);
        }
        Ok(())
    }
}

/// Repository error handling utilities
pub mod errors {
    use crate::models::AuthError;

    /// Convert database error to auth error
    pub fn map_db_error(error: sqlx::Error) -> AuthError {
        match error {
            sqlx::Error::RowNotFound => AuthError::UserNotFound,
            sqlx::Error::Database(db_error) => {
                if let Some(constraint) = db_error.constraint() {
                    match constraint {
                        "users_email_tenant_unique" => AuthError::EmailAlreadyRegistered,
                        "users_username_tenant_unique" => AuthError::UserAlreadyExists,
                        _ => AuthError::DatabaseError(db_error.to_string()),
                    }
                } else {
                    AuthError::DatabaseError(db_error.to_string())
                }
            }
            _ => AuthError::DatabaseError(error.to_string()),
        }
    }

    /// Convert Redis error to auth error
    pub fn map_redis_error(error: redis::RedisError) -> AuthError {
        AuthError::ExternalServiceError(format!("Redis error: {}", error))
    }
}

/// Query builder utilities for complex database queries
pub mod query_builder {
    use sqlx::QueryBuilder;
    use uuid::Uuid;

    /// Base query builder for tenant-aware queries
    pub struct TenantAwareQueryBuilder<'a> {
        builder: QueryBuilder<'a, sqlx::Postgres>,
        tenant_id: Uuid,
        where_added: bool,
    }

    impl<'a> TenantAwareQueryBuilder<'a> {
        /// Create new tenant-aware query builder
        pub fn new(base_query: &str, tenant_id: Uuid) -> TenantAwareQueryBuilder<'a> {
            let mut builder = QueryBuilder::new(base_query);
            Self {
                builder,
                tenant_id,
                where_added: false,
            }
        }

        /// Add tenant filter
        pub fn add_tenant_filter(&mut self, tenant_column: &str) -> &mut Self {
            if !self.where_added {
                self.builder.push(" WHERE ");
                self.where_added = true;
            } else {
                self.builder.push(" AND ");
            }

            self.builder.push(tenant_column)
                .push(" = ")
                .push_bind(self.tenant_id);

            self
        }

        /// Add condition
        pub fn add_condition(&mut self, condition: &str) -> &mut Self {
            if !self.where_added {
                self.builder.push(" WHERE ");
                self.where_added = true;
            } else {
                self.builder.push(" AND ");
            }

            self.builder.push(condition);
            self
        }

        /// Add bind parameter
        pub fn bind<T>(&mut self, value: T) -> &mut Self
        where
            T: sqlx::Encode<'_, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send,
        {
            self.builder.push_bind(value);
            self
        }

        /// Build the query
        pub fn build(self) -> sqlx::query::Query<'a, sqlx::Postgres, sqlx::postgres::PgArguments> {
            self.builder.build()
        }

        /// Build query with return type
        pub fn build_query_as<T>(self) -> sqlx::query::QueryAs<'a, sqlx::Postgres, T, sqlx::postgres::PgArguments>
        where
            T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow>,
        {
            self.builder.build_query_as()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_builder() {
        let tenant_id = Uuid::new_v4();
        let mut builder = query_builder::TenantAwareQueryBuilder::new(
            "SELECT * FROM users",
            tenant_id,
        );

        builder.add_tenant_filter("tenant_id")
            .add_condition("status = 'active'");

        // Test that the builder compiles and works
        let _query = builder.build();
    }
}
