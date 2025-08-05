//! User Repository implementation for ADX CORE Authentication Service
//!
//! This module provides a PostgreSQL-backed implementation of the `UserRepository`
//! trait, handling all data access and persistence for user-related operations.

use async_trait::async_trait;
use sqlx::{postgres::PgRow, PgPool, QueryBuilder, Row};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{
    AuthError, AuthResult, Pagination, Status, User, UserSearchCriteria, UserStatistics,
};
use crate::repositories::{
    errors::map_db_error, query_builder::TenantAwareQueryBuilder, BaseRepository, UserRepository,
};
use crate::services::{
    password_service::PasswordHistory,
    user_service::UserRoleAssignment,
};

/// PostgreSQL implementation of the `UserRepository`
pub struct PostgresUserRepository {
    db: Arc<PgPool>,
}

impl PostgresUserRepository {
    /// Create a new user repository
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BaseRepository for PostgresUserRepository {
    fn get_db(&self) -> &PgPool {
        &self.db
    }

    async fn with_transaction<F, R>(&self, f: F) -> AuthResult<R>
    where
        F: for<'c> FnOnce(
                &mut sqlx::Transaction<'c, sqlx::Postgres>,
            ) -> std::pin::Pin<Box<dyn std::future::Future<Output = AuthResult<R>> + Send + 'c>>
            + Send,
        R: Send,
    {
        let mut tx = self.db.begin().await.map_err(map_db_error)?;
        let result = f(&mut tx).await;
        if result.is_ok() {
            tx.commit().await.map_err(map_db_error)?;
        } else {
            tx.rollback().await.map_err(map_db_error)?;
        }
        result
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    /// Create a new user
    async fn create(&self, user: User) -> AuthResult<User> {
        let created_user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (
                id, tenant_id, created_at, updated_at, created_by, updated_by, version,
                email, username, password_hash, first_name, last_name, display_name, phone, avatar_url,
                language, timezone, status, email_verified, phone_verified, two_factor_enabled, is_locked,
                locked_until, failed_login_attempts, last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json, terms_accepted_at, privacy_accepted_at
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32
            )
            RETURNING
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified,
                phone_verified,
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            "#,
            user.metadata.id,
            user.metadata.tenant_id,
            user.metadata.created_at,
            user.metadata.updated_at,
            user.metadata.created_by,
            user.metadata.updated_by,
            user.metadata.version,
            user.email,
            user.username,
            user.password_hash,
            user.first_name,
            user.last_name,
            user.display_name,
            user.phone,
            user.avatar_url,
            user.language,
            user.timezone,
            user.status as _,
            user.email_verified,
            user.phone_verified,
            user.two_factor_enabled,
            user.is_locked,
            user.locked_until,
            user.failed_login_attempts,
            user.last_login_at,
            user.last_login_ip,
            user.password_changed_at,
            user.must_change_password,
            user.preferences,
            user.metadata_json,
            user.terms_accepted_at,
            user.privacy_accepted_at
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(created_user)
    }

    /// Get user by ID
    async fn get_by_id(&self, tenant_id: Uuid, user_id: Uuid) -> AuthResult<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            "#,
            user_id,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }
            user_id,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }

    /// Get user by email
    async fn get_by_email(&self, tenant_id: Uuid, email: &str) -> AuthResult<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE email = $1 AND tenant_id = $2 AND deleted_at IS NULL
            "#,
            email,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE email = $1 AND tenant_id = $2 AND deleted_at IS NULL
            "#,
            email,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }

    /// Get user by username
    async fn get_by_username(&self, tenant_id: Uuid, username: &str) -> AuthResult<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE username = $1 AND tenant_id = $2 AND deleted_at IS NULL
            "#,
            username,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE username = $1 AND tenant_id = $2 AND deleted_at IS NULL
            "#,
            username,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(user)
    }

    /// Update user
    async fn update(&self, user: User) -> AuthResult<User> {
        let updated_user = sqlx::query_as!(
            User,
            r#"
            UPDATE users
            SET
                updated_at = $1, updated_by = $2, version = version + 1, email = $3,
                username = $4, password_hash = $5, first_name = $6, last_name = $7,
                display_name = $8, phone = $9, avatar_url = $10, language = $11,
                timezone = $12, status = $13, email_verified = $14,
                phone_verified = $15, two_factor_enabled = $16, is_locked = $17,
                locked_until = $18, failed_login_attempts = $19, last_login_at = $20,
                last_login_ip = $21, password_changed_at = $22,
                must_change_password = $23, preferences = $24, metadata_json = $25,
                terms_accepted_at = $26, privacy_accepted_at = $27
            WHERE id = $28 AND tenant_id = $29 AND deleted_at IS NULL
            RETURNING
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            "#,
            user.metadata.updated_at,
            user.metadata.updated_by,
            user.email,
            user.username,
            user.password_hash,
            user.first_name,
            user.last_name,
            user.display_name,
            user.phone,
            user.avatar_url,
            user.language,
            user.timezone,
            user.status as _,
            user.email_verified as _,
            user.phone_verified as _,
            user.two_factor_enabled,
            user.is_locked,
            user.locked_until,
            user.failed_login_attempts,
            user.last_login_at,
            user.last_login_ip,
            user.password_changed_at,
            user.must_change_password,
            user.preferences,
            user.metadata_json,
            user.terms_accepted_at,
            user.privacy_accepted_at,
            user.metadata.id,
            user.metadata.tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(updated_user)
    }
                locked_until = $18, failed_login_attempts = $19,
                last_login_at = $20, last_login_ip = $21,
                password_changed_at = $22, must_change_password = $23,
                preferences = $24, metadata_json = $25
            WHERE id = $26 AND tenant_id = $27 AND version = $28
            RETURNING
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            "#,
            user.metadata.updated_at,
            user.metadata.updated_by,
            user.email,
            user.username,
            user.password_hash,
            user.first_name,
            user.last_name,
            user.display_name,
            user.phone,
            user.avatar_url,
            user.language,
            user.timezone,
            user.status as _,
            user.email_verified as _,
            user.phone_verified as _,
            user.two_factor_enabled,
            user.is_locked,
            user.locked_until,
            user.failed_login_attempts,
            user.last_login_at,
            user.last_login_ip,
            user.password_changed_at,
            user.must_change_password,
            user.preferences,
            user.metadata_json,
            user.metadata.id,
            user.metadata.tenant_id,
            user.metadata.version
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(updated_user)
    }

    /// Delete user (soft delete)
    async fn delete(&self, tenant_id: Uuid, user_id: Uuid) -> AuthResult<()> {
        let result = sqlx::query!(
            "UPDATE users SET deleted_at = NOW(), status = 'deleted' WHERE id = $1 AND tenant_id = $2",
            user_id,
            tenant_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::UserNotFound);
        }

        Ok(())
    }
            user_id,
            tenant_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::UserNotFound);
        }

        Ok(())
    }

    /// Check if user exists by email
    async fn exists_by_email(&self, tenant_id: Uuid, email: &str) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1 AND tenant_id = $2 AND deleted_at IS NULL)",
            email,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }
            email,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }

    /// Check if user exists by username
    async fn exists_by_username(&self, tenant_id: Uuid, username: &str) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE username = $1 AND tenant_id = $2 AND deleted_at IS NULL)",
            username,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }
            username,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }

    /// Search users with criteria and pagination
    async fn search_users(
        &self,
        tenant_id: Uuid,
        criteria: UserSearchCriteria,
        pagination: Pagination,
    ) -> AuthResult<(Vec<User>, u64)> {
        // Build count query
        let mut count_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT count(*) FROM users");
        count_builder.push(" WHERE tenant_id = ").push_bind(tenant_id);
        count_builder.push(" AND deleted_at IS NULL");

        // Build main query
        let mut query_builder: QueryBuilder<sqlx::Postgres> =
            QueryBuilder::new("SELECT * FROM users");
        query_builder.push(" WHERE tenant_id = ").push_bind(tenant_id);
        query_builder.push(" AND deleted_at IS NULL");

        // Apply criteria
        if let Some(query) = &criteria.query {
            let search_term = format!("%{}%", query);
            count_builder.push(" AND (email ILIKE ").push_bind(search_term.clone())
                .push(" OR username ILIKE ").push_bind(search_term.clone())
                .push(" OR display_name ILIKE ").push_bind(search_term.clone())
                .push(")");
            query_builder.push(" AND (email ILIKE ").push_bind(search_term.clone())
                .push(" OR username ILIKE ").push_bind(search_term.clone())
                .push(" OR display_name ILIKE ").push_bind(search_term)
                .push(")");
        }
        if let Some(status) = &criteria.status {
            count_builder.push(" AND status = ").push_bind(status.to_string());
            query_builder.push(" AND status = ").push_bind(status.to_string());
        }
        if let Some(email_verified) = criteria.email_verified {
            count_builder.push(" AND email_verified = ").push_bind(email_verified);
            query_builder.push(" AND email_verified = ").push_bind(email_verified);
        }
        if let Some(two_factor_enabled) = criteria.two_factor_enabled {
            count_builder.push(" AND two_factor_enabled = ").push_bind(two_factor_enabled);
            query_builder.push(" AND two_factor_enabled = ").push_bind(two_factor_enabled);
        }
        if let Some(role) = &criteria.role {
            count_builder.push(" AND id IN (SELECT user_id FROM user_roles ur JOIN roles r ON ur.role_id = r.id WHERE r.name = ").push_bind(role.clone()).push(" AND r.tenant_id = ").push_bind(tenant_id).push(")");
            query_builder.push(" AND id IN (SELECT user_id FROM user_roles ur JOIN roles r ON ur.role_id = r.id WHERE r.name = ").push_bind(role.clone()).push(" AND r.tenant_id = ").push_bind(tenant_id).push(")");
        }
        if let Some(created_after) = criteria.created_after {
            count_builder.push(" AND created_at >= ").push_bind(created_after);
            query_builder.push(" AND created_at >= ").push_bind(created_after);
        }
        if let Some(created_before) = criteria.created_before {
            count_builder.push(" AND created_at <= ").push_bind(created_before);
            query_builder.push(" AND created_at <= ").push_bind(created_before);
        }
        if let Some(last_login_after) = criteria.last_login_after {
            count_builder.push(" AND last_login_at >= ").push_bind(last_login_after);
            query_builder.push(" AND last_login_at >= ").push_bind(last_login_after);
        }
        if let Some(last_login_before) = criteria.last_login_before {
            count_builder.push(" AND last_login_at <= ").push_bind(last_login_before);
            query_builder.push(" AND last_login_at <= ").push_bind(last_login_before);
        }

        // Get total count
        let total: i64 = count_builder
            .build()
            .fetch_one(&*self.db)
            .await
            .map_err(map_db_error)?
            .get(0);

        if total == 0 {
            return Ok((vec![], 0));
        }

        // Add sorting and pagination
        query_builder
            .push(" ORDER BY created_at DESC LIMIT ")
            .push_bind(pagination.limit as i64)
            .push(" OFFSET ")
            .push_bind(pagination.offset as i64);

        let users = query_builder
            .build_query_as::<User>()
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?;

        Ok((users, total as u64))

        // Apply pagination
        query_builder.push(" ORDER BY created_at DESC");
        query_builder
            .push(" LIMIT ")
            .push_bind(pagination.limit() as i64);
        query_builder
            .push(" OFFSET ")
            .push_bind(pagination.offset() as i64);

        let users: Vec<User> = query_builder
            .build_query_as()
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?;

        Ok((users, total as u64))
    }

    /// Search users by query string
    async fn search_by_query(
        &self,
        tenant_id: Uuid,
        query: &str,
        pagination: Pagination,
    ) -> AuthResult<Vec<User>> {
        let search_term = format!("%{}%", query);
        let users = sqlx::query_as!(
            User,
            r#"
            SELECT
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE
                tenant_id = $1 AND deleted_at IS NULL
                AND (email ILIKE $2 OR username ILIKE $2 OR display_name ILIKE $2)
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            tenant_id,
            search_term,
            pagination.limit as i64,
            pagination.offset as i64
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(users)
    }
        query: &str,
        limit: usize,
    ) -> AuthResult<Vec<User>> {
        let users = sqlx::query_as!(
            User,
            r#"
            SELECT
                id, tenant_id, created_at, updated_at, created_by, updated_by,
                deleted_at, version, email, username, password_hash, first_name,
                last_name, display_name, phone, avatar_url, language, timezone,
                status AS "status: _",
                email_verified AS "email_verified: _",
                phone_verified AS "phone_verified: _",
                two_factor_enabled, is_locked, locked_until, failed_login_attempts,
                last_login_at, last_login_ip, password_changed_at,
                must_change_password, preferences, metadata_json,
                terms_accepted_at, privacy_accepted_at
            FROM users
            WHERE tenant_id = $1 AND deleted_at IS NULL
            AND (email ILIKE $2 OR username ILIKE $2 OR display_name ILIKE $2)
            LIMIT $3
            "#,
            tenant_id,
            format!("%{}%", query),
            limit as i64
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(users)
    }

    /// Get user statistics
    async fn get_user_statistics(&self, tenant_id: Uuid) -> AuthResult<UserStatistics> {
        let stats = sqlx::query_as!(
            UserStatistics,
            r#"
            SELECT
                COUNT(*) AS "total_users!",
                COALESCE(SUM(CASE WHEN status = 'active' THEN 1 ELSE 0 END), 0) AS "active_users!",
                COALESCE(SUM(CASE WHEN status = 'inactive' THEN 1 ELSE 0 END), 0) AS "inactive_users!",
                COALESCE(SUM(CASE WHEN email_verified THEN 1 ELSE 0 END), 0) AS "verified_users!",
                COALESCE(SUM(CASE WHEN two_factor_enabled THEN 1 ELSE 0 END), 0) AS "two_factor_users!",
                COALESCE(SUM(CASE WHEN is_locked THEN 1 ELSE 0 END), 0) AS "locked_users!",
                COALESCE(SUM(CASE WHEN created_at >= date_trunc('month', NOW()) THEN 1 ELSE 0 END), 0) AS "new_users_this_month!",
                COALESCE(SUM(CASE WHEN last_login_at >= date_trunc('day', NOW()) THEN 1 ELSE 0 END), 0) AS "users_logged_in_today!"
            FROM users
            WHERE tenant_id = $1 AND deleted_at IS NULL
            "#,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(stats)
    }
            r#"
            SELECT
                count(*) AS total_users,
                count(*) FILTER (WHERE status = 'active') AS active_users,
                count(*) FILTER (WHERE status = 'inactive') AS inactive_users,
                count(*) FILTER (WHERE email_verified = 'verified') AS verified_users,
                count(*) FILTER (WHERE two_factor_enabled = true) AS two_factor_users,
                count(*) FILTER (WHERE is_locked = true OR locked_until > NOW()) AS locked_users,
                count(*) FILTER (WHERE created_at >= date_trunc('month', NOW())) AS new_users_this_month,
                count(*) FILTER (WHERE last_login_at >= date_trunc('day', NOW())) AS users_logged_in_today
            FROM users
            WHERE tenant_id = $1 AND deleted_at IS NULL
            "#,
            tenant_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(stats)
    }

    /// Get password history for user
    async fn get_password_history(
        &self,
        user_id: Uuid,
        limit: usize,
    ) -> AuthResult<Vec<PasswordHistory>> {
        let history = sqlx::query_as!(
            PasswordHistory,
            r#"
            SELECT
                id, user_id, password_hash, created_at, created_by
            FROM password_history
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
            user_id,
            limit as i64
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(history)
    }

    /// Assign role to user
    async fn assign_role(&self, user_id: Uuid, role_id: Uuid, assigned_by: Uuid) -> AuthResult<()> {
        sqlx::query!(
            "INSERT INTO user_roles (user_id, role_id, assigned_by) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            user_id,
            role_id,
            assigned_by
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    /// Remove role from user
    async fn remove_role(&self, user_id: Uuid, role_id: Uuid) -> AuthResult<()> {
        sqlx::query!(
            "DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2",
            user_id,
            role_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    /// Check if user has role
    async fn has_role(&self, user_id: Uuid, role_id: Uuid) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM user_roles WHERE user_id = $1 AND role_id = $2)",
            user_id,
            role_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);
        Ok(exists)
    }

    /// Get user roles
    async fn get_user_roles(
        &self,
        user_id: Uuid,
    ) -> AuthResult<Vec<UserRoleAssignment>> {
        let roles = sqlx::query_as!(
            UserRoleAssignment,
            r#"
            SELECT ur.user_id, ur.role_id, r.name as role_name, ur.created_at as assigned_at, ur.assigned_by, r.status = 'active' as is_active
            FROM user_roles ur
            JOIN roles r ON ur.role_id = r.id
            WHERE ur.user_id = $1
            "#,
            user_id
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;
        Ok(roles)
    }

    /// Get user permissions (aggregated from roles)
    async fn get_user_permissions(&self, user_id: Uuid) -> AuthResult<Vec<String>> {
        let permissions = sqlx::query!(
            r#"
            SELECT DISTINCT p.name
            FROM permissions p
            JOIN role_permissions rp ON p.id = rp.permission_id
            JOIN user_roles ur ON rp.role_id = ur.role_id
            WHERE ur.user_id = $1
            "#,
            user_id
        )
        .map(|row: PgRow| row.get("name"))
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;
        Ok(permissions)
    }

    /// Check if user has permission
    async fn has_permission(&self, user_id: Uuid, permission: &str) -> AuthResult<bool> {
        let exists = sqlx::query!(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM permissions p
                JOIN role_permissions rp ON p.id = rp.permission_id
                JOIN user_roles ur ON rp.role_id = ur.role_id
                WHERE ur.user_id = $1 AND p.name = $2
            )
            "#,
            user_id,
            permission
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);
        Ok(exists)
    }
}
