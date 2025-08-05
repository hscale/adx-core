//! Repositories Module
//!
//! Database access layer for the workflow service.
//! Contains repositories for managing workflows, executions, templates, and metrics.

pub mod workflow_repository;
pub mod execution_repository;
pub mod template_repository;
pub mod metrics_repository;

// Re-export the repository structs for easier access
pub use workflow_repository::WorkflowRepository;
pub use execution_repository::ExecutionRepository;
pub use template_repository::TemplateRepository;
pub use metrics_repository::{MetricsRepository, MetricPoint, AggregatedMetric, PerformanceStats, AlertCondition, SystemHealth};

use anyhow::Result;

/// Trait for repository health checks
#[async_trait::async_trait]
pub trait RepositoryHealthCheck {
    async fn health_check(&self) -> Result<()>;
}

#[async_trait::async_trait]
impl RepositoryHealthCheck for WorkflowRepository {
    async fn health_check(&self) -> Result<()> {
        self.health_check().await
    }
}

#[async_trait::async_trait]
impl RepositoryHealthCheck for ExecutionRepository {
    async fn health_check(&self) -> Result<()> {
        self.health_check().await
    }
}

#[async_trait::async_trait]
impl RepositoryHealthCheck for TemplateRepository {
    async fn health_check(&self) -> Result<()> {
        self.health_check().await
    }
}

#[async_trait::async_trait]
impl RepositoryHealthCheck for MetricsRepository {
    async fn health_check(&self) -> Result<()> {
        self.health_check().await
    }
}

/// Repository collection for easy dependency injection
#[derive(Clone)]
pub struct Repositories {
    pub workflow: WorkflowRepository,
    pub execution: ExecutionRepository,
    pub template: TemplateRepository,
    pub metrics: MetricsRepository,
}

impl Repositories {
    /// Create new repositories collection
    pub fn new(
        workflow: WorkflowRepository,
        execution: ExecutionRepository,
        template: TemplateRepository,
        metrics: MetricsRepository,
    ) -> Self {
        Self {
            workflow,
            execution,
            template,
            metrics,
        }
    }

    /// Perform health check on all repositories
    pub async fn health_check(&self) -> Result<()> {
        self.workflow.health_check().await?;
        self.execution.health_check().await?;
        self.template.health_check().await?;
        self.metrics.health_check().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    #[tokio::test]
    #[ignore] // Ignore until test DB is set up
    async fn test_repositories_health_check() {
        // This would use a test database setup
        let pool = PgPool::connect("postgresql://test:test@localhost/test").await.unwrap();

        let repositories = Repositories::new(
            WorkflowRepository::new(pool.clone()),
            ExecutionRepository::new(pool.clone()),
            TemplateRepository::new(pool.clone()),
            MetricsRepository::new(pool.clone()),
        );

        // Should not panic
        repositories.health_check().await.unwrap();
    }
}
