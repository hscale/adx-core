//! Metrics Repository
//!
//! Handles database operations for performance metrics and monitoring data.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc, Duration};
use sqlx::{PgPool, Row};
use uuid::Uuid;
use std::collections::HashMap;

/// Metrics data point
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MetricPoint {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub metric_name: String,
    pub metric_value: f64,
    pub labels: HashMap<String, String>,
    pub timestamp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Aggregated metrics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AggregatedMetric {
    pub metric_name: String,
    pub labels: HashMap<String, String>,
    pub count: i64,
    pub sum: f64,
    pub avg: f64,
    pub min: f64,
    pub max: f64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

/// Performance statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PerformanceStats {
    pub workflow_executions_per_hour: f64,
    pub avg_execution_duration_ms: f64,
    pub success_rate: f64,
    pub error_rate: f64,
    pub active_workflows: i64,
    pub queued_workflows: i64,
    pub resource_utilization: HashMap<String, f64>,
}

/// Alert condition
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AlertCondition {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub metric_name: String,
    pub condition_type: String, // "threshold", "rate", "anomaly"
    pub threshold_value: Option<f64>,
    pub operator: String, // "gt", "lt", "eq", "ne"
    pub time_window_minutes: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// System health metrics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemHealth {
    pub timestamp: DateTime<Utc>,
    pub database_status: String,
    pub temporal_status: String,
    pub redis_status: Option<String>,
    pub workflow_service_status: String,
    pub memory_usage_percent: f64,
    pub cpu_usage_percent: f64,
    pub disk_usage_percent: f64,
    pub network_latency_ms: f64,
}

/// Repository for metrics database operations
#[derive(Clone)]
pub struct MetricsRepository {
    pool: PgPool,
}

impl MetricsRepository {
    /// Create a new metrics repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Record a metric data point
    pub async fn record_metric(
        &self,
        tenant_id: Uuid,
        metric_name: &str,
        value: f64,
        labels: HashMap<String, String>,
        timestamp: Option<DateTime<Utc>>,
    ) -> Result<MetricPoint> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let timestamp = timestamp.unwrap_or(now);

        let row = sqlx::query!(
            r#"
            INSERT INTO workflow_metrics (
                id, tenant_id, metric_name, metric_value, labels, timestamp, created_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
            id,
            tenant_id,
            metric_name,
            value,
            serde_json::to_value(&labels)?,
            timestamp,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to record metric")?;

        Ok(MetricPoint {
            id: row.id,
            tenant_id: row.tenant_id,
            metric_name: row.metric_name,
            metric_value: row.metric_value,
            labels: serde_json::from_value(row.labels).unwrap_or_default(),
            timestamp: row.timestamp,
            created_at: row.created_at,
        })
    }

    /// Get metrics for a time range
    pub async fn get_metrics(
        &self,
        tenant_id: Uuid,
        metric_name: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        labels: Option<HashMap<String, String>>,
    ) -> Result<Vec<MetricPoint>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            "SELECT * FROM workflow_metrics WHERE tenant_id = "
        );
        query_builder.push_bind(tenant_id);
        query_builder.push(" AND metric_name = ");
        query_builder.push_bind(metric_name);
        query_builder.push(" AND timestamp BETWEEN ");
        query_builder.push_bind(start_time);
        query_builder.push(" AND ");
        query_builder.push_bind(end_time);

        if let Some(labels) = labels {
            if !labels.is_empty() {
                query_builder.push(" AND labels @> ");
                query_builder.push_bind(serde_json::to_value(&labels)?);
            }
        }

        query_builder.push(" ORDER BY timestamp ASC");

        let query = query_builder.build();
        let rows = query.fetch_all(&self.pool).await
            .context("Failed to get metrics")?;

        let mut metrics = Vec::new();
        for row in rows {
            metrics.push(MetricPoint {
                id: row.try_get("id")?,
                tenant_id: row.try_get("tenant_id")?,
                metric_name: row.try_get("metric_name")?,
                metric_value: row.try_get("metric_value")?,
                labels: serde_json::from_value(row.try_get("labels")?).unwrap_or_default(),
                timestamp: row.try_get("timestamp")?,
                created_at: row.try_get("created_at")?,
            });
        }

        Ok(metrics)
    }

    /// Get aggregated metrics for a time range
    pub async fn get_aggregated_metrics(
        &self,
        tenant_id: Uuid,
        metric_name: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        group_by_labels: Vec<String>,
    ) -> Result<Vec<AggregatedMetric>> {
        let mut group_by_sql = String::new();
        if !group_by_labels.is_empty() {
            for (i, label) in group_by_labels.iter().enumerate() {
                if i > 0 {
                    group_by_sql.push_str(", ");
                }
                group_by_sql.push_str(&format!("labels->>'{}' as {}", label, label));
            }
        }

        let sql = if group_by_labels.is_empty() {
            format!(
                r#"
                SELECT
                    metric_name,
                    '{{}}' as labels,
                    COUNT(*) as count,
                    SUM(metric_value) as sum,
                    AVG(metric_value) as avg,
                    MIN(metric_value) as min,
                    MAX(metric_value) as max
                FROM workflow_metrics
                WHERE tenant_id = $1 AND metric_name = $2
                AND timestamp BETWEEN $3 AND $4
                GROUP BY metric_name
                "#
            )
        } else {
            format!(
                r#"
                SELECT
                    metric_name,
                    json_build_object({}) as labels,
                    COUNT(*) as count,
                    SUM(metric_value) as sum,
                    AVG(metric_value) as avg,
                    MIN(metric_value) as min,
                    MAX(metric_value) as max
                FROM workflow_metrics
                WHERE tenant_id = $1 AND metric_name = $2
                AND timestamp BETWEEN $3 AND $4
                GROUP BY metric_name, {}
                "#,
                group_by_labels.iter()
                    .map(|l| format!("'{}', labels->>'{}'" , l, l))
                    .collect::<Vec<_>>()
                    .join(", "),
                group_by_labels.iter()
                    .map(|l| format!("labels->>'{}'" , l))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };

        let rows = sqlx::query(&sql)
            .bind(tenant_id)
            .bind(metric_name)
            .bind(start_time)
            .bind(end_time)
            .fetch_all(&self.pool)
            .await
            .context("Failed to get aggregated metrics")?;

        let mut aggregated = Vec::new();
        for row in rows {
            aggregated.push(AggregatedMetric {
                metric_name: row.try_get("metric_name")?,
                labels: serde_json::from_value(row.try_get("labels")?).unwrap_or_default(),
                count: row.try_get("count")?,
                sum: row.try_get("sum")?,
                avg: row.try_get("avg")?,
                min: row.try_get("min")?,
                max: row.try_get("max")?,
                period_start: start_time,
                period_end: end_time,
            });
        }

        Ok(aggregated)
    }

    /// Get performance statistics
    pub async fn get_performance_stats(
        &self,
        tenant_id: Uuid,
        time_window_hours: i32,
    ) -> Result<PerformanceStats> {
        let start_time = Utc::now() - Duration::hours(time_window_hours as i64);
        let end_time = Utc::now();

        // Get workflow execution metrics
        let execution_stats = sqlx::query!(
            r#"
            SELECT
                COUNT(*) as total_executions,
                COUNT(CASE WHEN status = 1 THEN 1 END) as successful_executions,
                COUNT(CASE WHEN status = 2 THEN 1 END) as failed_executions,
                AVG(duration_ms) as avg_duration_ms
            FROM workflow_executions
            WHERE tenant_id = $1 AND started_at BETWEEN $2 AND $3
            "#,
            tenant_id,
            start_time,
            end_time
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get execution stats")?;

        // Get active and queued workflow counts
        let active_stats = sqlx::query!(
            r#"
            SELECT
                COUNT(CASE WHEN status = 0 THEN 1 END) as running_workflows,
                COUNT(CASE WHEN status = 4 THEN 1 END) as queued_workflows
            FROM workflow_executions
            WHERE tenant_id = $1 AND completed_at IS NULL
            "#,
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get active stats")?;

        let total_executions = execution_stats.total_executions.unwrap_or(0) as f64;
        let successful_executions = execution_stats.successful_executions.unwrap_or(0) as f64;
        let failed_executions = execution_stats.failed_executions.unwrap_or(0) as f64;

        let success_rate = if total_executions > 0.0 {
            successful_executions / total_executions
        } else {
            0.0
        };

        let error_rate = if total_executions > 0.0 {
            failed_executions / total_executions
        } else {
            0.0
        };

        let executions_per_hour = total_executions / time_window_hours as f64;

        // Get resource utilization metrics (if available)
        let resource_metrics = self.get_metrics(
            tenant_id,
            "system.resource_usage",
            start_time,
            end_time,
            None
        ).await.unwrap_or_default();

        let mut resource_utilization = HashMap::new();
        for metric in resource_metrics {
            if let Some(resource_type) = metric.labels.get("resource") {
                resource_utilization.insert(resource_type.clone(), metric.metric_value);
            }
        }

        Ok(PerformanceStats {
            workflow_executions_per_hour: executions_per_hour,
            avg_execution_duration_ms: execution_stats.avg_duration_ms.unwrap_or(0.0),
            success_rate,
            error_rate,
            active_workflows: active_stats.running_workflows.unwrap_or(0),
            queued_workflows: active_stats.queued_workflows.unwrap_or(0),
            resource_utilization,
        })
    }

    /// Record system health metrics
    pub async fn record_system_health(&self, health: SystemHealth) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO system_health (
                timestamp, database_status, temporal_status, redis_status,
                workflow_service_status, memory_usage_percent, cpu_usage_percent,
                disk_usage_percent, network_latency_ms
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            health.timestamp,
            health.database_status,
            health.temporal_status,
            health.redis_status,
            health.workflow_service_status,
            health.memory_usage_percent,
            health.cpu_usage_percent,
            health.disk_usage_percent,
            health.network_latency_ms
        )
        .execute(&self.pool)
        .await
        .context("Failed to record system health")?;

        Ok(())
    }

    /// Get latest system health
    pub async fn get_latest_system_health(&self) -> Result<Option<SystemHealth>> {
        let row = sqlx::query!(
            r#"
            SELECT * FROM system_health
            ORDER BY timestamp DESC
            LIMIT 1
            "#
        )
        .fetch_optional(&self.pool)
        .await
        .context("Failed to get latest system health")?;

        match row {
            Some(row) => Ok(Some(SystemHealth {
                timestamp: row.timestamp,
                database_status: row.database_status,
                temporal_status: row.temporal_status,
                redis_status: row.redis_status,
                workflow_service_status: row.workflow_service_status,
                memory_usage_percent: row.memory_usage_percent,
                cpu_usage_percent: row.cpu_usage_percent,
                disk_usage_percent: row.disk_usage_percent,
                network_latency_ms: row.network_latency_ms,
            })),
            None => Ok(None),
        }
    }

    /// Create alert condition
    pub async fn create_alert_condition(
        &self,
        tenant_id: Uuid,
        condition: AlertCondition,
    ) -> Result<AlertCondition> {
        let now = Utc::now();

        let row = sqlx::query!(
            r#"
            INSERT INTO alert_conditions (
                id, tenant_id, name, metric_name, condition_type,
                threshold_value, operator, time_window_minutes,
                is_active, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING *
            "#,
            condition.id,
            tenant_id,
            condition.name,
            condition.metric_name,
            condition.condition_type,
            condition.threshold_value,
            condition.operator,
            condition.time_window_minutes,
            condition.is_active,
            now,
            now
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to create alert condition")?;

        Ok(AlertCondition {
            id: row.id,
            tenant_id: row.tenant_id,
            name: row.name,
            metric_name: row.metric_name,
            condition_type: row.condition_type,
            threshold_value: row.threshold_value,
            operator: row.operator,
            time_window_minutes: row.time_window_minutes,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    /// Get alert conditions for tenant
    pub async fn get_alert_conditions(&self, tenant_id: Uuid) -> Result<Vec<AlertCondition>> {
        let rows = sqlx::query!(
            r#"
            SELECT * FROM alert_conditions
            WHERE tenant_id = $1
            ORDER BY created_at DESC
            "#,
            tenant_id
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to get alert conditions")?;

        let mut conditions = Vec::new();
        for row in rows {
            conditions.push(AlertCondition {
                id: row.id,
                tenant_id: row.tenant_id,
                name: row.name,
                metric_name: row.metric_name,
                condition_type: row.condition_type,
                threshold_value: row.threshold_value,
                operator: row.operator,
                time_window_minutes: row.time_window_minutes,
                is_active: row.is_active,
                created_at: row.created_at,
                updated_at: row.updated_at,
            });
        }

        Ok(conditions)
    }

    /// Check alert conditions against current metrics
    pub async fn check_alert_conditions(&self, tenant_id: Uuid) -> Result<Vec<String>> {
        let conditions = self.get_alert_conditions(tenant_id).await?;
        let mut triggered_alerts = Vec::new();

        for condition in conditions {
            if !condition.is_active {
                continue;
            }

            let end_time = Utc::now();
            let start_time = end_time - Duration::minutes(condition.time_window_minutes as i64);

            let metrics = self.get_metrics(
                tenant_id,
                &condition.metric_name,
                start_time,
                end_time,
                None
            ).await?;

            if metrics.is_empty() {
                continue;
            }

            // Get the latest metric value
            let latest_value = metrics.last().unwrap().metric_value;

            // Check condition
            let threshold = condition.threshold_value.unwrap_or(0.0);
            let triggered = match condition.operator.as_str() {
                "gt" => latest_value > threshold,
                "lt" => latest_value < threshold,
                "eq" => (latest_value - threshold).abs() < f64::EPSILON,
                "ne" => (latest_value - threshold).abs() >= f64::EPSILON,
                "gte" => latest_value >= threshold,
                "lte" => latest_value <= threshold,
                _ => false,
            };

            if triggered {
                triggered_alerts.push(format!(
                    "Alert '{}': {} {} {} (current: {})",
                    condition.name,
                    condition.metric_name,
                    condition.operator,
                    threshold,
                    latest_value
                ));
            }
        }

        Ok(triggered_alerts)
    }

    /// Delete old metrics (cleanup)
    pub async fn delete_old_metrics(
        &self,
        older_than: DateTime<Utc>,
    ) -> Result<u64> {
        let result = sqlx::query!(
            "DELETE FROM workflow_metrics WHERE timestamp < $1",
            older_than
        )
        .execute(&self.pool)
        .await
        .context("Failed to delete old metrics")?;

        Ok(result.rows_affected())
    }

    /// Delete old system health records
    pub async fn delete_old_health_records(
        &self,
        older_than: DateTime<Utc>,
    ) -> Result<u64> {
        let result = sqlx::query!(
            "DELETE FROM system_health WHERE timestamp < $1",
            older_than
        )
        .execute(&self.pool)
        .await
        .context("Failed to delete old health records")?;

        Ok(result.rows_affected())
    }

    /// Get metrics summary for dashboard
    pub async fn get_metrics_summary(&self, tenant_id: Uuid) -> Result<HashMap<String, serde_json::Value>> {
        let mut summary = HashMap::new();

        // Get workflow execution summary
        let execution_summary = sqlx::query!(
            r#"
            SELECT
                COUNT(*) as total_executions,
                COUNT(CASE WHEN status = 1 THEN 1 END) as successful_executions,
                COUNT(CASE WHEN status = 2 THEN 1 END) as failed_executions,
                COUNT(CASE WHEN status = 0 THEN 1 END) as running_executions
            FROM workflow_executions
            WHERE tenant_id = $1 AND started_at > NOW() - INTERVAL '24 hours'
            "#,
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get execution summary")?;

        summary.insert("executions_24h".to_string(), serde_json::json!({
            "total": execution_summary.total_executions.unwrap_or(0),
            "successful": execution_summary.successful_executions.unwrap_or(0),
            "failed": execution_summary.failed_executions.unwrap_or(0),
            "running": execution_summary.running_executions.unwrap_or(0)
        }));

        // Get average execution time
        let avg_duration = sqlx::query!(
            r#"
            SELECT AVG(duration_ms) as avg_duration
            FROM workflow_executions
            WHERE tenant_id = $1 AND completed_at > NOW() - INTERVAL '24 hours'
            AND duration_ms IS NOT NULL
            "#,
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get average duration")?;

        summary.insert("avg_execution_duration_ms".to_string(),
            serde_json::Value::Number(serde_json::Number::from_f64(
                avg_duration.avg_duration.unwrap_or(0.0)
            ).unwrap_or(serde_json::Number::from(0))));

        // Get active workflows count
        let active_count = sqlx::query!(
            "SELECT COUNT(*) as count FROM workflow_definitions WHERE tenant_id = $1 AND status = 1",
            tenant_id
        )
        .fetch_one(&self.pool)
        .await
        .context("Failed to get active workflows count")?;

        summary.insert("active_workflows".to_string(),
            serde_json::Value::Number(serde_json::Number::from(
                active_count.count.unwrap_or(0)
            )));

        Ok(summary)
    }

    /// Health check for repository
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database health check failed")?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_test_db() -> PgPool {
        // This would set up a test database
        // For now, return a mock or skip tests
        todo!("Setup test database")
    }

    #[tokio::test]
    #[ignore] // Ignore until test DB is set up
    async fn test_record_metric() {
        let pool = setup_test_db().await;
        let repo = MetricsRepository::new(pool);
        let tenant_id = Uuid::new_v4();

        let mut labels = HashMap::new();
        labels.insert("workflow_name".to_string(), "test_workflow".to_string());

        let metric = repo.record_metric(
            tenant_id,
            "workflow.execution_duration",
            1500.0,
            labels,
            None
        ).await.unwrap();

        assert_eq!(metric.metric_name, "workflow.execution_duration");
        assert_eq!(metric.metric_value, 1500.0);
        assert_eq!(metric.tenant_id, tenant_id);
    }

    #[tokio::test]
    #[ignore]
    async fn test_get_performance_stats() {
        let pool = setup_test_db().await;
        let repo = MetricsRepository::new(pool);
        let tenant_id = Uuid::new_v4();

        let stats = repo.get_performance_stats(tenant_id, 24).await.unwrap();
        assert!(stats.workflow_executions_per_hour >= 0.0);
        assert!(stats.success_rate >= 0.0 && stats.success_rate <= 1.0);
        assert!(stats.error_rate >= 0.0 && stats.error_rate <= 1.0);
    }

    #[tokio::test]
    #[ignore]
    async fn test_create_alert_condition() {
        let pool = setup_test_db().await;
        let repo = MetricsRepository::new(pool);
        let tenant_id = Uuid::new_v4();

        let condition = AlertCondition {
            id: Uuid::new_v4(),
            tenant_id,
            name: "High Error Rate".to_string(),
            metric_name: "workflow.error_rate".to_string(),
            condition_type: "threshold".to_string(),
            threshold_value: Some(0.1),
            operator: "gt".to_string(),
            time_window_minutes: 60,
            is_active: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let created = repo.create_alert_condition(tenant_id, condition.clone()).await.unwrap();
        assert_eq!(created.name, condition.name);
        assert_eq!(created.metric_name, condition.metric_name);
        assert_eq!(created.threshold_value, condition.threshold_value);
    }
}
