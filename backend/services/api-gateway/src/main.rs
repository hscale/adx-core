//! ADX CORE - API Gateway
//!
//! High-performance API Gateway with:
//! - Request routing to backend services
//! - Rate limiting and throttling
//! - Authentication and authorization
//! - Load balancing and service discovery
//! - Circuit breaker pattern
//! - Request/response logging and metrics
//! - WebSocket proxying
//! - SSL termination

use anyhow::Result;
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{any, get},
    Router,
};
use metrics_exporter_prometheus::PrometheusHandle;
use serde_json::{json, Value};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    timeout::TimeoutLayer,
    compression::CompressionLayer,
    normalize_path::NormalizePathLayer,
};
use tracing::{info, warn, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod handlers;
mod middleware;
mod routing;
mod services;
mod rate_limiter;
mod load_balancer;
mod circuit_breaker;
mod utils;

use config::Config;
use handlers::proxy_handler;
use middleware::{
    auth_middleware, rate_limiting_middleware, metrics_middleware,
    request_logging_middleware, cors_middleware, security_headers_middleware,
};
use routing::{RouteRegistry, ServiceDiscovery};
use services::{
    health_service::HealthService,
    metrics_service::MetricsService,
    service_registry::ServiceRegistry,
};
use rate_limiter::RateLimiter;
use load_balancer::LoadBalancer;
use circuit_breaker::CircuitBreakerManager;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    /// Application configuration
    pub config: Arc<Config>,
    /// Route registry for service routing
    pub route_registry: Arc<RouteRegistry>,
    /// Service discovery for finding backend services
    pub service_discovery: Arc<ServiceDiscovery>,
    /// Service registry for health checking
    pub service_registry: Arc<ServiceRegistry>,
    /// Rate limiter for request throttling
    pub rate_limiter: Arc<RateLimiter>,
    /// Load balancer for distributing requests
    pub load_balancer: Arc<LoadBalancer>,
    /// Circuit breaker manager
    pub circuit_breaker: Arc<CircuitBreakerManager>,
    /// Health service for monitoring
    pub health_service: Arc<HealthService>,
    /// Metrics service for observability
    pub metrics_service: Arc<MetricsService>,
    /// Prometheus metrics handle
    pub metrics: PrometheusHandle,
    /// HTTP client for proxying requests
    pub http_client: reqwest::Client,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting ADX CORE API Gateway");

    // Load configuration
    let config = Arc::new(Config::from_env()?);
    info!("Configuration loaded successfully");

    // Validate configuration
    config.validate()?;
    info!("Configuration validated");

    // Initialize services
    let app_state = init_services(config).await?;
    info!("Services initialized");

    // Start service discovery
    start_service_discovery(&app_state).await?;
    info!("Service discovery started");

    // Start health monitoring
    start_health_monitoring(&app_state).await?;
    info!("Health monitoring started");

    // Create application router
    let app = create_app(app_state.clone());

    // Start metrics server
    let metrics_handle = tokio::spawn(start_metrics_server(app_state.metrics.clone()));

    // Start admin server
    let admin_handle = tokio::spawn(start_admin_server(app_state.clone()));

    // Start main HTTP server
    let addr = SocketAddr::from(([0, 0, 0, 0], app_state.config.server.port));
    info!("API Gateway starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    let server_handle = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .unwrap()
    });

    // Wait for shutdown signal
    tokio::select! {
        _ = server_handle => {},
        _ = metrics_handle => {},
        _ = admin_handle => {},
        _ = shutdown_signal() => {
            info!("Shutdown signal received, gracefully shutting down...");
        }
    }

    Ok(())
}

/// Initialize tracing subscriber
fn init_tracing() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "adx_api_gateway=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    Ok(())
}

/// Initialize all services and dependencies
async fn init_services(config: Arc<Config>) -> Result<AppState> {
    // Initialize metrics
    let metrics = metrics_exporter_prometheus::PrometheusBuilder::new()
        .install_recorder()?;

    // Initialize HTTP client with connection pooling
    let http_client = reqwest::Client::builder()
        .timeout(Duration::from_secs(config.proxy.timeout_seconds))
        .connect_timeout(Duration::from_secs(config.proxy.connect_timeout_seconds))
        .pool_max_idle_per_host(config.proxy.max_idle_connections)
        .pool_idle_timeout(Duration::from_secs(config.proxy.idle_timeout_seconds))
        .tcp_keepalive(Duration::from_secs(30))
        .http2_keep_alive_interval(Duration::from_secs(30))
        .http2_keep_alive_timeout(Duration::from_secs(10))
        .build()?;

    // Initialize service discovery
    let service_discovery = Arc::new(ServiceDiscovery::new(config.clone()).await?);

    // Initialize route registry
    let route_registry = Arc::new(RouteRegistry::new(config.clone()).await?);

    // Initialize service registry
    let service_registry = Arc::new(ServiceRegistry::new(config.clone()).await?);

    // Initialize rate limiter
    let rate_limiter = Arc::new(RateLimiter::new(config.clone()).await?);

    // Initialize load balancer
    let load_balancer = Arc::new(LoadBalancer::new(config.clone()).await?);

    // Initialize circuit breaker manager
    let circuit_breaker = Arc::new(CircuitBreakerManager::new(config.clone()).await?);

    // Initialize health service
    let health_service = Arc::new(HealthService::new(
        config.clone(),
        service_registry.clone(),
    ).await?);

    // Initialize metrics service
    let metrics_service = Arc::new(MetricsService::new(config.clone()).await?);

    Ok(AppState {
        config,
        route_registry,
        service_discovery,
        service_registry,
        rate_limiter,
        load_balancer,
        circuit_breaker,
        health_service,
        metrics_service,
        metrics,
        http_client,
    })
}

/// Start service discovery background task
async fn start_service_discovery(app_state: &AppState) -> Result<()> {
    let service_discovery = app_state.service_discovery.clone();
    let route_registry = app_state.route_registry.clone();
    let service_registry = app_state.service_registry.clone();

    tokio::spawn(async move {
        if let Err(e) = service_discovery.start_discovery(route_registry, service_registry).await {
            error!("Service discovery error: {}", e);
        }
    });

    Ok(())
}

/// Start health monitoring background task
async fn start_health_monitoring(app_state: &AppState) -> Result<()> {
    let health_service = app_state.health_service.clone();

    tokio::spawn(async move {
        if let Err(e) = health_service.start_monitoring().await {
            error!("Health monitoring error: {}", e);
        }
    });

    Ok(())
}

/// Create the main application router
fn create_app(state: AppState) -> Router {
    Router::new()
        // Health and monitoring endpoints
        .route("/health", get(health_check))
        .route("/readiness", get(readiness_check))
        .route("/version", get(version_check))

        // Catch-all route for proxying to backend services
        .route("/*path", any(proxy_handler))
        .fallback(proxy_handler)

        .layer(
            ServiceBuilder::new()
                // Request normalization (remove double slashes, etc.)
                .layer(NormalizePathLayer::trim_trailing_slash())

                // Security headers
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    security_headers_middleware,
                ))

                // CORS handling
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    cors_middleware,
                ))

                // Request logging and tracing
                .layer(TraceLayer::new_for_http())
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    request_logging_middleware,
                ))

                // Metrics collection
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    metrics_middleware,
                ))

                // Rate limiting
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    rate_limiting_middleware,
                ))

                // Authentication and authorization
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                ))

                // Timeout for all requests
                .layer(TimeoutLayer::new(Duration::from_secs(300)))

                // Response compression
                .layer(CompressionLayer::new())
        )
        .with_state(state)
}

/// Start metrics server on separate port
async fn start_metrics_server(metrics: PrometheusHandle) -> Result<()> {
    let metrics_app = Router::new()
        .route("/metrics", get(move || async move { metrics.render() }));

    let addr = SocketAddr::from(([0, 0, 0, 0], 9090));
    info!("Metrics server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, metrics_app).await?;

    Ok(())
}

/// Start admin server for gateway management
async fn start_admin_server(state: AppState) -> Result<()> {
    let admin_app = Router::new()
        .route("/admin/routes", get(handlers::admin::list_routes))
        .route("/admin/services", get(handlers::admin::list_services))
        .route("/admin/health", get(handlers::admin::service_health))
        .route("/admin/config", get(handlers::admin::get_config))
        .route("/admin/metrics", get(handlers::admin::get_metrics))
        .route("/admin/reload", axum::routing::post(handlers::admin::reload_config))
        .with_state(state.clone());

    let addr = SocketAddr::from(([127, 0, 0, 1], 8081)); // Admin interface on localhost only
    info!("Admin server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, admin_app).await?;

    Ok(())
}

/// Health check endpoint
async fn health_check(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    match state.health_service.check_gateway_health().await {
        Ok(health_status) => {
            if health_status.healthy {
                Ok(Json(json!({
                    "status": "healthy",
                    "service": "api-gateway",
                    "version": env!("CARGO_PKG_VERSION"),
                    "timestamp": chrono::Utc::now().to_rfc3339(),
                    "uptime_seconds": health_status.uptime_seconds,
                    "active_connections": health_status.active_connections,
                    "total_requests": health_status.total_requests,
                    "backend_services": health_status.backend_services
                })))
            } else {
                Err(StatusCode::SERVICE_UNAVAILABLE)
            }
        }
        Err(e) => {
            error!("Health check failed: {}", e);
            Err(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}

/// Readiness check endpoint
async fn readiness_check(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    let ready = state.service_discovery.is_ready().await
        && state.route_registry.is_ready().await
        && state.service_registry.has_healthy_services().await;

    if ready {
        Ok(Json(json!({
            "status": "ready",
            "service": "api-gateway",
            "timestamp": chrono::Utc::now().to_rfc3339()
        })))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

/// Version endpoint
async fn version_check() -> Json<Value> {
    Json(json!({
        "service": "api-gateway",
        "version": env!("CARGO_PKG_VERSION"),
        "build_time": env!("BUILD_TIMESTAMP"),
        "git_commit": env!("GIT_COMMIT"),
        "rust_version": env!("RUST_VERSION")
    }))
}

/// Graceful shutdown signal handler
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Signal received, starting graceful shutdown");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_check() {
        // Test health check functionality
        // This would require a test application state
    }

    #[tokio::test]
    async fn test_readiness_check() {
        // Test readiness check functionality
    }

    #[test]
    fn test_config_validation() {
        // Test configuration validation
    }
}
