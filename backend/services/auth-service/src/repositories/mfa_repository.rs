// ADX CORE - MFA repository for authentication service
// File: backend/services/auth-service/src/repositories/mfa_repository.rs

use crate::models::{MfaConfig, MfaType, MfaStatus, MfaAttempt, MfaBackupCode, CreateMfaConfigRequest, UpdateMfaConfigRequest};
use crate::repositories::{BaseRepository, MfaRepository};
use crate::errors::{AuthResult, AuthError, map_db_error, map_redis_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc, Duration};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::sync::Arc;
use uuid::Uuid;
use redis::AsyncCommands;
use log::{info, warn, error};

/// PostgreSQL implementation of MFA repository
pub struct PostgresMfaRepository {
    db: Arc<PgPool>,
    redis: Arc<redis::Client>,
}

impl PostgresMfaRepository {
    pub fn new(db: Arc<PgPool>, redis: Arc<redis::Client>) -> Self {
        Self { db, redis }
    }

    /// Generate MFA config cache key
    fn mfa_config_cache_key(&self, user_id: Uuid) -> String {
        format!("mfa_config:{}", user_id)
    }

    /// Generate MFA attempt cache key
    fn mfa_attempt_cache_key(&self, user_id: Uuid, attempt_type: &str) -> String {
        format!("mfa_attempts:{}:{}", user_id, attempt_type)
    }

    /// Cache MFA config in Redis
    async fn cache_mfa_config(&self, config: &MfaConfig) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let config_json = serde_json::to_string(config)
            .map_err(|e| AuthError::InternalError(format!("MFA config serialization failed: {}", e)))?;

        let cache_key = self.mfa_config_cache_key(config.user_id);
        conn.setex::<String, String, ()>(cache_key, config_json, 3600) // 1 hour TTL
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Get MFA config from cache
    async fn get_cached_mfa_config(&self, user_id: Uuid) -> AuthResult<Option<MfaConfig>> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.mfa_config_cache_key(user_id);
        let cached_data: Option<String> = conn.get(&cache_key)
            .await
            .map_err(map_redis_error)?;

        if let Some(config_json) = cached_data {
            let config: MfaConfig = serde_json::from_str(&config_json)
                .map_err(|e| AuthError::InternalError(format!("MFA config deserialization failed: {}", e)))?;
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    /// Remove MFA config from cache
    async fn remove_cached_mfa_config(&self, user_id: Uuid) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.mfa_config_cache_key(user_id);
        conn.del::<String, ()>(cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Track MFA attempt in Redis for rate limiting
    async fn track_mfa_attempt(&self, user_id: Uuid, attempt_type: &str) -> AuthResult<()> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.mfa_attempt_cache_key(user_id, attempt_type);
        let _: () = conn.incr(&cache_key, 1)
            .await
            .map_err(map_redis_error)?;

        // Set expiry to 15 minutes
        conn.expire::<String, ()>(cache_key, 900)
            .await
            .map_err(map_redis_error)?;

        Ok(())
    }

    /// Get MFA attempt count from Redis
    async fn get_mfa_attempt_count(&self, user_id: Uuid, attempt_type: &str) -> AuthResult<i32> {
        let mut conn = self.redis
            .get_async_connection()
            .await
            .map_err(map_redis_error)?;

        let cache_key = self.mfa_attempt_cache_key(user_id, attempt_type);
        let count: Option<i32> = conn.get(&cache_key)
            .await
            .map_err(map_redis_error)?;

        Ok(count.unwrap_or(0))
    }
}

#[async_trait]
impl BaseRepository for PostgresMfaRepository {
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
impl MfaRepository for PostgresMfaRepository {
    /// Save MFA configuration
    async fn save_mfa_config(&self, request: CreateMfaConfigRequest) -> AuthResult<MfaConfig> {
        info!("Saving MFA config for user: {}", request.user_id);

        let config = MfaConfig {
            id: Uuid::new_v4(),
            user_id: request.user_id,
            tenant_id: request.tenant_id,
            mfa_type: request.mfa_type,
            secret: request.secret,
            phone_number: request.phone_number,
            backup_codes_generated: false,
            is_verified: false,
            status: MfaStatus::Pending,
            metadata: request.metadata.unwrap_or_default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            verified_at: None,
        };

        let saved_config = sqlx::query_as!(
            MfaConfig,
            r#"
            INSERT INTO mfa_configs (
                id, user_id, tenant_id, mfa_type, secret, phone_number,
                backup_codes_generated, is_verified, status, metadata,
                created_at, updated_at, verified_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            ON CONFLICT (user_id, mfa_type) DO UPDATE SET
                secret = EXCLUDED.secret,
                phone_number = EXCLUDED.phone_number,
                status = EXCLUDED.status,
                metadata = EXCLUDED.metadata,
                updated_at = EXCLUDED.updated_at
            RETURNING
                id, user_id, tenant_id, mfa_type AS "mfa_type: _",
                secret, phone_number, backup_codes_generated, is_verified,
                status AS "status: _", metadata, created_at, updated_at, verified_at
            "#,
            config.id,
            config.user_id,
            config.tenant_id,
            config.mfa_type as _,
            config.secret,
            config.phone_number,
            config.backup_codes_generated,
            config.is_verified,
            config.status as _,
            config.metadata,
            config.created_at,
            config.updated_at,
            config.verified_at
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache the config
        if let Err(e) = self.cache_mfa_config(&saved_config).await {
            warn!("Failed to cache MFA config: {}", e);
        }

        info!("MFA config saved successfully for user: {}", request.user_id);
        Ok(saved_config)
    }

    /// Get MFA configuration for user
    async fn get_mfa_config(&self, user_id: Uuid) -> AuthResult<Option<MfaConfig>> {
        // Try cache first
        if let Ok(Some(cached_config)) = self.get_cached_mfa_config(user_id).await {
            return Ok(Some(cached_config));
        }

        // Fallback to database
        let config = sqlx::query_as!(
            MfaConfig,
            r#"
            SELECT
                id, user_id, tenant_id, mfa_type AS "mfa_type: _",
                secret, phone_number, backup_codes_generated, is_verified,
                status AS "status: _", metadata, created_at, updated_at, verified_at
            FROM mfa_configs
            WHERE user_id = $1 AND status != 'deleted'
            "#,
            user_id
        )
        .fetch_optional(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Cache if found
        if let Some(ref cfg) = config {
            if let Err(e) = self.cache_mfa_config(cfg).await {
                warn!("Failed to cache MFA config after DB fetch: {}", e);
            }
        }

        Ok(config)
    }

    /// Delete MFA configuration
    async fn delete_mfa_config(&self, user_id: Uuid) -> AuthResult<()> {
        let result = sqlx::query!(
            "UPDATE mfa_configs SET status = 'deleted', updated_at = NOW() WHERE user_id = $1",
            user_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::MfaConfigNotFound);
        }

        // Remove from cache
        if let Err(e) = self.remove_cached_mfa_config(user_id).await {
            warn!("Failed to remove MFA config from cache: {}", e);
        }

        // Also delete all backup codes
        sqlx::query!(
            "DELETE FROM mfa_backup_codes WHERE user_id = $1",
            user_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("MFA config deleted for user: {}", user_id);
        Ok(())
    }

    /// Store backup codes
    async fn store_backup_codes(&self, user_id: Uuid, codes: Vec<String>) -> AuthResult<()> {
        info!("Storing {} backup codes for user: {}", codes.len(), user_id);

        // First, delete existing backup codes
        sqlx::query!(
            "DELETE FROM mfa_backup_codes WHERE user_id = $1",
            user_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Insert new backup codes
        for code in codes {
            sqlx::query!(
                r#"
                INSERT INTO mfa_backup_codes (id, user_id, code, used, created_at)
                VALUES ($1, $2, $3, false, NOW())
                "#,
                Uuid::new_v4(),
                user_id,
                code
            )
            .execute(&*self.db)
            .await
            .map_err(map_db_error)?;
        }

        // Update MFA config to mark backup codes as generated
        sqlx::query!(
            "UPDATE mfa_configs SET backup_codes_generated = true, updated_at = NOW() WHERE user_id = $1",
            user_id
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Remove from cache to force refresh
        if let Err(e) = self.remove_cached_mfa_config(user_id).await {
            warn!("Failed to remove MFA config from cache: {}", e);
        }

        info!("Backup codes stored successfully for user: {}", user_id);
        Ok(())
    }

    /// Get backup codes for user
    async fn get_backup_codes(&self, user_id: Uuid) -> AuthResult<Vec<MfaBackupCode>> {
        let codes = sqlx::query_as!(
            MfaBackupCode,
            r#"
            SELECT id, user_id, code, used, used_at, created_at
            FROM mfa_backup_codes
            WHERE user_id = $1
            ORDER BY created_at ASC
            "#,
            user_id
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(codes)
    }

    /// Mark backup code as used
    async fn mark_backup_code_used(&self, user_id: Uuid, code: &str) -> AuthResult<()> {
        let result = sqlx::query!(
            "UPDATE mfa_backup_codes SET used = true, used_at = NOW() WHERE user_id = $1 AND code = $2 AND NOT used",
            user_id,
            code
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        if result.rows_affected() == 0 {
            return Err(AuthError::InvalidBackupCode);
        }

        info!("Backup code marked as used for user: {}", user_id);
        Ok(())
    }

    /// Store MFA attempt for tracking/security
    async fn store_mfa_attempt(&self, attempt: MfaAttempt) -> AuthResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO mfa_attempts (
                id, user_id, tenant_id, mfa_type, ip_address, user_agent,
                success, error_reason, attempt_data, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            Uuid::new_v4(),
            attempt.user_id,
            attempt.tenant_id,
            attempt.mfa_type as _,
            attempt.ip_address,
            attempt.user_agent,
            attempt.success,
            attempt.error_reason,
            attempt.attempt_data,
            attempt.created_at
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        // Track in Redis for rate limiting
        let attempt_type = format!("{:?}", attempt.mfa_type);
        if let Err(e) = self.track_mfa_attempt(attempt.user_id, &attempt_type).await {
            warn!("Failed to track MFA attempt in Redis: {}", e);
        }

        Ok(())
    }

    /// Get recent MFA attempts for user
    async fn get_recent_attempts(&self, user_id: Uuid, hours: i32) -> AuthResult<Vec<MfaAttempt>> {
        let attempts = sqlx::query_as!(
            MfaAttempt,
            r#"
            SELECT
                user_id, tenant_id, mfa_type AS "mfa_type: _",
                ip_address, user_agent, success, error_reason,
                attempt_data, created_at
            FROM mfa_attempts
            WHERE user_id = $1 AND created_at >= NOW() - INTERVAL '%s hours'
            ORDER BY created_at DESC
            "#,
            user_id,
            hours.to_string()
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(attempts)
    }

    /// Cleanup old MFA attempts
    async fn cleanup_old_attempts(&self) -> AuthResult<u64> {
        info!("Starting cleanup of old MFA attempts");

        let result = sqlx::query!(
            "DELETE FROM mfa_attempts WHERE created_at < NOW() - INTERVAL '30 days'"
        )
        .execute(&*self.db)
        .await
        .map_err(map_db_error)?;

        info!("Cleaned up {} old MFA attempts", result.rows_affected());
        Ok(result.rows_affected())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_save_mfa_config() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateMfaConfigRequest {
            user_id: user.id,
            tenant_id: tenant.id,
            mfa_type: MfaType::Totp,
            secret: Some("secret_key_123".to_string()),
            phone_number: None,
            metadata: Some(HashMap::new()),
        };

        let config = repo.save_mfa_config(request).await.unwrap();
        assert_eq!(config.user_id, user.id);
        assert_eq!(config.tenant_id, tenant.id);
        assert_eq!(config.mfa_type, MfaType::Totp);
        assert_eq!(config.status, MfaStatus::Pending);
        assert!(!config.is_verified);
    }

    #[tokio::test]
    async fn test_get_mfa_config() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateMfaConfigRequest {
            user_id: user.id,
            tenant_id: tenant.id,
            mfa_type: MfaType::Sms,
            secret: None,
            phone_number: Some("+1234567890".to_string()),
            metadata: Some(HashMap::new()),
        };

        let saved_config = repo.save_mfa_config(request).await.unwrap();
        let retrieved_config = repo.get_mfa_config(user.id).await.unwrap();

        assert!(retrieved_config.is_some());
        let config = retrieved_config.unwrap();
        assert_eq!(config.id, saved_config.id);
        assert_eq!(config.mfa_type, MfaType::Sms);
        assert_eq!(config.phone_number, Some("+1234567890".to_string()));
    }

    #[tokio::test]
    async fn test_backup_codes_flow() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateMfaConfigRequest {
            user_id: user.id,
            tenant_id: tenant.id,
            mfa_type: MfaType::Totp,
            secret: Some("secret_key_456".to_string()),
            phone_number: None,
            metadata: Some(HashMap::new()),
        };

        repo.save_mfa_config(request).await.unwrap();

        let backup_codes = vec![
            "BACKUP001".to_string(),
            "BACKUP002".to_string(),
            "BACKUP003".to_string(),
        ];

        // Store backup codes
        repo.store_backup_codes(user.id, backup_codes.clone()).await.unwrap();

        // Get backup codes
        let stored_codes = repo.get_backup_codes(user.id).await.unwrap();
        assert_eq!(stored_codes.len(), 3);
        assert!(stored_codes.iter().all(|c| !c.used));

        // Mark one as used
        repo.mark_backup_code_used(user.id, "BACKUP001").await.unwrap();

        // Verify it's marked as used
        let updated_codes = repo.get_backup_codes(user.id).await.unwrap();
        let used_code = updated_codes.iter().find(|c| c.code == "BACKUP001").unwrap();
        assert!(used_code.used);
        assert!(used_code.used_at.is_some());

        // Should not be able to use the same code again
        let result = repo.mark_backup_code_used(user.id, "BACKUP001").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mfa_attempts_tracking() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let attempt = MfaAttempt {
            user_id: user.id,
            tenant_id: tenant.id,
            mfa_type: MfaType::Totp,
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: Some("Test Agent".to_string()),
            success: false,
            error_reason: Some("Invalid code".to_string()),
            attempt_data: Some(HashMap::new()),
            created_at: Utc::now(),
        };

        repo.store_mfa_attempt(attempt).await.unwrap();

        let recent_attempts = repo.get_recent_attempts(user.id, 24).await.unwrap();
        assert_eq!(recent_attempts.len(), 1);
        assert!(!recent_attempts[0].success);
        assert_eq!(recent_attempts[0].error_reason, Some("Invalid code".to_string()));
    }

    #[tokio::test]
    async fn test_delete_mfa_config() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let request = CreateMfaConfigRequest {
            user_id: user.id,
            tenant_id: tenant.id,
            mfa_type: MfaType::Totp,
            secret: Some("secret_key_789".to_string()),
            phone_number: None,
            metadata: Some(HashMap::new()),
        };

        repo.save_mfa_config(request).await.unwrap();

        // Store some backup codes
        let backup_codes = vec!["TEST001".to_string(), "TEST002".to_string()];
        repo.store_backup_codes(user.id, backup_codes).await.unwrap();

        // Delete MFA config
        repo.delete_mfa_config(user.id).await.unwrap();

        // Should not be able to get config
        let config = repo.get_mfa_config(user.id).await.unwrap();
        assert!(config.is_none());

        // Backup codes should also be deleted
        let codes = repo.get_backup_codes(user.id).await.unwrap();
        assert!(codes.is_empty());
    }

    #[tokio::test]
    async fn test_cleanup_old_attempts() {
        let (db, _) = setup_test_db().await;
        let redis = Arc::new(redis::Client::open("redis://localhost:6379").unwrap());
        let repo = PostgresMfaRepository::new(db, redis);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create some test attempts
        for i in 0..5 {
            let attempt = MfaAttempt {
                user_id: user.id,
                tenant_id: tenant.id,
                mfa_type: MfaType::Totp,
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                success: i % 2 == 0,
                error_reason: if i % 2 == 0 { None } else { Some("Test error".to_string()) },
                attempt_data: Some(HashMap::new()),
                created_at: Utc::now(),
            };
            repo.store_mfa_attempt(attempt).await.unwrap();
        }

        // For this test, we'll just verify the cleanup function runs without error
        // In a real scenario, you'd want to insert old records and verify they're deleted
        let cleaned_count = repo.cleanup_old_attempts().await.unwrap();
        // Since we just created the attempts, none should be cleaned up
        assert_eq!(cleaned_count, 0);
    }
}
