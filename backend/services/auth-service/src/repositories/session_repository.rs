// ADX CORE - Session data repository
// File: backend/services/auth-service/src/repositories/session_repository.rs

use crate::models::{Session, SessionStatus, CreateSessionRequest, UpdateSessionRequest};
use crate::repositories::{BaseRepository, SessionRepository};
use crate::errors::{AuthResult, AuthError, map_db_error, map_redis_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc, Duration};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::sync::Arc;
use uuid::Uuid;
use redis::AsyncCommands;
use log::{info, warn, error};

/// PostgreSQL implementation of session repository
pub struct PostgresSessionRepository {
    db: Arc<PgPool>,
    redis: Arc<redis::Client>,
}

impl PostgresSessionRepository {
    pub fn new(db: Arc<PgPool>, redis: Arc<redis::Client>) -> Self {
        Self { db, redis }
    }

    /// Generate session cache key
    fn session_cache_key(&self, session_id: &str) -> String {
        format!("session:{}", session_id)
    }

    /// Generate user sessions cache key
    fn user_sessions_cache_key(&self, user_id: Uuid) -> String {
        format!("user_sessions:{}", user_id)
    }

    /// Cache session in Redis
    async fn cache_session(&self, session: &Session) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let session_json = serde_json::to_string(session)
            .map_err(|e| AuthError::InternalError(format!("Session serialization failed: {}", e)))?;

        let cache_key = self.session_cache_key(&session.token);
        let ttl = if let Some(expires_at) = session.expires_at {
            let now = Utc::now();
            if expires_at > now {
                (expires_at - now).num_seconds() as usize
            } else {
                60 // 1 minute for expired sessions (for grace period)
            }
        } else {
            86400 // 24 hours default TTL
        };

        conn.setex::<String, String, ()>(cache_key, session_json, ttl)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Get session from cache
    async fn get_cached_session(&self, session_token: &str) -> AuthResult<Option<Session>> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.session_cache_key(session_token);
        let cached_data: Option<String> = conn.get(&cache_key)
            .await
            .map_err(map_redis_error)?;

        if let Some(session_json) = cached_data {
            let session: Session = serde_json::from_str(&session_json)
                .map_err(|e| AuthError::InternalError(format!("Session deserialization failed: {}", e)))?;
            Ok(Some(session))
        } else {
            Ok(None)
        }
    }

    /// Remove session from cache
    async fn remove_cached_session(&self, session_token: &str) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.session_cache_key(session_token);
        conn.del::<String, ()>(cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Invalidate user sessions cache
    async fn invalidate_user_sessions_cache(&self, user_id: Uuid) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.user_sessions_cache_key(user_id);
        conn.del::<String, ()>(cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }
}

#[async_trait]
impl BaseRepository for PostgresSessionRepository {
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
impl SessionRepository for PostgresSessionRepository {
    /// Create a new session
    async fn create(&self, request: CreateSessionRequest) -> AuthResult<Session> {
        info!("Creating session for user: {}", request.user_id);

        let session = Session {
            id: Uuid::new_v4(),
            token: request.token,
            user_id: request.user_id,
            tenant_id: request.tenant_id,
            ip_address: request.ip_address,
            user_agent: request.user_agent,
            device_info: request.device_info,
            location_info: request.location_info,
            status: SessionStatus::Active,
            expires_at: request.expires_at,
            last_activity_at: Utc::now(),
            metadata: request.metadata.unwrap_or_default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let created_session = sqlx::query_as!(
            Session,
            r#"
            INSERT INTO sessions (
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status, expires_at,
                last_activity_at, metadata, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            RETURNING
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status AS "status: _",
                expires_at, last_activity_at, metadata, created_at, updated_at
            "#,
            session.id,
            session.token,
            session.user_id,
            session.tenant_id,
            session.ip_address,
            session.user_agent,
            session.device_info,
            session.location_info,
            session.status as _,
            session.expires_at,
            session.last_activity_at,
            session.metadata,
            session.created_at,
            session.updated_at
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache the session
        if let Err(e) = self.cache_session(&created_session).await {
            warn!("Failed to cache session {}: {}", created_session.id, e);
        }

        // Invalidate user sessions cache
        if let Err(e) = self.invalidate_user_sessions_cache(created_session.user_id).await {
            warn!("Failed to invalidate user sessions cache: {}", e);
        }

        info!("Session created successfully: {}", created_session.id);
        Ok(created_session)
    }

    /// Get session by ID
    async fn get_by_id(&self, session_id: Uuid) -> AuthResult<Session> {
        let session = sqlx::query_as!(
            Session,
            r#"
            SELECT
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status AS "status: _",
                expires_at, last_activity_at, metadata, created_at, updated_at
            FROM sessions
            WHERE id = $1 AND status != 'deleted'
            "#,
            session_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(session)
    }

    /// Get session by token
    async fn get_by_token(&self, token: &str) -> AuthResult<Session> {
        // Try cache first
        if let Ok(Some(cached_session)) = self.get_cached_session(token).await {
            // Verify session is still valid and not expired
            if cached_session.status == SessionStatus::Active {
                if let Some(expires_at) = cached_session.expires_at {
                    if expires_at > Utc::now() {
                        return Ok(cached_session);
                    }
                } else {
                    return Ok(cached_session);
                }
            }
        }

        // Fallback to database
        let session = sqlx::query_as!(
            Session,
            r#"
            SELECT
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status AS "status: _",
                expires_at, last_activity_at, metadata, created_at, updated_at
            FROM sessions
            WHERE token = $1 AND status = 'active'
            AND (expires_at IS NULL OR expires_at > NOW())
            "#,
            token
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Update cache
        if let Err(e) = self.cache_session(&session).await {
            warn!("Failed to cache session after DB fetch: {}", e);
        }

        Ok(session)
    }

    /// Update session
    async fn update(&self, session_id: Uuid, update: UpdateSessionRequest) -> AuthResult<Session> {
        let now = Utc::now();

        let updated_session = sqlx::query_as!(
            Session,
            r#"
            UPDATE sessions SET
                ip_address = COALESCE($2, ip_address),
                user_agent = COALESCE($3, user_agent),
                device_info = COALESCE($4, device_info),
                location_info = COALESCE($5, location_info),
                status = COALESCE($6, status),
                expires_at = COALESCE($7, expires_at),
                last_activity_at = COALESCE($8, last_activity_at),
                metadata = COALESCE($9, metadata),
                updated_at = $10
            WHERE id = $1 AND status != 'deleted'
            RETURNING
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status AS "status: _",
                expires_at, last_activity_at, metadata, created_at, updated_at
            "#,
            session_id,
            update.ip_address,
            update.user_agent,
            update.device_info,
            update.location_info,
            update.status.map(|s| s as _),
            update.expires_at,
            update.last_activity_at,
            update.metadata,
            now
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Update cache
        if let Err(e) = self.cache_session(&updated_session).await {
            warn!("Failed to update cached session: {}", e);
        }

        // If status changed, invalidate user sessions cache
        if update.status.is_some() {
            if let Err(e) = self.invalidate_user_sessions_cache(updated_session.user_id).await {
                warn!("Failed to invalidate user sessions cache: {}", e);
            }
        }

        Ok(updated_session)
    }

    /// Delete (invalidate) session
    async fn delete(&self, session_id: Uuid) -> AuthResult<()> {
        let session = self.get_by_id(session_id).await?;

        let result = sqlx::query!(
            "UPDATE sessions SET status = 'revoked', updated_at = NOW() WHERE id = $1",
            session_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::SessionNotFound);
        }

        // Remove from cache
        if let Err(e) = self.remove_cached_session(&session.token).await {
            warn!("Failed to remove session from cache: {}", e);
        }

        // Invalidate user sessions cache
        if let Err(e) = self.invalidate_user_sessions_cache(session.user_id).await {
            warn!("Failed to invalidate user sessions cache: {}", e);
        }

        info!("Session deleted: {}", session_id);
        Ok(())
    }

    /// Get all sessions for a user
    async fn get_user_sessions(&self, user_id: Uuid) -> AuthResult<Vec<Session>> {
        let sessions = sqlx::query_as!(
            Session,
            r#"
            SELECT
                id, token, user_id, tenant_id, ip_address, user_agent,
                device_info, location_info, status AS "status: _",
                expires_at, last_activity_at, metadata, created_at, updated_at
            FROM sessions
            WHERE user_id = $1 AND status IN ('active', 'expired')
            ORDER BY last_activity_at DESC
            "#,
            user_id
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(sessions)
    }

    /// Delete all sessions for a user
    async fn delete_user_sessions(&self, user_id: Uuid) -> AuthResult<u64> {
        // Get all active sessions for cache cleanup
        let sessions = sqlx::query!(
            "SELECT token FROM sessions WHERE user_id = $1 AND status = 'active'",
            user_id
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        let result = sqlx::query!(
            "UPDATE sessions SET status = 'revoked', updated_at = NOW() WHERE user_id = $1 AND status = 'active'",
            user_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Remove sessions from cache
        for session in sessions {
            if let Err(e) = self.remove_cached_session(&session.token).await {
                warn!("Failed to remove session from cache: {}", e);
            }
        }

        // Invalidate user sessions cache
        if let Err(e) = self.invalidate_user_sessions_cache(user_id).await {
            warn!("Failed to invalidate user sessions cache: {}", e);
        }

        info!("Deleted {} sessions for user: {}", result.rows_affected(), user_id);
        Ok(result.rows_affected())
    }

    /// Get count of active sessions for a user
    async fn get_active_sessions_count(&self, user_id: Uuid) -> AuthResult<i64> {
        let count = sqlx::query!(
            r#"
            SELECT COUNT(*) as count
            FROM sessions
            WHERE user_id = $1
            AND status = 'active'
            AND (expires_at IS NULL OR expires_at > NOW())
            "#,
            user_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .count
        .unwrap_or(0);

        Ok(count)
    }

    /// Cleanup expired sessions
    async fn cleanup_expired_sessions(&self) -> AuthResult<u64> {
        info!("Starting expired sessions cleanup");

        // Get expired sessions for cache cleanup
        let expired_sessions = sqlx::query!(
            r#"
            SELECT token FROM sessions
            WHERE status = 'active'
            AND expires_at IS NOT NULL
            AND expires_at <= NOW()
            "#
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        let result = sqlx::query!(
            r#"
            UPDATE sessions
            SET status = 'expired', updated_at = NOW()
            WHERE status = 'active'
            AND expires_at IS NOT NULL
            AND expires_at <= NOW()
            "#
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Remove expired sessions from cache
        for session in expired_sessions {
            if let Err(e) = self.remove_cached_session(&session.token).await {
                warn!("Failed to remove expired session from cache: {}", e);
            }
        }

        // Also cleanup very old expired/revoked sessions (older than 30 days)
        let cleanup_result = sqlx::query!(
            r#"
            DELETE FROM sessions
            WHERE status IN ('expired', 'revoked', 'deleted')
            AND updated_at < NOW() - INTERVAL '30 days'
            "#
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        let total_cleaned = result.rows_affected() + cleanup_result.rows_affected();
        info!("Cleaned up {} expired/old sessions", total_cleaned);
        Ok(total_cleaned)
    }

    /// Check if session exists
    async fn exists(&self, session_id: Uuid) -> AuthResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM sessions WHERE id = $1 AND status = 'active')",
            session_id
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        Ok(exists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_create_session() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresSessionRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateSessionRequest {
            token: "test_session_token".to_string(),
            user_id: user.id,
            tenant_id: tenant.id,
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: Some("Test Agent".to_string()),
            device_info: Some(HashMap::new()),
            location_info: Some(HashMap::new()),
            expires_at: Some(Utc::now() + Duration::hours(24)),
            metadata: None,
        };

        let session = repo.create(request).await.unwrap();
        assert_eq!(session.user_id, user.id);
        assert_eq!(session.tenant_id, tenant.id);
        assert_eq!(session.status, SessionStatus::Active);
    }

    #[tokio::test]
    async fn test_get_session_by_token() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresSessionRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateSessionRequest {
            token: "test_session_token_2".to_string(),
            user_id: user.id,
            tenant_id: tenant.id,
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: Some("Test Agent".to_string()),
            device_info: None,
            location_info: None,
            expires_at: Some(Utc::now() + Duration::hours(24)),
            metadata: None,
        };

        let created_session = repo.create(request).await.unwrap();
        let retrieved_session = repo.get_by_token(&created_session.token).await.unwrap();

        assert_eq!(created_session.id, retrieved_session.id);
        assert_eq!(created_session.token, retrieved_session.token);
    }

    #[tokio::test]
    async fn test_session_cleanup() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresSessionRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create expired session
        let request = CreateSessionRequest {
            token: "expired_session_token".to_string(),
            user_id: user.id,
            tenant_id: tenant.id,
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: Some("Test Agent".to_string()),
            device_info: None,
            location_info: None,
            expires_at: Some(Utc::now() - Duration::hours(1)), // Expired 1 hour ago
            metadata: None,
        };

        repo.create(request).await.unwrap();

        // Run cleanup
        let cleaned_count = repo.cleanup_expired_sessions().await.unwrap();
        assert!(cleaned_count > 0);
    }

    #[tokio::test]
    async fn test_delete_user_sessions() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresSessionRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create multiple sessions
        for i in 0..3 {
            let request = CreateSessionRequest {
                token: format!("session_token_{}", i),
                user_id: user.id,
                tenant_id: tenant.id,
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                device_info: None,
                location_info: None,
                expires_at: Some(Utc::now() + Duration::hours(24)),
                metadata: None,
            };
            repo.create(request).await.unwrap();
        }

        let deleted_count = repo.delete_user_sessions(user.id).await.unwrap();
        assert_eq!(deleted_count, 3);

        let remaining_sessions = repo.get_user_sessions(user.id).await.unwrap();
        assert!(remaining_sessions.iter().all(|s| s.status == SessionStatus::Revoked));
    }
}
