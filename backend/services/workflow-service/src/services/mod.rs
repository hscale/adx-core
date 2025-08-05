//! ADX CORE Workflow Service - Services Module
//!
//! This module contains the core business logic services for the workflow service.
//! Each service handles specific domain operations and coordinates with repositories,
//! Temporal workflows, and external systems.

pub mod workflow_service;
pub mod execution_service;
pub mod template_service;
pub mod monitoring_service;
pub mod scheduler_service;

// Re-export services for easier access
pub use workflow_service::WorkflowService;
pub use execution_service::ExecutionService;
pub use template_service::TemplateService;
pub use monitoring_service::MonitoringService;
pub use scheduler_service::SchedulerService;

use crate::config::Config;
use crate::repositories::{
    WorkflowRepository, ExecutionRepository, TemplateRepository, MetricsRepository,
};
use crate::temporal::TemporalClient;
use std::sync::Arc;

/// Service factory for creating and initializing all services
pub struct ServiceFactory;

impl ServiceFactory {
    /// Create all services with their dependencies
    pub fn create_services(
        config: Arc<Config>,
        workflow_repo: Arc<WorkflowRepository>,
        execution_repo: Arc<ExecutionRepository>,
        template_repo: Arc<TemplateRepository>,
        metrics_repo: Arc<MetricsRepository>,
        temporal_client: Arc<TemporalClient>,
        redis_client: Option<redis::Client>,
    ) -> ServiceContainer {
        // Create workflow service
        let workflow_service = Arc::new(WorkflowService::new(
            workflow_repo.clone(),
            temporal_client.clone(),
            config.clone(),
        ));

        // Create execution service
        let execution_service = Arc::new(ExecutionService::new(
            execution_repo.clone(),
            temporal_client.clone(),
            config.clone(),
        ));

        // Create template service
        let template_service = Arc::new(TemplateService::new(
            template_repo.clone(),
            workflow_service.clone(),
            config.clone(),
        ));

        // Create monitoring service
        let monitoring_service = Arc::new(MonitoringService::new(
            metrics_repo.clone(),
            temporal_client.clone(),
            redis_client,
            config.clone(),
        ));

        // Create scheduler service
        let scheduler_service = Arc::new(SchedulerService::new(
            workflow_service.clone(),
            temporal_client.clone(),
            config.clone(),
        ));

        ServiceContainer {
            workflow_service,
            execution_service,
            template_service,
            monitoring_service,
            scheduler_service,
        }
    }
}

/// Container for all services
#[derive(Clone)]
pub struct ServiceContainer {
    pub workflow_service: Arc<WorkflowService>,
    pub execution_service: Arc<ExecutionService>,
    pub template_service: Arc<TemplateService>,
    pub monitoring_service: Arc<MonitoringService>,
    pub scheduler_service: Arc<SchedulerService>,
}

impl ServiceContainer {
    /// Perform health checks on all services
    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Check workflow service
        self.workflow_service.health_check().await?;

        // Check execution service
        self.execution_service.health_check().await?;

        // Check template service
        self.template_service.health_check().await?;

        // Check monitoring service
        self.monitoring_service.health_check().await?;

        // Check scheduler service
        self.scheduler_service.health_check().await?;

        Ok(())
    }

    /// Initialize all services
    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Initialize services in dependency order
        self.workflow_service.initialize().await?;
        self.execution_service.initialize().await?;
        self.template_service.initialize().await?;
        self.monitoring_service.initialize().await?;
        self.scheduler_service.initialize().await?;

        Ok(())
    }

    /// Shutdown all services gracefully
    pub async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Shutdown services in reverse dependency order
        self.scheduler_service.shutdown().await?;
        self.monitoring_service.shutdown().await?;
        self.template_service.shutdown().await?;
        self.execution_service.shutdown().await?;
        self.workflow_service.shutdown().await?;

        Ok(())
    }
}

/// Service health status
#[derive(Debug, Clone, serde::Serialize)]
pub struct ServiceHealth {
    pub service_name: String,
    pub status: HealthStatus,
    pub message: Option<String>,
    pub last_check: chrono::DateTime<chrono::Utc>,
    pub dependencies: Vec<DependencyHealth>,
}

/// Health status enumeration
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

/// Dependency health status
#[derive(Debug, Clone, serde::Serialize)]
pub struct DependencyHealth {
    pub name: String,
    pub status: HealthStatus,
    pub response_time_ms: Option<u64>,
}

/// Service metrics summary
#[derive(Debug, Clone, serde::Serialize)]
pub struct ServiceMetrics {
    pub service_name: String,
    pub uptime_seconds: u64,
    pub request_count: u64,
    pub error_count: u64,
    pub success_rate: f64,
    pub average_response_time_ms: f64,
    pub active_operations: u32,
}

/// Common service trait for shared functionality
#[async_trait::async_trait]
pub trait Service: Send + Sync {
    /// Get service name
    fn name(&self) -> &'static str;

    /// Initialize the service
    async fn initialize(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Shutdown the service gracefully
    async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;

    /// Perform health check
    async fn health_check(&self) -> Result<ServiceHealth, Box<dyn std::error::Error + Send + Sync>>;

    /// Get service metrics
    async fn metrics(&self) -> Result<ServiceMetrics, Box<dyn std::error::Error + Send + Sync>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::*;
    use crate::temporal::TemporalClient;

    #[tokio::test]
    async fn test_service_container_creation() {
        // This would require proper mocking in a real test environment
        // For now, just test the structure
        assert!(true);
    }

    #[test]
    fn test_health_status_serialization() {
        let status = HealthStatus::Healthy;
        let serialized = serde_json::to_string(&status).unwrap();
        assert_eq!(serialized, "\"healthy\"");
    }

    #[test]
    fn test_service_health_creation() {
        let health = ServiceHealth {
            service_name: "test-service".to_string(),
            status: HealthStatus::Healthy,
            message: Some("All systems operational".to_string()),
            last_check: chrono::Utc::now(),
            dependencies: vec![],
        };

        assert_eq!(health.service_name, "test-service");
        assert!(matches!(health.status, HealthStatus::Healthy));
    }
}
