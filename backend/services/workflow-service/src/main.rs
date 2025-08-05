//! ADX CORE Workflow Service
//!
//! Central Temporal workflow orchestrator for the ADX CORE platform.
//! Provides workflow management, execution, monitoring, and template services.

use anyhow::{Context, Result};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
    middleware,
};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::signal;
use tower::{ServiceBuilder, timeout::TimeoutLayer};
use tower_http::{
    cors::{CorsLayer, Any},
    trace::TraceLayer,
    compression::CompressionLayer,
};
use tracing::{info, error, debug, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod handlers;
mod models;
mod services;
mod repositories;
mod workflows;
mod activities;
mod templates;
mod temporal;
mod utils;

use config::Config;
use handlers::{
    workflow_handler, execution_handler, template_handler,
    monitoring_handler, scheduler_handler
};
use services::{
    WorkflowService, ExecutionService, TemplateService,
    MonitoringService, SchedulerService
};
use repositories::{
    WorkflowRepository, ExecutionRepository, TemplateRepository,
    MetricsRepository
};
use temporal::TemporalClient;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub workflow_service: Arc<WorkflowService>,
    pub execution_service: Arc<ExecutionService>,
    pub template_service: Arc<TemplateService>,
    pub monitoring_service: Arc<MonitoringService>,
    pub scheduler_service: Arc<SchedulerService>,
    pub temporal_client: Arc<TemporalClient>,
    pub config: Arc<Config>,
}

/// Health check response
#[derive(serde::Serialize)]
struct HealthResponse {
    status: String,
    version: String,
    service: String,
    timestamp: chrono::DateTime<chrono::Utc>,
    dependencies: serde_json::Value,
}

/// Health check handler
async fn health_check(State(state): State<AppState>) -> Result<Json<HealthResponse>, StatusCode> {
    let mut dependencies = serde_json::Map::new();

    // Check database connection
    match state.workflow_service.health_check().await {
        Ok(_) => dependencies.insert("database".to_string(), serde_json::Value::String("healthy".to_string())),
        Err(_) => dependencies.insert("database".to_string(), serde_json::Value::String("unhealthy".to_string())),
    };

    // Check Temporal connection
    match state.temporal_client.health_check().await {
        Ok(_) => dependencies.insert("temporal".to_string(), serde_json::Value::String("healthy".to_string())),
        Err(_) => dependencies.insert("temporal".to_string(), serde_json::Value::String("unhealthy".to_string())),
    };

    // Check Redis connection (if configured)
    if let Some(redis_url) = &state.config.redis_url {
        match redis::Client::open(redis_url.clone()) {
            Ok(client) => {
                match client.get_connection() {
                    Ok(_) => dependencies.insert("redis".to_string(), serde_json::Value::String("healthy".to_string())),
                    Err(_) => dependencies.insert("redis".to_string(), serde_json::Value::String("unhealthy".to_string())),
                }
            },
            Err(_) => dependencies.insert("redis".to_string(), serde_json::Value::String("unhealthy".to_string())),
        };
    }

    Ok(Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        service: "workflow-service".to_string(),
        timestamp: chrono::Utc::now(),
        dependencies: serde_json::Value::Object(dependencies),
    }))
}

/// Metrics endpoint handler
async fn metrics_handler(State(state): State<AppState>) -> Result<String, StatusCode> {
    match state.monitoring_service.get_prometheus_metrics().await {
        Ok(metrics) => Ok(metrics),
        Err(e) => {
            error!("Failed to get metrics: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Create application router with all routes
fn create_router(state: AppState) -> Router {
    Router::new()
        // Health and metrics endpoints
        .route("/health", get(health_check))
        .route("/metrics", get(metrics_handler))

        // Workflow management endpoints
        .route("/api/v1/workflows", get(workflow_handler::list_workflows))
        .route("/api/v1/workflows", post(workflow_handler::create_workflow))
        .route("/api/v1/workflows/:id", get(workflow_handler::get_workflow))
        .route("/api/v1/workflows/:id", post(workflow_handler::update_workflow))
        .route("/api/v1/workflows/:id", axum::routing::delete(workflow_handler::delete_workflow))
        .route("/api/v1/workflows/:id/start", post(workflow_handler::start_workflow))
        .route("/api/v1/workflows/:id/stop", post(workflow_handler::stop_workflow))
        .route("/api/v1/workflows/:id/pause", post(workflow_handler::pause_workflow))
        .route("/api/v1/workflows/:id/resume", post(workflow_handler::resume_workflow))
        .route("/api/v1/workflows/:id/signal", post(workflow_handler::signal_workflow))

        // Workflow execution endpoints
        .route("/api/v1/executions", get(execution_handler::list_executions))
        .route("/api/v1/executions/:id", get(execution_handler::get_execution))
        .route("/api/v1/executions/:id/history", get(execution_handler::get_execution_history))
        .route("/api/v1/executions/:id/activities", get(execution_handler::get_execution_activities))
        .route("/api/v1/executions/:id/cancel", post(execution_handler::cancel_execution))
        .route("/api/v1/executions/:id/retry", post(execution_handler::retry_execution))

        // Template management endpoints
        .route("/api/v1/templates", get(template_handler::list_templates))
        .route("/api/v1/templates", post(template_handler::create_template))
        .route("/api/v1/templates/:id", get(template_handler::get_template))
        .route("/api/v1/templates/:id", post(template_handler::update_template))
        .route("/api/v1/templates/:id", axum::routing::delete(template_handler::delete_template))
        .route("/api/v1/templates/:id/instantiate", post(template_handler::instantiate_template))

        // Monitoring endpoints
        .route("/api/v1/monitoring/stats", get(monitoring_handler::get_stats))
        .route("/api/v1/monitoring/metrics", get(monitoring_handler::get_metrics))
        .route("/api/v1/monitoring/alerts", get(monitoring_handler::get_alerts))
        .route("/api/v1/monitoring/health", get(monitoring_handler::get_health))

        // Scheduler endpoints
        .route("/api/v1/schedules", get(scheduler_handler::list_schedules))
        .route("/api/v1/schedules", post(scheduler_handler::create_schedule))
        .route("/api/v1/schedules/:id", get(scheduler_handler::get_schedule))
        .route("/api/v1/schedules/:id", post(scheduler_handler::update_schedule))
        .route("/api/v1/schedules/:id", axum::routing::delete(scheduler_handler::delete_schedule))
        .route("/api/v1/schedules/:id/trigger", post(scheduler_handler::trigger_schedule))

        // Add middleware layers
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(CorsLayer::new()
                    .allow_origin(Any)
                    .allow_headers(Any)
                    .allow_methods(Any))
        )
        .with_state(state)
}

/// Initialize tracing/logging
fn init_tracing() -> Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "workflow_service=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    Ok(())
}

/// Initialize database connection pool
async fn init_database(config: &Config) -> Result<sqlx::PgPool> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .min_connections(config.database.min_connections)
        .connect_timeout(Duration::from_secs(config.database.connect_timeout))
        .idle_timeout(Duration::from_secs(config.database.idle_timeout))
        .connect(&config.database.url)
        .await
        .context("Failed to connect to database")?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("Failed to run database migrations")?;

    info!("Database connection pool initialized successfully");
    Ok(pool)
}

/// Initialize Redis connection (optional)
async fn init_redis(config: &Config) -> Result<Option<redis::Client>> {
    if let Some(redis_url) = &config.redis_url {
        let client = redis::Client::open(redis_url.clone())
            .context("Failed to create Redis client")?;

        // Test connection
        let mut conn = client.get_connection()
            .context("Failed to connect to Redis")?;

        let _: String = redis::cmd("PING")
            .query(&mut conn)
            .context("Failed to ping Redis")?;

        info!("Redis connection initialized successfully");
        Ok(Some(client))
    } else {
        info!("Redis not configured, skipping initialization");
        Ok(None)
    }
}

/// Initialize Temporal client and worker
async fn init_temporal(config: &Config) -> Result<TemporalClient> {
    let temporal_client = TemporalClient::new(&config.temporal)
        .await
        .context("Failed to create Temporal client")?;

    // Start Temporal worker in background
    let worker_config = config.temporal.clone();
    let client_for_worker = temporal_client.clone();

    tokio::spawn(async move {
        if let Err(e) = client_for_worker.start_worker(worker_config).await {
            error!("Temporal worker failed: {}", e);
        }
    });

    info!("Temporal client and worker initialized successfully");
    Ok(temporal_client)
}

/// Initialize all services
async fn init_services(
    config: Arc<Config>,
    db_pool: sqlx::PgPool,
    redis_client: Option<redis::Client>,
    temporal_client: Arc<TemporalClient>,
) -> Result<AppState> {
    // Initialize repositories
    let workflow_repo = Arc::new(WorkflowRepository::new(db_pool.clone()));
    let execution_repo = Arc::new(ExecutionRepository::new(db_pool.clone()));
    let template_repo = Arc::new(TemplateRepository::new(db_pool.clone()));
    let metrics_repo = Arc::new(MetricsRepository::new(db_pool.clone()));

    // Initialize services
    let workflow_service = Arc::new(
        WorkflowService::new(
            workflow_repo.clone(),
            temporal_client.clone(),
            config.clone(),
        )
    );

    let execution_service = Arc::new(
        ExecutionService::new(
            execution_repo.clone(),
            temporal_client.clone(),
            config.clone(),
        )
    );

    let template_service = Arc::new(
        TemplateService::new(
            template_repo.clone(),
            workflow_service.clone(),
            config.clone(),
        )
    );

    let monitoring_service = Arc::new(
        MonitoringService::new(
            metrics_repo.clone(),
            temporal_client.clone(),
            redis_client,
            config.clone(),
        )
    );

    let scheduler_service = Arc::new(
        SchedulerService::new(
            workflow_service.clone(),
            temporal_client.clone(),
            config.clone(),
        )
    );

    info!("All services initialized successfully");

    Ok(AppState {
        workflow_service,
        execution_service,
        template_service,
        monitoring_service,
        scheduler_service,
        temporal_client,
        config,
    })
}

/// Graceful shutdown handler
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutdown signal received, starting graceful shutdown");
}

/// Main application entry point
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting ADX CORE Workflow Service v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = Arc::new(Config::from_env()?);
    debug!("Configuration loaded successfully");

    // Initialize database
    let db_pool = init_database(&config).await?;

    // Initialize Redis (optional)
    let redis_client = init_redis(&config).await?;

    // Initialize Temporal
    let temporal_client = Arc::new(init_temporal(&config).await?);

    // Initialize services
    let app_state = init_services(
        config.clone(),
        db_pool,
        redis_client,
        temporal_client,
    ).await?;

    // Create router
    let app = create_router(app_state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("Failed to bind to address")?;

    // Start server with graceful shutdown
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("Server error")?;

    info!("ADX CORE Workflow Service shutdown complete");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_health_endpoint() {
        let config = Arc::new(Config::default());

        // Mock minimal state for testing
        let app_state = AppState {
            workflow_service: Arc::new(WorkflowService::new_mock()),
            execution_service: Arc::new(ExecutionService::new_mock()),
            template_service: Arc::new(TemplateService::new_mock()),
            monitoring_service: Arc::new(MonitoringService::new_mock()),
            scheduler_service: Arc::new(SchedulerService::new_mock()),
            temporal_client: Arc::new(TemporalClient::new_mock()),
            config,
        };

        let app = create_router(app_state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/health").await;
        assert_eq!(response.status_code(), 200);

        let health: HealthResponse = response.json();
        assert_eq!(health.status, "healthy");
        assert_eq!(health.service, "workflow-service");
    }

    #[tokio::test]
    async fn test_metrics_endpoint() {
        let config = Arc::new(Config::default());

        let app_state = AppState {
            workflow_service: Arc::new(WorkflowService::new_mock()),
            execution_service: Arc::new(ExecutionService::new_mock()),
            template_service: Arc::new(TemplateService::new_mock()),
            monitoring_service: Arc::new(MonitoringService::new_mock()),
            scheduler_service: Arc::new(SchedulerService::new_mock()),
            temporal_client: Arc::new(TemporalClient::new_mock()),
            config,
        };

        let app = create_router(app_state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/metrics").await;
        assert_eq!(response.status_code(), 200);

        let metrics_text = response.text();
        assert!(!metrics_text.is_empty());
    }
}
