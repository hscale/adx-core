//! ADX Core Analytics Service
//!
//! This service provides analytics, reporting, and business intelligence capabilities
//! for the ADX Core platform. It collects, processes, and analyzes user behavior,
//! workflow performance, and business metrics.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    compression::CompressionLayer,
};
use tracing::{info, warn};
use uuid::Uuid;

mod config;
mod database;
mod handlers;
mod models;
mod services;
mod middleware;
mod utils;

use config::Config;
use database::Database;
use services::AnalyticsService;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub database: Arc<Database>,
    pub analytics_service: Arc<AnalyticsService>,
}

/// Health check response
#[derive(Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}

/// Health check handler
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "analytics-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now(),
    })
}

/// Ready check handler (for Kubernetes readiness probe)
async fn ready_check(State(state): State<AppState>) -> Result<Json<HealthResponse>, StatusCode> {
    // Check database connectivity
    if state.database.ping().await.is_err() {
        warn!("Database connectivity check failed");
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }

    Ok(Json(HealthResponse {
        status: "ready".to_string(),
        service: "analytics-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now(),
    }))
}

/// Metrics endpoint for Prometheus
async fn metrics() -> String {
    // TODO: Implement Prometheus metrics collection
    format!(
        "# HELP analytics_requests_total Total number of analytics requests\n\
         # TYPE analytics_requests_total counter\n\
         analytics_requests_total 0\n"
    )
}

/// Create the main application router
fn create_router(state: AppState) -> Router {
    Router::new()
        // Health and monitoring endpoints
        .route("/health", get(health_check))
        .route("/ready", get(ready_check))
        .route("/metrics", get(metrics))

        // API routes (v1)
        .nest("/api/v1", create_v1_routes())

        // Add middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(CorsLayer::permissive()) // TODO: Configure CORS properly for production
        )
        .with_state(state)
}

/// Create v1 API routes
fn create_v1_routes() -> Router<AppState> {
    Router::new()
        // Event tracking endpoints
        .route("/events", post(handlers::events::track_event))
        .route("/events/batch", post(handlers::events::track_events_batch))

        // User analytics endpoints
        .route("/analytics/users", get(handlers::users::get_user_analytics))
        .route("/analytics/users/:user_id", get(handlers::users::get_user_details))

        // Workflow analytics endpoints
        .route("/analytics/workflows", get(handlers::workflows::get_workflow_analytics))
        .route("/analytics/workflows/:workflow_id", get(handlers::workflows::get_workflow_details))

        // Tenant analytics endpoints
        .route("/analytics/tenants", get(handlers::tenants::get_tenant_analytics))
        .route("/analytics/tenants/:tenant_id", get(handlers::tenants::get_tenant_details))

        // Dashboard and reports endpoints
        .route("/dashboards", get(handlers::dashboards::list_dashboards))
        .route("/dashboards/:id", get(handlers::dashboards::get_dashboard))
        .route("/reports", get(handlers::reports::list_reports))
        .route("/reports/:id", get(handlers::reports::get_report))
        .route("/reports/:id/generate", post(handlers::reports::generate_report))

        // Real-time analytics endpoints
        .route("/realtime/metrics", get(handlers::realtime::get_realtime_metrics))
        .route("/realtime/alerts", get(handlers::realtime::get_active_alerts))
}

/// Initialize logging and tracing
fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "analytics_service=debug,tower_http=debug".into()),
        )
        .init();
}

/// Application entry point
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize tracing
    init_tracing();

    info!("Starting ADX Core Analytics Service v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let config = Arc::new(Config::from_env()?);
    info!("Configuration loaded successfully");

    // Initialize database connection
    let database = Arc::new(Database::new(&config.database_url).await?);
    info!("Database connection established");

    // Run database migrations
    database.migrate().await?;
    info!("Database migrations completed");

    // Initialize analytics service
    let analytics_service = Arc::new(AnalyticsService::new(
        database.clone(),
        config.clone(),
    ).await?);
    info!("Analytics service initialized");

    // Create application state
    let app_state = AppState {
        config: config.clone(),
        database,
        analytics_service,
    };

    // Create the application router
    let app = create_router(app_state);

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = TcpListener::bind(&addr).await?;

    info!("Analytics service listening on {}", addr);

    // Start background tasks
    tokio::spawn(async move {
        // TODO: Start background analytics processing tasks
        info!("Background analytics processing started");
    });

    // Start the server
    axum::serve(listener, app)
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_health_check() {
        // Create a minimal app state for testing
        let config = Arc::new(Config::default());
        let database = Arc::new(Database::mock());
        let analytics_service = Arc::new(AnalyticsService::mock());

        let app_state = AppState {
            config,
            database,
            analytics_service,
        };

        let app = create_router(app_state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/health").await;
        assert_eq!(response.status_code(), 200);

        let health: HealthResponse = response.json();
        assert_eq!(health.status, "healthy");
        assert_eq!(health.service, "analytics-service");
    }

    #[tokio::test]
    async fn test_metrics_endpoint() {
        let config = Arc::new(Config::default());
        let database = Arc::new(Database::mock());
        let analytics_service = Arc::new(AnalyticsService::mock());

        let app_state = AppState {
            config,
            database,
            analytics_service,
        };

        let app = create_router(app_state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/metrics").await;
        assert_eq!(response.status_code(), 200);
        assert!(response.text().contains("analytics_requests_total"));
    }
}
