// ADX CORE - Token repository for authentication service
// File: backend/services/auth-service/src/repositories/token_repository.rs

use crate::models::{BlacklistedToken, ResetToken, VerificationToken, TokenType};
use crate::repositories::{BaseRepository, TokenRepository};
use crate::errors::{AuthResult, AuthError, map_db_error, map_redis_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc, Duration};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::sync::Arc;
use uuid::Uuid;
use redis::AsyncCommands;
use log::{info, warn, error};

/// PostgreSQL implementation of token repository
pub struct PostgresTokenRepository {
    db: Arc<PgPool>,
    redis: Arc<redis::Client>,
}

impl PostgresTokenRepository {
    pub fn new(db: Arc<PgPool>, redis: Arc<redis::Client>) -> Self {
        Self { db, redis }
    }

    /// Generate blacklist cache key
    fn blacklist_cache_key(&self, token_jti: &str) -> String {
        format!("blacklist:{}", token_jti)
    }

    /// Generate reset token cache key
    fn reset_token_cache_key(&self, token: &str) -> String {
        format!("reset_token:{}", token)
    }

    /// Generate verification token cache key
    fn verification_token_cache_key(&self, token: &str) -> String {
        format!("verification_token:{}", token)
    }

    /// Cache blacklisted token in Redis
    async fn cache_blacklisted_token(&self, token: &BlacklistedToken) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.blacklist_cache_key(&token.jti);
        let ttl = if let Some(expires_at) = token.expires_at {
            let now = Utc::now();
            if expires_at > now {
                (expires_at - now).num_seconds() as usize
            } else {
                60 // 1 minute for already expired tokens
            }
        } else {
            86400 // 24 hours default TTL
        };

        conn.setex::<String, String, ()>(cache_key, "blacklisted".to_string(), ttl)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Check if token is cached as blacklisted
    async fn is_cached_blacklisted(&self, token_jti: &str) -> AuthResult<bool> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.blacklist_cache_key(token_jti);
        let exists: bool = conn.exists(&cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(exists)
    }

    /// Cache reset token
    async fn cache_reset_token(&self, token: &ResetToken) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let token_json = serde_json::to_string(token)
            .map_err(|e| AuthError::InternalError(format!("Token serialization failed: {}", e)))?;

        let cache_key = self.reset_token_cache_key(&token.token);
        let ttl = (token.expires_at - Utc::now()).num_seconds() as usize;

        if ttl > 0 {
            conn.setex::<String, String, ()>(cache_key, token_json, ttl)
                .await
                .map_err(map_redis_error)?;
        }

        Ok(())
    }

    /// Get reset token from cache
    async fn get_cached_reset_token(&self, token: &str) -> AuthResult<Option<ResetToken>> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.reset_token_cache_key(token);
        let cached_data: Option<String> = conn.get(&cache_key)
            .await
            .map_err(map_redis_error)?;

        if let Some(token_json) = cached_data {
            let reset_token: ResetToken = serde_json::from_str(&token_json)
                .map_err(|e| AuthError::InternalError(format!("Token deserialization failed: {}", e)))?;
            Ok(Some(reset_token))
        } else {
            Ok(None)
        }
    }

    /// Remove reset token from cache
    async fn remove_cached_reset_token(&self, token: &str) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.reset_token_cache_key(token);
        conn.del::<String, ()>(cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Cache verification token
    async fn cache_verification_token(&self, token: &VerificationToken) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let token_json = serde_json::to_string(token)
            .map_err(|e| AuthError::InternalError(format!("Token serialization failed: {}", e)))?;

        let cache_key = self.verification_token_cache_key(&token.token);
        let ttl = (token.expires_at - Utc::now()).num_seconds() as usize;

        if ttl > 0 {
            conn.setex::<String, String, ()>(cache_key, token_json, ttl)
                .await
                .map_err(map_redis_error)?;
        }

        Ok(())
    }

    /// Get verification token from cache
    async fn get_cached_verification_token(&self, token: &str) -> AuthResult<Option<VerificationToken>> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.verification_token_cache_key(token);
        let cached_data: Option<String> = conn.get(&cache_key)
            .await
            .map_err(map_redis_error)?;

        if let Some(token_json) = cached_data {
            let verification_token: VerificationToken = serde_json::from_str(&token_json)
                .map_err(|e| AuthError::InternalError(format!("Token deserialization failed: {}", e)))?;
            Ok(Some(verification_token))
        } else {
            Ok(None)
        }
    }

    /// Remove verification token from cache
    async fn remove_cached_verification_token(&self, token: &str) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.verification_token_cache_key(token);
        conn.del::<String, ()>(cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }
}

#[async_trait]
impl BaseRepository for PostgresTokenRepository {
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
impl TokenRepository for PostgresTokenRepository {
    /// Blacklist a token (add to blacklist)
    async fn blacklist_token(
        &self,
        jti: String,
        user_id: Uuid,
        expires_at: Option<DateTime<Utc>>,
        reason: String,
    ) -> AuthResult<()> {
        info!("Blacklisting token with JTI: {}", jti);

        let blacklisted_token = BlacklistedToken {
            id: Uuid::new_v4(),
            jti: jti.clone(),
            user_id,
            token_type: TokenType::AccessToken,
            expires_at,
            reason: Some(reason),
            created_at: Utc::now(),
        };

        sqlx::query!(
            r#"
            INSERT INTO blacklisted_tokens (id, jti, user_id, token_type, expires_at, reason, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (jti) DO NOTHING
            "#,
            blacklisted_token.id,
            blacklisted_token.jti,
            blacklisted_token.user_id,
            blacklisted_token.token_type as _,
            blacklisted_token.expires_at,
            blacklisted_token.reason,
            blacklisted_token.created_at
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache the blacklisted token
        if let Err(e) = self.cache_blacklisted_token(&blacklisted_token).await {
            warn!("Failed to cache blacklisted token: {}", e);
        }

        info!("Token blacklisted successfully: {}", jti);
        Ok(())
    }

    /// Check if token is blacklisted
    async fn is_blacklisted(&self, jti: &str) -> AuthResult<bool> {
        // Check cache first
        if let Ok(is_cached_blacklisted) = self.is_cached_blacklisted(jti).await {
            if is_cached_blacklisted {
                return Ok(true);
            }
        }

        // Check database
        let exists = sqlx::query!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM blacklisted_tokens
                WHERE jti = $1
                AND (expires_at IS NULL OR expires_at > NOW())
            )
            "#,
            jti
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?
        .exists
        .unwrap_or(false);

        // If found in database but not in cache, cache it
        if exists {
            if let Ok(token) = sqlx::query_as!(
                BlacklistedToken,
                r#"
                SELECT id, jti, user_id, token_type AS "token_type: _", expires_at, reason, created_at
                FROM blacklisted_tokens
                WHERE jti = $1
                "#,
                jti
            )
            .fetch_one(&*self.db)
            .await
            .map_err(map_db_error)
            {
                if let Err(e) = self.cache_blacklisted_token(&token).await {
                    warn!("Failed to cache found blacklisted token: {}", e);
                }
            }
        }

        Ok(exists)
    }

    /// Cleanup expired blacklisted tokens
    async fn cleanup_expired_tokens(&self) -> AuthResult<u64> {
        info!("Starting cleanup of expired blacklisted tokens");

        let result = sqlx::query!(
            "DELETE FROM blacklisted_tokens WHERE expires_at IS NOT NULL AND expires_at <= NOW()"
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Cleaned up {} expired blacklisted tokens", result.rows_affected());
        Ok(result.rows_affected())
    }

    /// Store password reset token
    async fn store_reset_token(
        &self,
        user_id: Uuid,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> AuthResult<ResetToken> {
        info!("Storing password reset token for user: {}", user_id);

        let reset_token = ResetToken {
            id: Uuid::new_v4(),
            user_id,
            token: token.clone(),
            expires_at,
            used: false,
            used_at: None,
            created_at: Utc::now(),
        };

        sqlx::query!(
            r#"
            INSERT INTO reset_tokens (id, user_id, token, expires_at, used, used_at, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            reset_token.id,
            reset_token.user_id,
            reset_token.token,
            reset_token.expires_at,
            reset_token.used,
            reset_token.used_at,
            reset_token.created_at
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache the reset token
        if let Err(e) = self.cache_reset_token(&reset_token).await {
            warn!("Failed to cache reset token: {}", e);
        }

        info!("Reset token stored successfully for user: {}", user_id);
        Ok(reset_token)
    }

    /// Get password reset token
    async fn get_reset_token(&self, token: &str) -> AuthResult<ResetToken> {
        // Try cache first
        if let Ok(Some(cached_token)) = self.get_cached_reset_token(token).await {
            if !cached_token.used && cached_token.expires_at > Utc::now() {
                return Ok(cached_token);
            }
        }

        // Fallback to database
        let reset_token = sqlx::query_as!(
            ResetToken,
            r#"
            SELECT id, user_id, token, expires_at, used, used_at, created_at
            FROM reset_tokens
            WHERE token = $1 AND NOT used AND expires_at > NOW()
            "#,
            token
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Update cache
        if let Err(e) = self.cache_reset_token(&reset_token).await {
            warn!("Failed to cache reset token after DB fetch: {}", e);
        }

        Ok(reset_token)
    }

    /// Mark reset token as used
    async fn mark_reset_token_used(&self, token: &str) -> AuthResult<()> {
        let result = sqlx::query!(
            "UPDATE reset_tokens SET used = true, used_at = NOW() WHERE token = $1 AND NOT used",
            token
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::TokenNotFound);
        }

        // Remove from cache
        if let Err(e) = self.remove_cached_reset_token(token).await {
            warn!("Failed to remove reset token from cache: {}", e);
        }

        info!("Reset token marked as used: {}", token);
        Ok(())
    }

    /// Store email verification token
    async fn store_verification_token(
        &self,
        user_id: Uuid,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> AuthResult<VerificationToken> {
        info!("Storing verification token for user: {}", user_id);

        let verification_token = VerificationToken {
            id: Uuid::new_v4(),
            user_id,
            token: token.clone(),
            token_type: TokenType::EmailVerification,
            expires_at,
            used: false,
            used_at: None,
            created_at: Utc::now(),
        };

        sqlx::query!(
            r#"
            INSERT INTO verification_tokens (id, user_id, token, token_type, expires_at, used, used_at, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            verification_token.id,
            verification_token.user_id,
            verification_token.token,
            verification_token.token_type as _,
            verification_token.expires_at,
            verification_token.used,
            verification_token.used_at,
            verification_token.created_at
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache the verification token
        if let Err(e) = self.cache_verification_token(&verification_token).await {
            warn!("Failed to cache verification token: {}", e);
        }

        info!("Verification token stored successfully for user: {}", user_id);
        Ok(verification_token)
    }

    /// Get verification token
    async fn get_verification_token(&self, token: &str) -> AuthResult<VerificationToken> {
        // Try cache first
        if let Ok(Some(cached_token)) = self.get_cached_verification_token(token).await {
            if !cached_token.used && cached_token.expires_at > Utc::now() {
                return Ok(cached_token);
            }
        }

        // Fallback to database
        let verification_token = sqlx::query_as!(
            VerificationToken,
            r#"
            SELECT id, user_id, token, token_type AS "token_type: _", expires_at, used, used_at, created_at
            FROM verification_tokens
            WHERE token = $1 AND NOT used AND expires_at > NOW()
            "#,
            token
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Update cache
        if let Err(e) = self.cache_verification_token(&verification_token).await {
            warn!("Failed to cache verification token after DB fetch: {}", e);
        }

        Ok(verification_token)
    }

    /// Remove verification token (mark as used)
    async fn remove_verification_token(&self, token: &str) -> AuthResult<()> {
        let result = sqlx::query!(
            "UPDATE verification_tokens SET used = true, used_at = NOW() WHERE token = $1 AND NOT used",
            token
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::TokenNotFound);
        }

        // Remove from cache
        if let Err(e) = self.remove_cached_verification_token(token).await {
            warn!("Failed to remove verification token from cache: {}", e);
        }

        info!("Verification token removed: {}", token);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};

    #[tokio::test]
    async fn test_blacklist_token() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresTokenRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let jti = "test_jti_123".to_string();
        let expires_at = Some(Utc::now() + Duration::hours(1));
        let reason = "User logout".to_string();

        repo.blacklist_token(jti.clone(), user.id, expires_at, reason).await.unwrap();

        let is_blacklisted = repo.is_blacklisted(&jti).await.unwrap();
        assert!(is_blacklisted);
    }

    #[tokio::test]
    async fn test_reset_token_flow() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresTokenRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let token = "reset_token_123".to_string();
        let expires_at = Utc::now() + Duration::hours(1);

        // Store reset token
        let stored_token = repo.store_reset_token(user.id, token.clone(), expires_at).await.unwrap();
        assert_eq!(stored_token.token, token);
        assert_eq!(stored_token.user_id, user.id);
        assert!(!stored_token.used);

        // Get reset token
        let retrieved_token = repo.get_reset_token(&token).await.unwrap();
        assert_eq!(retrieved_token.id, stored_token.id);
        assert!(!retrieved_token.used);

        // Mark as used
        repo.mark_reset_token_used(&token).await.unwrap();

        // Should not be able to get used token
        let result = repo.get_reset_token(&token).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_verification_token_flow() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresTokenRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let token = "verification_token_123".to_string();
        let expires_at = Utc::now() + Duration::hours(24);

        // Store verification token
        let stored_token = repo.store_verification_token(user.id, token.clone(), expires_at).await.unwrap();
        assert_eq!(stored_token.token, token);
        assert_eq!(stored_token.user_id, user.id);
        assert!(!stored_token.used);

        // Get verification token
        let retrieved_token = repo.get_verification_token(&token).await.unwrap();
        assert_eq!(retrieved_token.id, stored_token.id);
        assert!(!retrieved_token.used);

        // Remove verification token
        repo.remove_verification_token(&token).await.unwrap();

        // Should not be able to get removed token
        let result = repo.get_verification_token(&token).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_token_expiry() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresTokenRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create expired reset token
        let expired_token = "expired_reset_token".to_string();
        let expires_at = Utc::now() - Duration::hours(1); // Expired 1 hour ago

        repo.store_reset_token(user.id, expired_token.clone(), expires_at).await.unwrap();

        // Should not be able to get expired token
        let result = repo.get_reset_token(&expired_token).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_cleanup_expired_tokens() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresTokenRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create expired blacklisted token
        let jti = "expired_jti_123".to_string();
        let expires_at = Some(Utc::now() - Duration::hours(1));
        let reason = "Test expiry".to_string();

        repo.blacklist_token(jti.clone(), user.id, expires_at, reason).await.unwrap();

        // Run cleanup
        let cleaned_count = repo.cleanup_expired_tokens().await.unwrap();
        assert!(cleaned_count > 0);

        // Token should no longer be blacklisted
        let is_blacklisted = repo.is_blacklisted(&jti).await.unwrap();
        assert!(!is_blacklisted);
    }
}
