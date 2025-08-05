//! ADX CORE Workflow Service - Metrics Module
//!
//! This module provides comprehensive metrics collection, performance monitoring,
//! and observability utilities for the workflow service.

use prometheus::{
    Counter, CounterVec, Gauge, GaugeVec, Histogram, HistogramOpts, HistogramVec, IntCounter,
    IntCounterVec, IntGauge, IntGaugeVec, Opts, Registry,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use uuid::Uuid;

/// Metrics collector for workflow service
#[derive(Clone)]
pub struct MetricsCollector {
    registry: Registry,
    workflow_metrics: WorkflowMetrics,
    execution_metrics: ExecutionMetrics,
    performance_metrics: PerformanceMetrics,
    custom_metrics: Arc<Mutex<HashMap<String, CustomMetric>>>,
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new() -> Result<Self, prometheus::Error> {
        let registry = Registry::new();
        let workflow_metrics = WorkflowMetrics::new()?;
        let execution_metrics = ExecutionMetrics::new()?;
        let performance_metrics = PerformanceMetrics::new()?;

        // Register metrics with registry
        registry.register(Box::new(workflow_metrics.created_total.clone()))?;
        registry.register(Box::new(workflow_metrics.updated_total.clone()))?;
        registry.register(Box::new(workflow_metrics.deleted_total.clone()))?;
        registry.register(Box::new(workflow_metrics.started_total.clone()))?;
        registry.register(Box::new(workflow_metrics.completed_total.clone()))?;
        registry.register(Box::new(workflow_metrics.failed_total.clone()))?;
        registry.register(Box::new(workflow_metrics.active_workflows.clone()))?;
        registry.register(Box::new(workflow_metrics.execution_duration.clone()))?;

        registry.register(Box::new(execution_metrics.started_total.clone()))?;
        registry.register(Box::new(execution_metrics.completed_total.clone()))?;
        registry.register(Box::new(execution_metrics.failed_total.clone()))?;
        registry.register(Box::new(execution_metrics.retried_total.clone()))?;
        registry.register(Box::new(execution_metrics.cancelled_total.clone()))?;
        registry.register(Box::new(execution_metrics.active_executions.clone()))?;
        registry.register(Box::new(execution_metrics.execution_duration.clone()))?;
        registry.register(Box::new(execution_metrics.queue_size.clone()))?;

        registry.register(Box::new(performance_metrics.http_requests_total.clone()))?;
        registry.register(Box::new(performance_metrics.http_request_duration.clone()))?;
        registry.register(Box::new(
            performance_metrics.database_operations_total.clone(),
        ))?;
        registry.register(Box::new(
            performance_metrics.database_operation_duration.clone(),
        ))?;
        registry.register(Box::new(
            performance_metrics.temporal_operations_total.clone(),
        ))?;
        registry.register(Box::new(
            performance_metrics.temporal_operation_duration.clone(),
        ))?;
        registry.register(Box::new(performance_metrics.memory_usage.clone()))?;
        registry.register(Box::new(performance_metrics.cpu_usage.clone()))?;
        registry.register(Box::new(performance_metrics.active_connections.clone()))?;

        Ok(Self {
            registry,
            workflow_metrics,
            execution_metrics,
            performance_metrics,
            custom_metrics: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Get the registry for metrics export
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// Get workflow metrics
    pub fn workflow_metrics(&self) -> &WorkflowMetrics {
        &self.workflow_metrics
    }

    /// Get execution metrics
    pub fn execution_metrics(&self) -> &ExecutionMetrics {
        &self.execution_metrics
    }

    /// Get performance metrics
    pub fn performance_metrics(&self) -> &PerformanceMetrics {
        &self.performance_metrics
    }

    /// Export metrics as Prometheus format
    pub fn export_metrics(&self) -> Result<String, prometheus::Error> {
        let encoder = prometheus::TextEncoder::new();
        let metric_families = self.registry.gather();
        encoder.encode_to_string(&metric_families)
    }

    /// Record a custom metric
    pub fn record_custom_metric(&self, name: String, value: f64, labels: HashMap<String, String>) {
        let mut custom_metrics = self.custom_metrics.lock().unwrap();
        let metric = custom_metrics
            .entry(name.clone())
            .or_insert_with(|| CustomMetric::new(name));

        metric.record(value, labels);
    }

    /// Get custom metric
    pub fn get_custom_metric(&self, name: &str) -> Option<CustomMetric> {
        let custom_metrics = self.custom_metrics.lock().unwrap();
        custom_metrics.get(name).cloned()
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new().expect("Failed to create metrics collector")
    }
}

/// Workflow-specific metrics
#[derive(Clone)]
pub struct WorkflowMetrics {
    pub created_total: IntCounterVec,
    pub updated_total: IntCounterVec,
    pub deleted_total: IntCounterVec,
    pub started_total: IntCounterVec,
    pub completed_total: IntCounterVec,
    pub failed_total: IntCounterVec,
    pub active_workflows: IntGaugeVec,
    pub execution_duration: HistogramVec,
}

impl WorkflowMetrics {
    fn new() -> Result<Self, prometheus::Error> {
        Ok(Self {
            created_total: IntCounterVec::new(
                Opts::new(
                    "workflow_created_total",
                    "Total number of workflows created",
                ),
                &["tenant_id", "user_id", "workflow_type"],
            )?,
            updated_total: IntCounterVec::new(
                Opts::new(
                    "workflow_updated_total",
                    "Total number of workflows updated",
                ),
                &["tenant_id", "user_id", "workflow_type"],
            )?,
            deleted_total: IntCounterVec::new(
                Opts::new(
                    "workflow_deleted_total",
                    "Total number of workflows deleted",
                ),
                &["tenant_id", "user_id", "workflow_type"],
            )?,
            started_total: IntCounterVec::new(
                Opts::new(
                    "workflow_started_total",
                    "Total number of workflows started",
                ),
                &["tenant_id", "workflow_id", "workflow_type"],
            )?,
            completed_total: IntCounterVec::new(
                Opts::new(
                    "workflow_completed_total",
                    "Total number of workflows completed",
                ),
                &["tenant_id", "workflow_id", "workflow_type", "status"],
            )?,
            failed_total: IntCounterVec::new(
                Opts::new("workflow_failed_total", "Total number of workflows failed"),
                &["tenant_id", "workflow_id", "workflow_type", "error_type"],
            )?,
            active_workflows: IntGaugeVec::new(
                Opts::new("workflow_active", "Number of active workflows"),
                &["tenant_id", "workflow_type"],
            )?,
            execution_duration: HistogramVec::new(
                HistogramOpts::new(
                    "workflow_execution_duration_seconds",
                    "Workflow execution duration in seconds",
                ),
                &["tenant_id", "workflow_type", "status"],
            )?,
        })
    }

    /// Record workflow creation
    pub fn record_workflow_created(&self, tenant_id: &str, user_id: &str, workflow_type: &str) {
        self.created_total
            .with_label_values(&[tenant_id, user_id, workflow_type])
            .inc();
    }

    /// Record workflow update
    pub fn record_workflow_updated(&self, tenant_id: &str, user_id: &str, workflow_type: &str) {
        self.updated_total
            .with_label_values(&[tenant_id, user_id, workflow_type])
            .inc();
    }

    /// Record workflow deletion
    pub fn record_workflow_deleted(&self, tenant_id: &str, user_id: &str, workflow_type: &str) {
        self.deleted_total
            .with_label_values(&[tenant_id, user_id, workflow_type])
            .inc();
    }

    /// Record workflow start
    pub fn record_workflow_started(&self, tenant_id: &str, workflow_id: &str, workflow_type: &str) {
        self.started_total
            .with_label_values(&[tenant_id, workflow_id, workflow_type])
            .inc();

        self.active_workflows
            .with_label_values(&[tenant_id, workflow_type])
            .inc();
    }

    /// Record workflow completion
    pub fn record_workflow_completed(
        &self,
        tenant_id: &str,
        workflow_id: &str,
        workflow_type: &str,
        status: &str,
        duration: Duration,
    ) {
        self.completed_total
            .with_label_values(&[tenant_id, workflow_id, workflow_type, status])
            .inc();

        self.active_workflows
            .with_label_values(&[tenant_id, workflow_type])
            .dec();

        self.execution_duration
            .with_label_values(&[tenant_id, workflow_type, status])
            .observe(duration.as_secs_f64());
    }

    /// Record workflow failure
    pub fn record_workflow_failed(
        &self,
        tenant_id: &str,
        workflow_id: &str,
        workflow_type: &str,
        error_type: &str,
        duration: Duration,
    ) {
        self.failed_total
            .with_label_values(&[tenant_id, workflow_id, workflow_type, error_type])
            .inc();

        self.active_workflows
            .with_label_values(&[tenant_id, workflow_type])
            .dec();

        self.execution_duration
            .with_label_values(&[tenant_id, workflow_type, "failed"])
            .observe(duration.as_secs_f64());
    }
}

/// Execution-specific metrics
#[derive(Clone)]
pub struct ExecutionMetrics {
    pub started_total: IntCounterVec,
    pub completed_total: IntCounterVec,
    pub failed_total: IntCounterVec,
    pub retried_total: IntCounterVec,
    pub cancelled_total: IntCounterVec,
    pub active_executions: IntGaugeVec,
    pub execution_duration: HistogramVec,
    pub queue_size: IntGaugeVec,
}

impl ExecutionMetrics {
    fn new() -> Result<Self, prometheus::Error> {
        Ok(Self {
            started_total: IntCounterVec::new(
                Opts::new(
                    "execution_started_total",
                    "Total number of executions started",
                ),
                &["tenant_id", "workflow_type", "execution_type"],
            )?,
            completed_total: IntCounterVec::new(
                Opts::new(
                    "execution_completed_total",
                    "Total number of executions completed",
                ),
                &["tenant_id", "workflow_type", "execution_type", "status"],
            )?,
            failed_total: IntCounterVec::new(
                Opts::new(
                    "execution_failed_total",
                    "Total number of executions failed",
                ),
                &["tenant_id", "workflow_type", "execution_type", "error_type"],
            )?,
            retried_total: IntCounterVec::new(
                Opts::new(
                    "execution_retried_total",
                    "Total number of execution retries",
                ),
                &["tenant_id", "workflow_type", "execution_type"],
            )?,
            cancelled_total: IntCounterVec::new(
                Opts::new(
                    "execution_cancelled_total",
                    "Total number of executions cancelled",
                ),
                &["tenant_id", "workflow_type", "execution_type"],
            )?,
            active_executions: IntGaugeVec::new(
                Opts::new("execution_active", "Number of active executions"),
                &["tenant_id", "workflow_type", "execution_type"],
            )?,
            execution_duration: HistogramVec::new(
                HistogramOpts::new(
                    "execution_duration_seconds",
                    "Execution duration in seconds",
                ),
                &["tenant_id", "workflow_type", "execution_type", "status"],
            )?,
            queue_size: IntGaugeVec::new(
                Opts::new("execution_queue_size", "Number of executions in queue"),
                &["tenant_id", "queue_type"],
            )?,
        })
    }

    /// Record execution start
    pub fn record_execution_started(
        &self,
        tenant_id: &str,
        workflow_type: &str,
        execution_type: &str,
    ) {
        self.started_total
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .inc();

        self.active_executions
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .inc();
    }

    /// Record execution completion
    pub fn record_execution_completed(
        &self,
        tenant_id: &str,
        workflow_type: &str,
        execution_type: &str,
        status: &str,
        duration: Duration,
    ) {
        self.completed_total
            .with_label_values(&[tenant_id, workflow_type, execution_type, status])
            .inc();

        self.active_executions
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .dec();

        self.execution_duration
            .with_label_values(&[tenant_id, workflow_type, execution_type, status])
            .observe(duration.as_secs_f64());
    }

    /// Record execution failure
    pub fn record_execution_failed(
        &self,
        tenant_id: &str,
        workflow_type: &str,
        execution_type: &str,
        error_type: &str,
        duration: Duration,
    ) {
        self.failed_total
            .with_label_values(&[tenant_id, workflow_type, execution_type, error_type])
            .inc();

        self.active_executions
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .dec();

        self.execution_duration
            .with_label_values(&[tenant_id, workflow_type, execution_type, "failed"])
            .observe(duration.as_secs_f64());
    }

    /// Record execution retry
    pub fn record_execution_retry(
        &self,
        tenant_id: &str,
        workflow_type: &str,
        execution_type: &str,
    ) {
        self.retried_total
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .inc();
    }

    /// Record execution cancellation
    pub fn record_execution_cancelled(
        &self,
        tenant_id: &str,
        workflow_type: &str,
        execution_type: &str,
        duration: Duration,
    ) {
        self.cancelled_total
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .inc();

        self.active_executions
            .with_label_values(&[tenant_id, workflow_type, execution_type])
            .dec();

        self.execution_duration
            .with_label_values(&[tenant_id, workflow_type, execution_type, "cancelled"])
            .observe(duration.as_secs_f64());
    }

    /// Update queue size
    pub fn update_queue_size(&self, tenant_id: &str, queue_type: &str, size: i64) {
        self.queue_size
            .with_label_values(&[tenant_id, queue_type])
            .set(size);
    }
}

/// Performance and system metrics
#[derive(Clone)]
pub struct PerformanceMetrics {
    pub http_requests_total: IntCounterVec,
    pub http_request_duration: HistogramVec,
    pub database_operations_total: IntCounterVec,
    pub database_operation_duration: HistogramVec,
    pub temporal_operations_total: IntCounterVec,
    pub temporal_operation_duration: HistogramVec,
    pub memory_usage: Gauge,
    pub cpu_usage: Gauge,
    pub active_connections: IntGaugeVec,
}

impl PerformanceMetrics {
    fn new() -> Result<Self, prometheus::Error> {
        Ok(Self {
            http_requests_total: IntCounterVec::new(
                Opts::new("http_requests_total", "Total number of HTTP requests"),
                &["method", "endpoint", "status_code"],
            )?,
            http_request_duration: HistogramVec::new(
                HistogramOpts::new(
                    "http_request_duration_seconds",
                    "HTTP request duration in seconds",
                ),
                &["method", "endpoint", "status_code"],
            )?,
            database_operations_total: IntCounterVec::new(
                Opts::new(
                    "database_operations_total",
                    "Total number of database operations",
                ),
                &["operation", "table", "status"],
            )?,
            database_operation_duration: HistogramVec::new(
                HistogramOpts::new(
                    "database_operation_duration_seconds",
                    "Database operation duration in seconds",
                ),
                &["operation", "table", "status"],
            )?,
            temporal_operations_total: IntCounterVec::new(
                Opts::new(
                    "temporal_operations_total",
                    "Total number of Temporal operations",
                ),
                &["operation", "status"],
            )?,
            temporal_operation_duration: HistogramVec::new(
                HistogramOpts::new(
                    "temporal_operation_duration_seconds",
                    "Temporal operation duration in seconds",
                ),
                &["operation", "status"],
            )?,
            memory_usage: Gauge::new("memory_usage_bytes", "Memory usage in bytes")?,
            cpu_usage: Gauge::new("cpu_usage_percent", "CPU usage percentage")?,
            active_connections: IntGaugeVec::new(
                Opts::new("active_connections", "Number of active connections"),
                &["connection_type"],
            )?,
        })
    }

    /// Record HTTP request
    pub fn record_http_request(
        &self,
        method: &str,
        endpoint: &str,
        status_code: &str,
        duration: Duration,
    ) {
        self.http_requests_total
            .with_label_values(&[method, endpoint, status_code])
            .inc();

        self.http_request_duration
            .with_label_values(&[method, endpoint, status_code])
            .observe(duration.as_secs_f64());
    }

    /// Record database operation
    pub fn record_database_operation(
        &self,
        operation: &str,
        table: &str,
        status: &str,
        duration: Duration,
    ) {
        self.database_operations_total
            .with_label_values(&[operation, table, status])
            .inc();

        self.database_operation_duration
            .with_label_values(&[operation, table, status])
            .observe(duration.as_secs_f64());
    }

    /// Record Temporal operation
    pub fn record_temporal_operation(&self, operation: &str, status: &str, duration: Duration) {
        self.temporal_operations_total
            .with_label_values(&[operation, status])
            .inc();

        self.temporal_operation_duration
            .with_label_values(&[operation, status])
            .observe(duration.as_secs_f64());
    }

    /// Update memory usage
    pub fn update_memory_usage(&self, bytes: f64) {
        self.memory_usage.set(bytes);
    }

    /// Update CPU usage
    pub fn update_cpu_usage(&self, percentage: f64) {
        self.cpu_usage.set(percentage);
    }

    /// Update active connections
    pub fn update_active_connections(&self, connection_type: &str, count: i64) {
        self.active_connections
            .with_label_values(&[connection_type])
            .set(count);
    }
}

/// Custom metric for application-specific measurements
#[derive(Debug, Clone)]
pub struct CustomMetric {
    name: String,
    values: Vec<MetricValue>,
}

#[derive(Debug, Clone)]
pub struct MetricValue {
    value: f64,
    labels: HashMap<String, String>,
    timestamp: Instant,
}

impl CustomMetric {
    fn new(name: String) -> Self {
        Self {
            name,
            values: Vec::new(),
        }
    }

    fn record(&mut self, value: f64, labels: HashMap<String, String>) {
        self.values.push(MetricValue {
            value,
            labels,
            timestamp: Instant::now(),
        });

        // Keep only last 1000 values to prevent memory growth
        if self.values.len() > 1000 {
            self.values.drain(0..self.values.len() - 1000);
        }
    }

    /// Get the latest value
    pub fn latest_value(&self) -> Option<f64> {
        self.values.last().map(|v| v.value)
    }

    /// Get average value over the last n entries
    pub fn average_value(&self, count: usize) -> Option<f64> {
        if self.values.is_empty() {
            return None;
        }

        let start_index = self.values.len().saturating_sub(count);
        let values: Vec<f64> = self.values[start_index..].iter().map(|v| v.value).collect();

        if values.is_empty() {
            None
        } else {
            Some(values.iter().sum::<f64>() / values.len() as f64)
        }
    }

    /// Get values with specific labels
    pub fn values_with_labels(&self, labels: &HashMap<String, String>) -> Vec<f64> {
        self.values
            .iter()
            .filter(|v| {
                labels.iter().all(|(k, v_val)| {
                    v.labels
                        .get(k)
                        .map_or(false, |label_val| label_val == v_val)
                })
            })
            .map(|v| v.value)
            .collect()
    }
}

/// Timer utility for measuring operation duration
pub struct Timer {
    start: Instant,
    name: String,
}

impl Timer {
    /// Start a new timer
    pub fn start(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
        }
    }

    /// Get elapsed duration
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    /// Stop the timer and return duration
    pub fn stop(self) -> Duration {
        let duration = self.elapsed();
        tracing::debug!("Timer '{}' completed in {:?}", self.name, duration);
        duration
    }
}

/// Convenience functions for common metrics operations
pub fn increment_counter(counter: &IntCounter) {
    counter.inc();
}

pub fn increment_counter_by(counter: &IntCounter, value: u64) {
    counter.inc_by(value);
}

pub fn set_gauge(gauge: &IntGauge, value: i64) {
    gauge.set(value);
}

pub fn record_histogram(histogram: &Histogram, value: f64) {
    histogram.observe(value);
}

/// Health check metrics
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthMetrics {
    pub uptime_seconds: u64,
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub active_workflows: u64,
    pub active_executions: u64,
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f64,
    pub database_connections: u32,
    pub temporal_connections: u32,
}

impl Default for HealthMetrics {
    fn default() -> Self {
        Self {
            uptime_seconds: 0,
            total_requests: 0,
            successful_requests: 0,
            failed_requests: 0,
            active_workflows: 0,
            active_executions: 0,
            memory_usage_bytes: 0,
            cpu_usage_percent: 0.0,
            database_connections: 0,
            temporal_connections: 0,
        }
    }
}

/// System resource monitor
pub struct ResourceMonitor {
    start_time: Instant,
}

impl ResourceMonitor {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
        }
    }

    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    pub fn memory_usage(&self) -> u64 {
        // This would be implemented with system-specific calls
        // For now, return a placeholder
        0
    }

    pub fn cpu_usage(&self) -> f64 {
        // This would be implemented with system-specific calls
        // For now, return a placeholder
        0.0
    }
}

impl Default for ResourceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector_creation() {
        let collector = MetricsCollector::new();
        assert!(collector.is_ok());
    }

    #[test]
    fn test_workflow_metrics() {
        let metrics = WorkflowMetrics::new().unwrap();

        metrics.record_workflow_created("tenant1", "user1", "test_workflow");
        metrics.record_workflow_started("tenant1", "workflow1", "test_workflow");

        // Metrics should be recorded (values would be checked in integration tests)
    }

    #[test]
    fn test_execution_metrics() {
        let metrics = ExecutionMetrics::new().unwrap();

        metrics.record_execution_started("tenant1", "test_workflow", "activity");
        metrics.record_execution_completed(
            "tenant1",
            "test_workflow",
            "activity",
            "success",
            Duration::from_secs(10),
        );
    }

    #[test]
    fn test_custom_metric() {
        let mut metric = CustomMetric::new("test_metric".to_string());
        let mut labels = HashMap::new();
        labels.insert("tenant".to_string(), "test".to_string());

        metric.record(10.0, labels.clone());
        metric.record(20.0, labels.clone());
        metric.record(30.0, labels);

        assert_eq!(metric.latest_value(), Some(30.0));
        assert_eq!(metric.average_value(3), Some(20.0));
    }

    #[test]
    fn test_timer() {
        let timer = Timer::start("test_operation");
        std::thread::sleep(Duration::from_millis(10));
        let duration = timer.stop();

        assert!(duration >= Duration::from_millis(10));
    }

    #[test]
    fn test_resource_monitor() {
        let monitor = ResourceMonitor::new();
        std::thread::sleep(Duration::from_millis(10));

        let uptime = monitor.uptime();
        assert!(uptime >= Duration::from_millis(10));
    }
}
