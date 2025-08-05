// ADX CORE - Audit repository for authentication service
// File: backend/services/auth-service/src/repositories/audit_repository.rs

use crate::models::{AuditEvent, AuditEventType, AuditLog, SecurityStatistics};
use crate::repositories::{BaseRepository, AuditRepository};
use crate::errors::{AuthResult, AuthError, map_db_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc, Duration};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row, PgRow};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use log::{info, warn, error};

/// PostgreSQL implementation of audit repository
pub struct PostgresAuditRepository {
    db: Arc<PgPool>,
}

impl PostgresAuditRepository {
    pub fn new(db: Arc<PgPool>) -> Self {
        Self { db }
    }

    /// Helper function to serialize event data
    fn serialize_event_data(data: &HashMap<String, JsonValue>) -> AuthResult<JsonValue> {
        serde_json::to_value(data)
            .map_err(|e| AuthError::InternalError(format!("Failed to serialize audit data: {}", e)))
    }

    /// Helper function to build search conditions
    fn build_search_conditions(
        event_types: &Option<Vec<AuditEventType>>,
        user_id: &Option<Uuid>,
        resource_type: &Option<String>,
        start_time: &Option<DateTime<Utc>>,
        end_time: &Option<DateTime<Utc>>,
    ) -> (String, Vec<String>) {
        let mut conditions = Vec::new();
        let mut params = Vec::new();
        let mut param_counter = 1;

        // Base condition for tenant isolation
        conditions.push(format!("tenant_id = ${}", param_counter));
        param_counter += 1;

        if let Some(types) = event_types {
            let type_placeholders: Vec<String> = types.iter()
                .map(|_| {
                    let placeholder = format!("${}", param_counter);
                    param_counter += 1;
                    placeholder
                })
                .collect();
            conditions.push(format!("event_type = ANY(ARRAY[{}])", type_placeholders.join(",")));
            for event_type in types {
                params.push(format!("{:?}", event_type));
            }
        }

        if let Some(uid) = user_id {
            conditions.push(format!("user_id = ${}", param_counter));
            params.push(uid.to_string());
            param_counter += 1;
        }

        if let Some(resource) = resource_type {
            conditions.push(format!("resource_type = ${}", param_counter));
            params.push(resource.clone());
            param_counter += 1;
        }

        if let Some(start) = start_time {
            conditions.push(format!("created_at >= ${}", param_counter));
            params.push(start.to_rfc3339());
            param_counter += 1;
        }

        if let Some(end) = end_time {
            conditions.push(format!("created_at <= ${}", param_counter));
            params.push(end.to_rfc3339());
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
impl BaseRepository for PostgresAuditRepository {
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
impl AuditRepository for PostgresAuditRepository {
    /// Log an audit event
    async fn log_event(&self, event: AuditEvent) -> AuthResult<AuditLog> {
        let event_data = Self::serialize_event_data(&event.event_data)?;
        let metadata = Self::serialize_event_data(&event.metadata)?;

        let audit_log = sqlx::query_as!(
            AuditLog,
            r#"
            INSERT INTO audit_logs (
                id, tenant_id, user_id, event_type, resource_type, resource_id,
                action, event_data, metadata, ip_address, user_agent,
                session_id, correlation_id, severity, success, error_message,
                created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            RETURNING
                id, tenant_id, user_id, event_type AS "event_type: _",
                resource_type, resource_id, action, event_data, metadata,
                ip_address, user_agent, session_id, correlation_id,
                severity AS "severity: _", success, error_message, created_at
            "#,
            Uuid::new_v4(),
            event.tenant_id,
            event.user_id,
            event.event_type as _,
            event.resource_type,
            event.resource_id,
            event.action,
            event_data,
            metadata,
            event.ip_address,
            event.user_agent,
            event.session_id,
            event.correlation_id,
            event.severity as _,
            event.success,
            event.error_message,
            Utc::now()
        )
        .fetch_one(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(audit_log)
    }

    /// Get audit events with pagination
    async fn get_events(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> AuthResult<Vec<AuditLog>> {
        let events = sqlx::query_as!(
            AuditLog,
            r#"
            SELECT
                id, tenant_id, user_id, event_type AS "event_type: _",
                resource_type, resource_id, action, event_data, metadata,
                ip_address, user_agent, session_id, correlation_id,
                severity AS "severity: _", success, error_message, created_at
            FROM audit_logs
            WHERE tenant_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            tenant_id,
            limit,
            offset
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(events)
    }

    /// Search audit events with filters
    async fn search_events(
        &self,
        tenant_id: Uuid,
        event_types: Option<Vec<AuditEventType>>,
        user_id: Option<Uuid>,
        resource_type: Option<String>,
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
        limit: i64,
        offset: i64,
    ) -> AuthResult<Vec<AuditLog>> {
        // Build dynamic query based on filters
        let base_query = r#"
            SELECT
                id, tenant_id, user_id, event_type AS "event_type: _",
                resource_type, resource_id, action, event_data, metadata,
                ip_address, user_agent, session_id, correlation_id,
                severity AS "severity: _", success, error_message, created_at
            FROM audit_logs
        "#;

        let (where_clause, _params) = Self::build_search_conditions(
            &event_types,
            &user_id,
            &resource_type,
            &start_time,
            &end_time,
        );

        let order_limit = format!("ORDER BY created_at DESC LIMIT {} OFFSET {}", limit, offset);
        let full_query = format!("{} {} {}", base_query, where_clause, order_limit);

        // For simplicity, we'll use a basic query with tenant_id filter
        // In a production environment, you'd want to use dynamic query building
        let events = if let Some(uid) = user_id {
            sqlx::query_as!(
                AuditLog,
                r#"
                SELECT
                    id, tenant_id, user_id, event_type AS "event_type: _",
                    resource_type, resource_id, action, event_data, metadata,
                    ip_address, user_agent, session_id, correlation_id,
                    severity AS "severity: _", success, error_message, created_at
                FROM audit_logs
                WHERE tenant_id = $1 AND user_id = $2
                AND ($3::timestamptz IS NULL OR created_at >= $3)
                AND ($4::timestamptz IS NULL OR created_at <= $4)
                ORDER BY created_at DESC
                LIMIT $5 OFFSET $6
                "#,
                tenant_id,
                uid,
                start_time,
                end_time,
                limit,
                offset
            )
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?
        } else {
            sqlx::query_as!(
                AuditLog,
                r#"
                SELECT
                    id, tenant_id, user_id, event_type AS "event_type: _",
                    resource_type, resource_id, action, event_data, metadata,
                    ip_address, user_agent, session_id, correlation_id,
                    severity AS "severity: _", success, error_message, created_at
                FROM audit_logs
                WHERE tenant_id = $1
                AND ($2::timestamptz IS NULL OR created_at >= $2)
                AND ($3::timestamptz IS NULL OR created_at <= $3)
                ORDER BY created_at DESC
                LIMIT $4 OFFSET $5
                "#,
                tenant_id,
                start_time,
                end_time,
                limit,
                offset
            )
            .fetch_all(&*self.db)
            .await
            .map_err(map_db_error)?
        };

        Ok(events)
    }

    /// Get audit events for a specific user
    async fn get_user_events(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> AuthResult<Vec<AuditLog>> {
        let events = sqlx::query_as!(
            AuditLog,
            r#"
            SELECT
                id, tenant_id, user_id, event_type AS "event_type: _",
                resource_type, resource_id, action, event_data, metadata,
                ip_address, user_agent, session_id, correlation_id,
                severity AS "severity: _", success, error_message, created_at
            FROM audit_logs
            WHERE tenant_id = $1 AND user_id = $2
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            tenant_id,
            user_id,
            limit,
            offset
        )
        .fetch_all(&*self.db)
        .await
        .map_err(map_db_error)?;

        Ok(events)
    }

    /// Get security statistics
    async fn get_security_statistics(&self, tenant_id: Uuid) -> AuthResult<SecurityStatistics> {
        // Get various security metrics in parallel
        let (
            total_events,
            failed_logins_24h,
            successful_logins_24h,
            mfa_events_24h,
            password_changes_24h,
            account_lockouts_24h,
            suspicious_activities_24h,
        ) = tokio::try_join!(
            // Total events in last 30 days
            async {
                sqlx::query!(
                    "SELECT COUNT(*) as count FROM audit_logs WHERE tenant_id = $1 AND created_at >= NOW() - INTERVAL '30 days'",
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // Failed logins in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND event_type = 'authentication'
                    AND action = 'login_failed'
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // Successful logins in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND event_type = 'authentication'
                    AND action = 'login_success'
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // MFA events in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND event_type = 'mfa'
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // Password changes in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND event_type = 'user_management'
                    AND action = 'password_change'
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // Account lockouts in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND event_type = 'security'
                    AND action = 'account_locked'
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            },
            // Suspicious activities in last 24 hours
            async {
                sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count FROM audit_logs
                    WHERE tenant_id = $1
                    AND severity = 'high'
                    AND success = false
                    AND created_at >= NOW() - INTERVAL '24 hours'
                    "#,
                    tenant_id
                )
                .fetch_one(&*self.db)
                .await
                .map_err(map_db_error)
                .map(|row| row.count.unwrap_or(0))
            }
        )?;

        // Calculate login success rate
        let total_login_attempts = failed_logins_24h + successful_logins_24h;
        let login_success_rate = if total_login_attempts > 0 {
            (successful_logins_24h as f64 / total_login_attempts as f64) * 100.0
        } else {
            100.0
        };

        Ok(SecurityStatistics {
            total_events: total_events as u64,
            failed_logins_24h: failed_logins_24h as u64,
            successful_logins_24h: successful_logins_24h as u64,
            mfa_events_24h: mfa_events_24h as u64,
            password_changes_24h: password_changes_24h as u64,
            account_lockouts_24h: account_lockouts_24h as u64,
            suspicious_activities_24h: suspicious_activities_24h as u64,
            login_success_rate,
            last_updated: Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{setup_test_db, create_test_user, create_test_tenant};
    use crate::models::{AuditEventSeverity};

    #[tokio::test]
    async fn test_log_audit_event() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresAuditRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        let mut event_data = HashMap::new();
        event_data.insert("action".to_string(), JsonValue::String("test_action".to_string()));

        let mut metadata = HashMap::new();
        metadata.insert("test_key".to_string(), JsonValue::String("test_value".to_string()));

        let event = AuditEvent {
            tenant_id: tenant.id,
            user_id: Some(user.id),
            event_type: AuditEventType::Authentication,
            resource_type: Some("session".to_string()),
            resource_id: Some(Uuid::new_v4()),
            action: "login_success".to_string(),
            event_data,
            metadata,
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: Some("Test Agent".to_string()),
            session_id: Some(Uuid::new_v4()),
            correlation_id: Some(Uuid::new_v4()),
            severity: AuditEventSeverity::Info,
            success: true,
            error_message: None,
        };

        let audit_log = repo.log_event(event).await.unwrap();
        assert_eq!(audit_log.tenant_id, tenant.id);
        assert_eq!(audit_log.user_id, Some(user.id));
        assert_eq!(audit_log.event_type, AuditEventType::Authentication);
        assert_eq!(audit_log.action, "login_success");
    }

    #[tokio::test]
    async fn test_get_events() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresAuditRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create test events
        for i in 0..5 {
            let mut event_data = HashMap::new();
            event_data.insert("index".to_string(), JsonValue::Number(i.into()));

            let event = AuditEvent {
                tenant_id: tenant.id,
                user_id: Some(user.id),
                event_type: AuditEventType::UserManagement,
                resource_type: Some("user".to_string()),
                resource_id: Some(user.id),
                action: format!("test_action_{}", i),
                event_data,
                metadata: HashMap::new(),
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                session_id: Some(Uuid::new_v4()),
                correlation_id: Some(Uuid::new_v4()),
                severity: AuditEventSeverity::Info,
                success: true,
                error_message: None,
            };

            repo.log_event(event).await.unwrap();
        }

        let events = repo.get_events(tenant.id, 10, 0).await.unwrap();
        assert_eq!(events.len(), 5);

        // Test pagination
        let first_page = repo.get_events(tenant.id, 2, 0).await.unwrap();
        let second_page = repo.get_events(tenant.id, 2, 2).await.unwrap();
        assert_eq!(first_page.len(), 2);
        assert_eq!(second_page.len(), 2);
    }

    #[tokio::test]
    async fn test_get_user_events() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresAuditRepository::new(db);

        let tenant = create_test_tenant().await;
        let user1 = create_test_user(tenant.id).await;
        let user2 = create_test_user(tenant.id).await;

        // Create events for user1
        for i in 0..3 {
            let event = AuditEvent {
                tenant_id: tenant.id,
                user_id: Some(user1.id),
                event_type: AuditEventType::Authentication,
                resource_type: Some("session".to_string()),
                resource_id: Some(Uuid::new_v4()),
                action: format!("user1_action_{}", i),
                event_data: HashMap::new(),
                metadata: HashMap::new(),
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                session_id: Some(Uuid::new_v4()),
                correlation_id: Some(Uuid::new_v4()),
                severity: AuditEventSeverity::Info,
                success: true,
                error_message: None,
            };

            repo.log_event(event).await.unwrap();
        }

        // Create events for user2
        for i in 0..2 {
            let event = AuditEvent {
                tenant_id: tenant.id,
                user_id: Some(user2.id),
                event_type: AuditEventType::Authentication,
                resource_type: Some("session".to_string()),
                resource_id: Some(Uuid::new_v4()),
                action: format!("user2_action_{}", i),
                event_data: HashMap::new(),
                metadata: HashMap::new(),
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                session_id: Some(Uuid::new_v4()),
                correlation_id: Some(Uuid::new_v4()),
                severity: AuditEventSeverity::Info,
                success: true,
                error_message: None,
            };

            repo.log_event(event).await.unwrap();
        }

        let user1_events = repo.get_user_events(tenant.id, user1.id, 10, 0).await.unwrap();
        let user2_events = repo.get_user_events(tenant.id, user2.id, 10, 0).await.unwrap();

        assert_eq!(user1_events.len(), 3);
        assert_eq!(user2_events.len(), 2);

        // Verify events belong to correct users
        assert!(user1_events.iter().all(|e| e.user_id == Some(user1.id)));
        assert!(user2_events.iter().all(|e| e.user_id == Some(user2.id)));
    }

    #[tokio::test]
    async fn test_security_statistics() {
        let (db, _) = setup_test_db().await;
        let repo = PostgresAuditRepository::new(db);

        let tenant = create_test_tenant().await;
        let user = create_test_user(tenant.id).await;

        // Create some test events
        let events = vec![
            ("authentication", "login_success", true),
            ("authentication", "login_failed", false),
            ("authentication", "login_success", true),
            ("mfa", "totp_verified", true),
            ("user_management", "password_change", true),
            ("security", "account_locked", false),
        ];

        for (event_type, action, success) in events {
            let event = AuditEvent {
                tenant_id: tenant.id,
                user_id: Some(user.id),
                event_type: match event_type {
                    "authentication" => AuditEventType::Authentication,
                    "mfa" => AuditEventType::Mfa,
                    "user_management" => AuditEventType::UserManagement,
                    "security" => AuditEventType::Security,
                    _ => AuditEventType::System,
                },
                resource_type: Some("test".to_string()),
                resource_id: Some(Uuid::new_v4()),
                action: action.to_string(),
                event_data: HashMap::new(),
                metadata: HashMap::new(),
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: Some("Test Agent".to_string()),
                session_id: Some(Uuid::new_v4()),
                correlation_id: Some(Uuid::new_v4()),
                severity: if success { AuditEventSeverity::Info } else { AuditEventSeverity::High },
                success,
                error_message: None,
            };

            repo.log_event(event).await.unwrap();
        }

        let stats = repo.get_security_statistics(tenant.id).await.unwrap();
        assert!(stats.total_events > 0);
        assert_eq!(stats.successful_logins_24h, 2);
        assert_eq!(stats.failed_logins_24h, 1);
        assert_eq!(stats.mfa_events_24h, 1);
        assert_eq!(stats.password_changes_24h, 1);
        assert_eq!(stats.account_lockouts_24h, 1);
    }
}
