//! ADX CORE Workflow Service - Monitoring Service
//!
//! This service provides comprehensive monitoring capabilities including metrics collection,
//! health monitoring, alerting, and observability for the workflow service.

use crate::config::Config;
use crate::repositories::MetricsRepository;
use crate::services::{DependencyHealth, HealthStatus, Service, ServiceHealth, ServiceMetrics};
use crate::temporal::TemporalClient;
use crate::utils::error::MonitoringError;
use crate::utils::metrics::{MetricsCollector, Timer};
use async_trait::async_trait;
use prometheus::Encoder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::time::interval;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

/// Monitoring service for metrics collection and health monitoring
pub struct MonitoringService {
    metrics_repository: Arc<MetricsRepository>,
    temporal_client: Arc<TemporalClient>,
    redis_client: Option<redis::Client>,
    config: Arc<Config>,
    metrics_collector: MetricsCollector,
    alerts: Arc<RwLock<Vec<Alert>>>,
    system_metrics: Arc<RwLock<SystemMetrics>>,
    start_time: Instant,
}

impl MonitoringService {
    /// Create a new monitoring service
    pub fn new(
        metrics_repository: Arc<MetricsRepository>,
        temporal_client: Arc<TemporalClient>,
        redis_client: Option<redis::Client>,
        config: Arc<Config>,
    ) -> Self {
        let metrics_collector = MetricsCollector::new()
            .expect("Failed to create metrics collector");

        Self {
            metrics_repository,
            temporal_client,
            redis_client,
            config,
            metrics_collector,
            alerts: Arc::new(RwLock::new(Vec::new())),
            system_metrics: Arc::new(RwLock::new(SystemMetrics::default())),
            start_time: Instant::now(),
        }
    }

    /// Start monitoring tasks
    pub async fn start_monitoring(&self) -> Result<(), MonitoringError> {
        info!("Starting monitoring service");

        // Start metrics collection task
        self.start_metrics_collection().await?;

        // Start health check task
        self.start_health_checks().await?;

        // Start alert evaluation task
        self.start_alert_evaluation().await?;

        info!("Monitoring service started successfully");
        Ok(())
    }

    /// Start metrics collection background task
    async fn start_metrics_collection(&self) -> Result<(), MonitoringError> {
        let metrics_collector = self.metrics_collector.clone();
        let system_metrics = self.system_metrics.clone();
        let redis_client = self.redis_client.clone();

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30)); // Collect every 30 seconds

            loop {
                interval.tick().await;

                // Collect system metrics
                if let Err(e) = Self::collect_system_metrics(&metrics_collector, &system_metrics).await {
                    error!("Failed to collect system metrics: {}", e);
                }

                // Collect Redis metrics if available
                if let Some(ref redis) = redis_client {
                    if let Err(e) = Self::collect_redis_metrics(&metrics_collector, redis).await {
                        error!("Failed to collect Redis metrics: {}", e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Start health check background task
    async fn start_health_checks(&self) -> Result<(), MonitoringError> {
        let temporal_client = self.temporal_client.clone();
        let redis_client = self.redis_client.clone();
        let metrics_collector = self.metrics_collector.clone();

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(60)); // Check every minute

            loop {
                interval.tick().await;

                // Check Temporal health
                let _timer = Timer::start("health_check_temporal");
                match temporal_client.health_check().await {
                    Ok(_) => {
                        metrics_collector.performance_metrics()
                            .update_active_connections("temporal", 1);
                    }
                    Err(e) => {
                        error!("Temporal health check failed: {}", e);
                        metrics_collector.performance_metrics()
                            .update_active_connections("temporal", 0);
                    }
                }

                // Check Redis health if available
                if let Some(ref redis) = redis_client {
                    let _timer = Timer::start("health_check_redis");
                    match redis.get_connection() {
                        Ok(_) => {
                            metrics_collector.performance_metrics()
                                .update_active_connections("redis", 1);
                        }
                        Err(e) => {
                            error!("Redis health check failed: {}", e);
                            metrics_collector.performance_metrics()
                                .update_active_connections("redis", 0);
                        }
                    }
                }
            }
        });

        Ok(())
    }

    /// Start alert evaluation background task
    async fn start_alert_evaluation(&self) -> Result<(), MonitoringError> {
        let alerts = self.alerts.clone();
        let metrics_collector = self.metrics_collector.clone();

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30)); // Evaluate every 30 seconds

            loop {
                interval.tick().await;

                let alerts_read = alerts.read().unwrap();
                for alert in alerts_read.iter() {
                    if let Err(e) = Self::evaluate_alert(alert, &metrics_collector).await {
                        error!("Failed to evaluate alert {}: {}", alert.name, e);
                    }
                }
            }
        });

        Ok(())
    }

    /// Collect system metrics
    async fn collect_system_metrics(
        metrics_collector: &MetricsCollector,
        system_metrics: &Arc<RwLock<SystemMetrics>>,
    ) -> Result<(), MonitoringError> {
        // Collect memory usage
        let memory_usage = Self::get_memory_usage();
        metrics_collector.performance_metrics().update_memory_usage(memory_usage);

        // Collect CPU usage
        let cpu_usage = Self::get_cpu_usage();
        metrics_collector.performance_metrics().update_cpu_usage(cpu_usage);

        // Update system metrics
        {
            let mut metrics = system_metrics.write().unwrap();
            metrics.memory_usage_bytes = memory_usage as u64;
            metrics.cpu_usage_percent = cpu_usage;
            metrics.last_updated = chrono::Utc::now();
        }

        debug!("System metrics collected: memory={:.1}MB, cpu={:.1}%",
               memory_usage / 1024.0 / 1024.0, cpu_usage);

        Ok(())
    }

    /// Collect Redis metrics
    async fn collect_redis_metrics(
        metrics_collector: &MetricsCollector,
        redis_client: &redis::Client,
    ) -> Result<(), MonitoringError> {
        match redis_client.get_connection() {
            Ok(mut conn) => {
                // Get Redis info
                let info: String = redis::cmd("INFO")
                    .query(&mut conn)
                    .map_err(|e| MonitoringError::Redis(e.to_string()))?;

                // Parse relevant metrics from info
                let used_memory = Self::parse_redis_metric(&info, "used_memory:");
                let connected_clients = Self::parse_redis_metric(&info, "connected_clients:");

                if let Some(memory) = used_memory {
                    metrics_collector.record_custom_metric(
                        "redis_memory_usage".to_string(),
                        memory,
                        HashMap::new(),
                    );
                }

                if let Some(clients) = connected_clients {
                    metrics_collector.performance_metrics()
                        .update_active_connections("redis_clients", clients as i64);
                }

                debug!("Redis metrics collected");
                Ok(())
            }
            Err(e) => Err(MonitoringError::Redis(e.to_string())),
        }
    }

    /// Parse Redis metric from info string
    fn parse_redis_metric(info: &str, metric_name: &str) -> Option<f64> {
        info.lines()
            .find(|line| line.starts_with(metric_name))
            .and_then(|line| line.split(':').nth(1))
            .and_then(|value| value.trim().parse().ok())
    }

    /// Get memory usage in bytes
    fn get_memory_usage() -> f64 {
        // This is a simplified implementation
        // In a real system, you would use system-specific APIs
        #[cfg(target_os = "linux")]
        {
            if let Ok(contents) = std::fs::read_to_string("/proc/self/status") {
                for line in contents.lines() {
                    if line.starts_with("VmRSS:") {
                        if let Some(kb_str) = line.split_whitespace().nth(1) {
                            if let Ok(kb) = kb_str.parse::<f64>() {
                                return kb * 1024.0; // Convert KB to bytes
                            }
                        }
                    }
                }
            }
        }

        // Fallback for other systems or if reading fails
        64.0 * 1024.0 * 1024.0 // 64MB default
    }

    /// Get CPU usage percentage
    fn get_cpu_usage() -> f64 {
        // This is a simplified implementation
        // In a real system, you would calculate CPU usage over time
        0.0 // Placeholder
    }

    /// Evaluate alert conditions
    async fn evaluate_alert(
        alert: &Alert,
        metrics_collector: &MetricsCollector,
    ) -> Result<(), MonitoringError> {
        match &alert.condition {
            AlertCondition::MetricThreshold { metric, operator, threshold } => {
                if let Some(custom_metric) = metrics_collector.get_custom_metric(metric) {
                    if let Some(current_value) = custom_metric.latest_value() {
                        let triggered = match operator {
                            ComparisonOperator::GreaterThan => current_value > *threshold,
                            ComparisonOperator::LessThan => current_value < *threshold,
                            ComparisonOperator::Equal => (current_value - threshold).abs() < f64::EPSILON,
                        };

                        if triggered {
                            warn!("Alert '{}' triggered: {} {} {}",
                                  alert.name, current_value, operator.symbol(), threshold);
                            // In a real implementation, you would send notifications here
                        }
                    }
                }
            }
            AlertCondition::HealthCheck { service } => {
                // Health check alerts would be implemented here
                debug!("Evaluating health check alert for service: {}", service);
            }
        }

        Ok(())
    }

    /// Get Prometheus metrics
    pub async fn get_prometheus_metrics(&self) -> Result<String, MonitoringError> {
        self.metrics_collector
            .export_metrics()
            .map_err(|e| MonitoringError::Internal(e.to_string()))
    }

    /// Get system statistics
    pub async fn get_stats(&self) -> Result<MonitoringStats, MonitoringError> {
        let uptime = self.start_time.elapsed();
        let system_metrics = self.system_metrics.read().unwrap().clone();

        Ok(MonitoringStats {
            uptime_seconds: uptime.as_secs(),
            memory_usage_bytes: system_metrics.memory_usage_bytes,
            cpu_usage_percent: system_metrics.cpu_usage_percent,
            active_workflows: 0, // Would be queried from workflow service
            active_executions: 0, // Would be queried from execution service
            total_requests: 0,   // Would be tracked by metrics
            error_rate: 0.0,     // Would be calculated from metrics
            last_updated: system_metrics.last_updated,
        })
    }

    /// Get current alerts
    pub async fn get_alerts(&self) -> Result<Vec<Alert>, MonitoringError> {
        let alerts = self.alerts.read().unwrap();
        Ok(alerts.clone())
    }

    /// Create a new alert
    pub async fn create_alert(&self, alert: Alert) -> Result<(), MonitoringError> {
        let mut alerts = self.alerts.write().unwrap();
        alerts.push(alert);
        Ok(())
    }

    /// Update an existing alert
    pub async fn update_alert(&self, alert_id: Uuid, alert: Alert) -> Result<(), MonitoringError> {
        let mut alerts = self.alerts.write().unwrap();
        if let Some(existing_alert) = alerts.iter_mut().find(|a| a.id == alert_id) {
            *existing_alert = alert;
            Ok(())
        } else {
            Err(MonitoringError::InvalidAlertConfig {
                reason: format!("Alert with ID {} not found", alert_id),
            })
        }
    }

    /// Delete an alert
    pub async fn delete_alert(&self, alert_id: Uuid) -> Result<(), MonitoringError> {
        let mut alerts = self.alerts.write().unwrap();
        let initial_len = alerts.len();
        alerts.retain(|a| a.id != alert_id);

        if alerts.len() < initial_len {
            Ok(())
        } else {
            Err(MonitoringError::InvalidAlertConfig {
                reason: format!("Alert with ID {} not found", alert_id),
            })
        }
    }

    /// Record HTTP request metrics
    pub fn record_http_request(
        &self,
        method: &str,
        endpoint: &str,
        status_code: u16,
        duration: Duration,
    ) {
        self.metrics_collector
            .performance_metrics()
            .record_http_request(
                method,
                endpoint,
                &status_code.to_string(),
                duration,
            );
    }

    /// Record database operation metrics
    pub fn record_database_operation(
        &self,
        operation: &str,
        table: &str,
        success: bool,
        duration: Duration,
    ) {
        let status = if success { "success" } else { "error" };
        self.metrics_collector
            .performance_metrics()
            .record_database_operation(operation, table, status, duration);
    }

    /// Record Temporal operation metrics
    pub fn record_temporal_operation(
        &self,
        operation: &str,
        success: bool,
        duration: Duration,
    ) {
        let status = if success { "success" } else { "error" };
        self.metrics_collector
            .performance_metrics()
            .record_temporal_operation(operation, status, duration);
    }
}

#[async_trait]
impl Service for MonitoringService {
    fn name(&self) -> &'static str {
        "monitoring-service"
    }

    async fn initialize(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Initializing monitoring service");
        self.start_monitoring().await?;
        Ok(())
    }

    async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Shutting down monitoring service");
        // In a real implementation, you would stop background tasks here
        Ok(())
    }

    async fn health_check(&self) -> Result<ServiceHealth, Box<dyn std::error::Error + Send + Sync>> {
        let mut dependencies = Vec::new();

        // Check Temporal dependency
        let temporal_start = Instant::now();
        let temporal_status = match self.temporal_client.health_check().await {
            Ok(_) => HealthStatus::Healthy,
            Err(_) => HealthStatus::Unhealthy,
        };
        dependencies.push(DependencyHealth {
            name: "temporal".to_string(),
            status: temporal_status,
            response_time_ms: Some(temporal_start.elapsed().as_millis() as u64),
        });

        // Check Redis dependency if available
        if let Some(ref redis) = self.redis_client {
            let redis_start = Instant::now();
            let redis_status = match redis.get_connection() {
                Ok(_) => HealthStatus::Healthy,
                Err(_) => HealthStatus::Unhealthy,
            };
            dependencies.push(DependencyHealth {
                name: "redis".to_string(),
                status: redis_status,
                response_time_ms: Some(redis_start.elapsed().as_millis() as u64),
            });
        }

        // Overall health based on dependencies
        let overall_status = if dependencies.iter().all(|d| matches!(d.status, HealthStatus::Healthy)) {
            HealthStatus::Healthy
        } else if dependencies.iter().any(|d| matches!(d.status, HealthStatus::Healthy)) {
            HealthStatus::Degraded
        } else {
            HealthStatus::Unhealthy
        };

        Ok(ServiceHealth {
            service_name: self.name().to_string(),
            status: overall_status,
            message: Some("Monitoring service operational".to_string()),
            last_check: chrono::Utc::now(),
            dependencies,
        })
    }

    async fn metrics(&self) -> Result<ServiceMetrics, Box<dyn std::error::Error + Send + Sync>> {
        let uptime = self.start_time.elapsed();

        Ok(ServiceMetrics {
            service_name: self.name().to_string(),
            uptime_seconds: uptime.as_secs(),
            request_count: 0,  // Would be tracked by metrics
            error_count: 0,    // Would be tracked by metrics
            success_rate: 1.0, // Would be calculated from request/error counts
            average_response_time_ms: 0.0, // Would be calculated from metrics
            active_operations: 0, // Would be tracked by metrics
        })
    }
}

/// Monitoring statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringStats {
    pub uptime_seconds: u64,
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f64,
    pub active_workflows: u32,
    pub active_executions: u32,
    pub total_requests: u64,
    pub error_rate: f64,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

/// System metrics
#[derive(Debug, Clone, Default)]
struct SystemMetrics {
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f64,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

/// Alert definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub condition: AlertCondition,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Alert conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AlertCondition {
    MetricThreshold {
        metric: String,
        operator: ComparisonOperator,
        threshold: f64,
    },
    HealthCheck {
        service: String,
    },
}

/// Comparison operators for alerts
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOperator {
    GreaterThan,
    LessThan,
    Equal,
}

impl ComparisonOperator {
    pub fn symbol(&self) -> &'static str {
        match self {
            ComparisonOperator::GreaterThan => ">",
            ComparisonOperator::LessThan => "<",
            ComparisonOperator::Equal => "=",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::MetricsRepository;
    use crate::temporal::TemporalClient;

    fn create_test_monitoring_service() -> MonitoringService {
        let config = Arc::new(Config::default());
        let metrics_repo = Arc::new(MetricsRepository::new_mock());
        let temporal_client = Arc::new(TemporalClient::new_mock());

        MonitoringService::new(
            metrics_repo,
            temporal_client,
            None,
            config,
        )
    }

    #[tokio::test]
    async fn test_monitoring_service_creation() {
        let service = create_test_monitoring_service();
        assert_eq!(service.name(), "monitoring-service");
    }

    #[tokio::test]
    async fn test_health_check() {
        let service = create_test_monitoring_service();
        let health = service.health_check().await.unwrap();
        assert_eq!(health.service_name, "monitoring-service");
    }

    #[tokio::test]
    async fn test_metrics() {
        let service = create_test_monitoring_service();
        let metrics = service.metrics().await.unwrap();
        assert_eq!(metrics.service_name, "monitoring-service");
    }

    #[test]
    fn test_alert_creation() {
        let alert = Alert {
            id: Uuid::new_v4(),
            name: "High CPU Usage".to_string(),
            description: "CPU usage is above 80%".to_string(),
            condition: AlertCondition::MetricThreshold {
                metric: "cpu_usage".to_string(),
                operator: ComparisonOperator::GreaterThan,
                threshold: 80.0,
            },
            enabled: true,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        assert_eq!(alert.name, "High CPU Usage");
        assert!(alert.enabled);
    }

    #[test]
    fn test_comparison_operator_symbol() {
        assert_eq!(ComparisonOperator::GreaterThan.symbol(), ">");
        assert_eq!(ComparisonOperator::LessThan.symbol(), "<");
        assert_eq!(ComparisonOperator::Equal.symbol(), "=");
    }

    #[test]
    fn test_parse_redis_metric() {
        let info = "# Memory\nused_memory:1024000\nused_memory_human:1000.00K\n";
        let memory = MonitoringService::parse_redis_metric(info, "used_memory:");
        assert_eq!(memory, Some(1024000.0));
    }
}
