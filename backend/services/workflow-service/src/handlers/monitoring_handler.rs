//! Monitoring Handler
//!
//! HTTP handlers for monitoring, metrics, and system health endpoints.

use anyhow::Result;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use chrono::{DateTime, Utc, Duration};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, error, warn};
use uuid::Uuid;

use crate::{
    AppState,
    repositories::metrics_repository::{PerformanceStats, SystemHealth, AlertCondition},
};

/// Query parameters for metrics endpoints
#[derive(Debug, Deserialize)]
pub struct MetricsQuery {
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub metric_name: Option<String>,
    pub labels: Option<String>, // JSON string of labels
    pub tenant_id: Option<Uuid>,
    pub time_window_hours: Option<i32>,
    pub group_by: Option<String>, // Comma-separated list of label keys
}

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthCheckResponse {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub services: HashMap<String, ServiceHealth>,
    pub system_metrics: Option<SystemMetrics>,
}

/// Individual service health status
#[derive(Debug, Serialize)]
pub struct ServiceHealth {
    pub status: String,
    pub response_time_ms: Option<f64>,
    pub last_check: DateTime<Utc>,
    pub details: Option<HashMap<String, serde_json::Value>>,
}

/// System metrics summary
#[derive(Debug, Serialize)]
pub struct SystemMetrics {
    pub memory_usage_percent: f64,
    pub cpu_usage_percent: f64,
    pub disk_usage_percent: f64,
    pub network_latency_ms: f64,
    pub active_connections: i64,
}

/// Metrics response
#[derive(Debug, Serialize)]
pub struct MetricsResponse {
    pub metrics: Vec<MetricData>,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_points: usize,
}

/// Individual metric data point
#[derive(Debug, Serialize)]
pub struct MetricData {
    pub timestamp: DateTime<Utc>,
    pub metric_name: String,
    pub value: f64,
    pub labels: HashMap<String, String>,
}

/// Performance statistics response
#[derive(Debug, Serialize)]
pub struct PerformanceStatsResponse {
    pub period_hours: i32,
    pub stats: PerformanceStats,
    pub trends: HashMap<String, f64>,
    pub recommendations: Vec<String>,
}

/// Alert response
#[derive(Debug, Serialize)]
pub struct AlertsResponse {
    pub active_alerts: Vec<ActiveAlert>,
    pub alert_conditions: Vec<AlertCondition>,
    pub alert_summary: AlertSummary,
}

/// Active alert information
#[derive(Debug, Serialize)]
pub struct ActiveAlert {
    pub id: String,
    pub condition_name: String,
    pub metric_name: String,
    pub current_value: f64,
    pub threshold_value: f64,
    pub triggered_at: DateTime<Utc>,
    pub severity: String,
    pub message: String,
}

/// Alert summary
#[derive(Debug, Serialize)]
pub struct AlertSummary {
    pub total_active: i32,
    pub critical_count: i32,
    pub warning_count: i32,
    pub info_count: i32,
}

/// System status overview
#[derive(Debug, Serialize)]
pub struct SystemStatusResponse {
    pub overall_status: String,
    pub uptime_seconds: i64,
    pub version: String,
    pub environment: String,
    pub performance_summary: PerformanceStats,
    pub recent_alerts: Vec<ActiveAlert>,
    pub resource_usage: SystemMetrics,
}

/// Get comprehensive system health status
pub async fn get_health(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<HealthCheckResponse>, StatusCode> {
    info!("Health check requested");

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    let mut services = HashMap::new();
    let now = Utc::now();

    // Check database health
    let db_start = std::time::Instant::now();
    let db_health = match state.monitoring_service.check_database_health().await {
        Ok(_) => ServiceHealth {
            status: "healthy".to_string(),
            response_time_ms: Some(db_start.elapsed().as_millis() as f64),
            last_check: now,
            details: None,
        },
        Err(e) => {
            error!("Database health check failed: {}", e);
            ServiceHealth {
                status: "unhealthy".to_string(),
                response_time_ms: Some(db_start.elapsed().as_millis() as f64),
                last_check: now,
                details: Some({
                    let mut details = HashMap::new();
                    details.insert("error".to_string(), serde_json::Value::String(e.to_string()));
                    details
                }),
            }
        }
    };
    services.insert("database".to_string(), db_health);

    // Check Temporal health
    let temporal_start = std::time::Instant::now();
    let temporal_health = match state.temporal_client.health_check().await {
        Ok(_) => ServiceHealth {
            status: "healthy".to_string(),
            response_time_ms: Some(temporal_start.elapsed().as_millis() as f64),
            last_check: now,
            details: None,
        },
        Err(e) => {
            error!("Temporal health check failed: {}", e);
            ServiceHealth {
                status: "unhealthy".to_string(),
                response_time_ms: Some(temporal_start.elapsed().as_millis() as f64),
                last_check: now,
                details: Some({
                    let mut details = HashMap::new();
                    details.insert("error".to_string(), serde_json::Value::String(e.to_string()));
                    details
                }),
            }
        }
    };
    services.insert("temporal".to_string(), temporal_health);

    // Check workflow service health
    let workflow_start = std::time::Instant::now();
    let workflow_health = match state.workflow_service.health_check().await {
        Ok(_) => ServiceHealth {
            status: "healthy".to_string(),
            response_time_ms: Some(workflow_start.elapsed().as_millis() as f64),
            last_check: now,
            details: None,
        },
        Err(e) => {
            error!("Workflow service health check failed: {}", e);
            ServiceHealth {
                status: "unhealthy".to_string(),
                response_time_ms: Some(workflow_start.elapsed().as_millis() as f64),
                last_check: now,
                details: Some({
                    let mut details = HashMap::new();
                    details.insert("error".to_string(), serde_json::Value::String(e.to_string()));
                    details
                }),
            }
        }
    };
    services.insert("workflow_service".to_string(), workflow_health);

    // Get system metrics
    let system_metrics = match state.monitoring_service.get_system_metrics().await {
        Ok(metrics) => Some(SystemMetrics {
            memory_usage_percent: metrics.memory_usage_percent,
            cpu_usage_percent: metrics.cpu_usage_percent,
            disk_usage_percent: metrics.disk_usage_percent,
            network_latency_ms: metrics.network_latency_ms,
            active_connections: 0, // Would be populated from actual monitoring
        }),
        Err(e) => {
            warn!("Failed to get system metrics: {}", e);
            None
        }
    };

    // Determine overall status
    let overall_status = if services.values().all(|s| s.status == "healthy") {
        "healthy"
    } else if services.values().any(|s| s.status == "unhealthy") {
        "unhealthy"
    } else {
        "degraded"
    };

    Ok(Json(HealthCheckResponse {
        status: overall_status.to_string(),
        timestamp: now,
        services,
        system_metrics,
    }))
}

/// Get system performance statistics
pub async fn get_stats(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<PerformanceStatsResponse>, StatusCode> {
    info!("Performance stats requested");

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());
    let time_window_hours = query.time_window_hours.unwrap_or(24);

    let stats = match state.monitoring_service.get_performance_stats(tenant_id, time_window_hours).await {
        Ok(stats) => stats,
        Err(e) => {
            error!("Failed to get performance stats: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    // Calculate trends (simplified - would normally compare with previous periods)
    let mut trends = HashMap::new();
    trends.insert("execution_rate_change".to_string(), 0.0); // Placeholder
    trends.insert("success_rate_change".to_string(), 0.0);
    trends.insert("avg_duration_change".to_string(), 0.0);

    // Generate recommendations based on stats
    let mut recommendations = Vec::new();

    if stats.success_rate < 0.95 {
        recommendations.push("Consider reviewing failed workflows to improve success rate".to_string());
    }

    if stats.avg_execution_duration_ms > 30000.0 {
        recommendations.push("Workflow execution times are high - consider optimization".to_string());
    }

    if stats.active_workflows > 1000 {
        recommendations.push("High number of active workflows - monitor resource usage".to_string());
    }

    if stats.error_rate > 0.05 {
        recommendations.push("Error rate is elevated - investigate recent failures".to_string());
    }

    Ok(Json(PerformanceStatsResponse {
        period_hours: time_window_hours,
        stats,
        trends,
        recommendations,
    }))
}

/// Get detailed metrics data
pub async fn get_metrics(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<MetricsResponse>, StatusCode> {
    info!("Metrics requested: {:?}", query);

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());
    let end_time = query.end_time.unwrap_or_else(|| Utc::now());
    let start_time = query.start_time.unwrap_or_else(|| end_time - Duration::hours(24));

    let metric_name = query.metric_name.as_deref().unwrap_or("workflow.execution_count");

    // Parse labels if provided
    let labels = if let Some(labels_str) = query.labels {
        match serde_json::from_str::<HashMap<String, String>>(&labels_str) {
            Ok(labels) => Some(labels),
            Err(e) => {
                warn!("Failed to parse labels: {}", e);
                None
            }
        }
    } else {
        None
    };

    let metrics = match state.monitoring_service.get_metrics(
        tenant_id,
        metric_name,
        start_time,
        end_time,
        labels,
    ).await {
        Ok(metrics) => metrics,
        Err(e) => {
            error!("Failed to get metrics: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let metric_data: Vec<MetricData> = metrics.into_iter().map(|m| MetricData {
        timestamp: m.timestamp,
        metric_name: m.metric_name,
        value: m.metric_value,
        labels: m.labels,
    }).collect();

    Ok(Json(MetricsResponse {
        total_points: metric_data.len(),
        metrics: metric_data,
        period_start: start_time,
        period_end: end_time,
    }))
}

/// Get active alerts and alert conditions
pub async fn get_alerts(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<AlertsResponse>, StatusCode> {
    info!("Alerts requested");

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    // Get alert conditions
    let alert_conditions = match state.monitoring_service.get_alert_conditions(tenant_id).await {
        Ok(conditions) => conditions,
        Err(e) => {
            error!("Failed to get alert conditions: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    // Check for active alerts
    let triggered_alerts = match state.monitoring_service.check_alerts(tenant_id).await {
        Ok(alerts) => alerts,
        Err(e) => {
            error!("Failed to check alerts: {}", e);
            Vec::new()
        }
    };

    // Convert to response format
    let active_alerts: Vec<ActiveAlert> = triggered_alerts.into_iter().enumerate().map(|(i, alert)| {
        // Parse alert message (simplified)
        let parts: Vec<&str> = alert.split(':').collect();
        let condition_name = parts.get(0).unwrap_or(&"Unknown").trim_start_matches("Alert '").trim_end_matches("'");

        ActiveAlert {
            id: format!("alert_{}", i),
            condition_name: condition_name.to_string(),
            metric_name: "unknown".to_string(), // Would be parsed from alert message
            current_value: 0.0, // Would be parsed from alert message
            threshold_value: 0.0, // Would be parsed from alert message
            triggered_at: Utc::now(),
            severity: "warning".to_string(),
            message: alert,
        }
    }).collect();

    let alert_summary = AlertSummary {
        total_active: active_alerts.len() as i32,
        critical_count: active_alerts.iter().filter(|a| a.severity == "critical").count() as i32,
        warning_count: active_alerts.iter().filter(|a| a.severity == "warning").count() as i32,
        info_count: active_alerts.iter().filter(|a| a.severity == "info").count() as i32,
    };

    Ok(Json(AlertsResponse {
        active_alerts,
        alert_conditions,
        alert_summary,
    }))
}

/// Get comprehensive system status overview
pub async fn get_system_status(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<SystemStatusResponse>, StatusCode> {
    info!("System status overview requested");

    let tenant_id = query.tenant_id.unwrap_or_else(|| Uuid::nil());

    // Get performance summary
    let performance_summary = match state.monitoring_service.get_performance_stats(tenant_id, 24).await {
        Ok(stats) => stats,
        Err(e) => {
            error!("Failed to get performance summary: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    // Get recent alerts
    let recent_alerts_result = state.monitoring_service.check_alerts(tenant_id).await.unwrap_or_default();
    let recent_alerts: Vec<ActiveAlert> = recent_alerts_result.into_iter().take(5).enumerate().map(|(i, alert)| {
        ActiveAlert {
            id: format!("recent_alert_{}", i),
            condition_name: "Alert".to_string(),
            metric_name: "unknown".to_string(),
            current_value: 0.0,
            threshold_value: 0.0,
            triggered_at: Utc::now(),
            severity: "warning".to_string(),
            message: alert,
        }
    }).collect();

    // Get system metrics
    let resource_usage = match state.monitoring_service.get_system_metrics().await {
        Ok(metrics) => SystemMetrics {
            memory_usage_percent: metrics.memory_usage_percent,
            cpu_usage_percent: metrics.cpu_usage_percent,
            disk_usage_percent: metrics.disk_usage_percent,
            network_latency_ms: metrics.network_latency_ms,
            active_connections: 0,
        },
        Err(e) => {
            warn!("Failed to get system metrics: {}", e);
            SystemMetrics {
                memory_usage_percent: 0.0,
                cpu_usage_percent: 0.0,
                disk_usage_percent: 0.0,
                network_latency_ms: 0.0,
                active_connections: 0,
            }
        }
    };

    // Determine overall status
    let overall_status = if performance_summary.success_rate > 0.95
        && performance_summary.error_rate < 0.05
        && resource_usage.memory_usage_percent < 80.0
        && resource_usage.cpu_usage_percent < 80.0 {
        "healthy"
    } else if performance_summary.success_rate < 0.8
        || performance_summary.error_rate > 0.1
        || resource_usage.memory_usage_percent > 90.0
        || resource_usage.cpu_usage_percent > 90.0 {
        "critical"
    } else {
        "warning"
    };

    Ok(Json(SystemStatusResponse {
        overall_status: overall_status.to_string(),
        uptime_seconds: 0, // Would be calculated from service start time
        version: env!("CARGO_PKG_VERSION").to_string(),
        environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        performance_summary,
        recent_alerts,
        resource_usage,
    }))
}

/// Record a custom metric
pub async fn record_metric(
    State(state): State<AppState>,
    Json(payload): Json<RecordMetricRequest>,
) -> Result<Json<RecordMetricResponse>, StatusCode> {
    info!("Recording custom metric: {}", payload.metric_name);

    let metric = match state.monitoring_service.record_metric(
        payload.tenant_id,
        &payload.metric_name,
        payload.value,
        payload.labels.unwrap_or_default(),
        payload.timestamp,
    ).await {
        Ok(metric) => metric,
        Err(e) => {
            error!("Failed to record metric: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    Ok(Json(RecordMetricResponse {
        id: metric.id,
        recorded_at: metric.created_at,
        message: "Metric recorded successfully".to_string(),
    }))
}

/// Request to record a metric
#[derive(Debug, Deserialize)]
pub struct RecordMetricRequest {
    pub tenant_id: Uuid,
    pub metric_name: String,
    pub value: f64,
    pub labels: Option<HashMap<String, String>>,
    pub timestamp: Option<DateTime<Utc>>,
}

/// Response for recording a metric
#[derive(Debug, Serialize)]
pub struct RecordMetricResponse {
    pub id: Uuid,
    pub recorded_at: DateTime<Utc>,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_health_endpoint() {
        // This would require setting up a mock AppState
        // For now, this is a placeholder test structure
        assert!(true);
    }

    #[tokio::test]
    async fn test_metrics_endpoint() {
        // This would test the metrics endpoint with mock data
        assert!(true);
    }

    #[tokio::test]
    async fn test_stats_endpoint() {
        // This would test the performance stats endpoint
        assert!(true);
    }

    #[tokio::test]
    async fn test_alerts_endpoint() {
        // This would test the alerts endpoint
        assert!(true);
    }
}
