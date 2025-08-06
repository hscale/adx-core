//! ADX CORE - Tenant Management Service
//!
//! This service manages multi-tenant operations including:
//! - Tenant provisioning and lifecycle management
//! - User invitation and membership management
//! - Billing and subscription workflows
//! - Tenant-specific configuration and settings
//!
//! Built with Temporal-First Architecture for durable workflow execution.

use anyhow::Result;
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{delete, get, patch, post, put},
    Router,
};
use metrics_exporter_prometheus::PrometheusHandle;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use temporal_sdk::{Client as TemporalClient, ClientOptions, WorkerBuilder};
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    timeout::TimeoutLayer,
    compression::CompressionLayer,
};
use tracing::{info, warn, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod activities;
mod config;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod services;
mod utils;
mod workflows;

use config::Config;
use handlers::{billing, invitations, memberships, tenants};
use middleware::{auth_middleware, tenant_context_middleware, metrics_middleware};
use repositories::{
    billing_repository::BillingRepository,
    invitation_repository::InvitationRepository,
    membership_repository::MembershipRepository,
    tenant_repository::TenantRepository,
};
use services::{
    billing_service::BillingService,
    invitation_service::InvitationService,
    membership_service::MembershipService,
    tenant_service::TenantService,
    email_service::EmailService,
    audit_service::AuditService,
};

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub db: PgPool,
    /// Redis connection for caching and sessions
    pub redis: redis::Client,
    /// Temporal client for workflow execution
    pub temporal: TemporalClient,
    /// Application configuration
    pub config: Arc<Config>,
    /// Tenant management service
    pub tenant_service: Arc<TenantService>,
    /// Membership management service
    pub membership_service: Arc<MembershipService>,
    /// Invitation management service
    pub invitation_service: Arc<InvitationService>,
    /// Billing management service
    pub billing_service: Arc<BillingService>,
    /// Email service for notifications
    pub email_service: Arc<EmailService>,
    /// Audit logging service
    pub audit_service: Arc<AuditService>,
    /// Prometheus metrics handle
    pub metrics: PrometheusHandle,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting ADX CORE Tenant Service");

    // Load configuration
    let config = Arc::new(Config::from_env()?);
    info!("Configuration loaded successfully");

    // Initialize database connection
    let db = init_database(&config).await?;
    info!("Database connection established");

    // Initialize Redis connection
    let redis = init_redis(&config).await?;
    info!("Redis connection established");

    // Initialize Temporal client
    let temporal = init_temporal_client(&config).await?;
    info!("Temporal client initialized");

    // Run database migrations
    run_migrations(&db).await?;
    info!("Database migrations completed");

    // Initialize services
    let app_state = init_services(db, redis, temporal, config).await?;
    info!("Services initialized");

    // Start Temporal workers
    start_temporal_workers(&app_state).await?;
    info!("Temporal workers started");

    // Create application router
    let app = create_app(app_state.clone());

    // Start metrics server
    let metrics_handle = tokio::spawn(start_metrics_server(app_state.metrics.clone()));

    // Start main HTTP server
    let addr = SocketAddr::from(([0, 0, 0, 0], app_state.config.server.port));
    info!("Server starting on {}", addr);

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
            std::env::var("RUST_LOG").unwrap_or_else(|_| "adx_tenant_service=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    Ok(())
}

/// Initialize database connection pool
async fn init_database(config: &Config) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .min_connections(config.database.min_connections)
        .acquire_timeout(Duration::from_secs(config.database.acquire_timeout))
        .idle_timeout(Duration::from_secs(config.database.idle_timeout))
        .max_lifetime(Duration::from_secs(config.database.max_lifetime))
        .connect(&config.database.url)
        .await?;

    // Test the connection
    sqlx::query("SELECT 1").execute(&pool).await?;

    Ok(pool)
}

/// Initialize Redis connection
async fn init_redis(config: &Config) -> Result<redis::Client> {
    let client = redis::Client::open(config.redis.url.as_str())?;

    // Test the connection
    let mut conn = client.get_connection_manager().await?;
    redis::cmd("PING").query_async::<_, String>(&mut conn).await?;

    Ok(client)
}

/// Initialize Temporal client
async fn init_temporal_client(config: &Config) -> Result<TemporalClient> {
    let client_options = ClientOptions {
        target_url: config.temporal.host.clone(),
        namespace: config.temporal.namespace.clone(),
        ..Default::default()
    };

    let client = TemporalClient::connect(client_options).await?;

    Ok(client)
}

/// Run database migrations
async fn run_migrations(db: &PgPool) -> Result<()> {
    sqlx::migrate!("../../database/migrations")
        .run(db)
        .await?;

    Ok(())
}

/// Initialize all services with dependencies
async fn init_services(
    db: PgPool,
    redis: redis::Client,
    temporal: TemporalClient,
    config: Arc<Config>,
) -> Result<AppState> {
    // Initialize metrics
    let metrics = metrics_exporter_prometheus::PrometheusBuilder::new()
        .install_recorder()?;

    // Initialize repositories
    let tenant_repository = Arc::new(TenantRepository::new(db.clone()));
    let membership_repository = Arc::new(MembershipRepository::new(db.clone()));
    let invitation_repository = Arc::new(InvitationRepository::new(db.clone()));
    let billing_repository = Arc::new(BillingRepository::new(db.clone()));

    // Initialize services
    let email_service = Arc::new(EmailService::new(config.clone()).await?);
    let audit_service = Arc::new(AuditService::new(db.clone()));

    let tenant_service = Arc::new(TenantService::new(
        tenant_repository.clone(),
        temporal.clone(),
        audit_service.clone(),
    ));

    let membership_service = Arc::new(MembershipService::new(
        membership_repository.clone(),
        tenant_repository.clone(),
        temporal.clone(),
        audit_service.clone(),
    ));

    let invitation_service = Arc::new(InvitationService::new(
        invitation_repository.clone(),
        membership_repository.clone(),
        temporal.clone(),
        email_service.clone(),
        audit_service.clone(),
    ));

    let billing_service = Arc::new(BillingService::new(
        billing_repository.clone(),
        tenant_repository.clone(),
        temporal.clone(),
        config.clone(),
        audit_service.clone(),
    ));

    Ok(AppState {
        db,
        redis,
        temporal,
        config,
        tenant_service,
        membership_service,
        invitation_service,
        billing_service,
        email_service,
        audit_service,
        metrics,
    })
}

/// Start Temporal workers for workflow execution
async fn start_temporal_workers(app_state: &AppState) -> Result<()> {
    let worker = WorkerBuilder::default()
        .namespace(&app_state.config.temporal.namespace)
        .task_queue("tenant-service")
        .worker_build_id("tenant-service-v1.0.0")
        .build()?;

    // Register workflows
    worker.register_wf(workflows::tenant_provisioning::tenant_provisioning_workflow)?;
    worker.register_wf(workflows::user_invitation::user_invitation_workflow)?;
    worker.register_wf(workflows::billing_management::billing_management_workflow)?;

    // Register activities
    worker.register_activity(activities::tenant::create_tenant_activity)?;
    worker.register_activity(activities::tenant::setup_tenant_resources_activity)?;
    worker.register_activity(activities::invitation::send_invitation_activity)?;
    worker.register_activity(activities::invitation::process_invitation_response_activity)?;
    worker.register_activity(activities::billing::create_subscription_activity)?;
    worker.register_activity(activities::billing::process_payment_activity)?;
    worker.register_activity(activities::billing::send_billing_notification_activity)?;
    worker.register_activity(activities::email::send_email_activity)?;
    worker.register_activity(activities::audit::log_audit_event_activity)?;

    // Start worker in background
    tokio::spawn(async move {
        if let Err(e) = worker.run().await {
            error!("Temporal worker error: {}", e);
        }
    });

    Ok(())
}

/// Create the main application router
fn create_app(state: AppState) -> Router {
    Router::new()
        // Health and metrics endpoints
        .route("/health", get(health_check))
        .route("/readiness", get(readiness_check))
        .route("/metrics", get(metrics_handler))

        // Tenant management endpoints
        .route("/api/v1/tenants", post(tenants::create_tenant))
        .route("/api/v1/tenants", get(tenants::list_tenants))
        .route("/api/v1/tenants/:tenant_id", get(tenants::get_tenant))
        .route("/api/v1/tenants/:tenant_id", put(tenants::update_tenant))
        .route("/api/v1/tenants/:tenant_id", delete(tenants::delete_tenant))
        .route("/api/v1/tenants/:tenant_id/settings", get(tenants::get_tenant_settings))
        .route("/api/v1/tenants/:tenant_id/settings", put(tenants::update_tenant_settings))
        .route("/api/v1/tenants/:tenant_id/usage", get(tenants::get_tenant_usage))

        // Membership management endpoints
        .route("/api/v1/tenants/:tenant_id/members", get(memberships::list_members))
        .route("/api/v1/tenants/:tenant_id/members/:user_id", get(memberships::get_member))
        .route("/api/v1/tenants/:tenant_id/members/:user_id", put(memberships::update_member))
        .route("/api/v1/tenants/:tenant_id/members/:user_id", delete(memberships::remove_member))
        .route("/api/v1/tenants/:tenant_id/members/:user_id/roles", put(memberships::update_member_roles))

        // Invitation management endpoints
        .route("/api/v1/tenants/:tenant_id/invitations", post(invitations::create_invitation))
        .route("/api/v1/tenants/:tenant_id/invitations", get(invitations::list_invitations))
        .route("/api/v1/tenants/:tenant_id/invitations/:invitation_id", get(invitations::get_invitation))
        .route("/api/v1/tenants/:tenant_id/invitations/:invitation_id", delete(invitations::cancel_invitation))
        .route("/api/v1/invitations/:token/accept", post(invitations::accept_invitation))
        .route("/api/v1/invitations/:token/decline", post(invitations::decline_invitation))

        // Billing management endpoints
        .route("/api/v1/tenants/:tenant_id/billing", get(billing::get_billing_info))
        .route("/api/v1/tenants/:tenant_id/billing/subscription", post(billing::create_subscription))
        .route("/api/v1/tenants/:tenant_id/billing/subscription", put(billing::update_subscription))
        .route("/api/v1/tenants/:tenant_id/billing/subscription", delete(billing::cancel_subscription))
        .route("/api/v1/tenants/:tenant_id/billing/invoices", get(billing::list_invoices))
        .route("/api/v1/tenants/:tenant_id/billing/invoices/:invoice_id", get(billing::get_invoice))
        .route("/api/v1/tenants/:tenant_id/billing/payment-methods", get(billing::list_payment_methods))
        .route("/api/v1/tenants/:tenant_id/billing/payment-methods", post(billing::add_payment_method))
        .route("/api/v1/tenants/:tenant_id/billing/payment-methods/:payment_method_id", delete(billing::remove_payment_method))

        // Webhook endpoints
        .route("/api/v1/webhooks/stripe", post(billing::stripe_webhook))

        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(CompressionLayer::new())
                .layer(CorsLayer::permissive())
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    metrics_middleware,
                ))
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    tenant_context_middleware,
                ))
                .layer(axum::middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                ))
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

/// Health check endpoint
async fn health_check(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    // Check database connectivity
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => {},
        Err(e) => {
            error!("Database health check failed: {}", e);
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
    }

    // Check Redis connectivity
    match state.redis.get_connection_manager().await {
        Ok(mut conn) => {
            if let Err(e) = redis::cmd("PING").query_async::<_, String>(&mut conn).await {
                error!("Redis health check failed: {}", e);
                return Err(StatusCode::SERVICE_UNAVAILABLE);
            }
        },
        Err(e) => {
            error!("Redis connection failed: {}", e);
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
    }

    // Check Temporal connectivity
    match state.temporal.list_namespaces().await {
        Ok(_) => {},
        Err(e) => {
            warn!("Temporal health check failed: {}", e);
            // Don't fail health check for Temporal issues
        }
    }

    Ok(Json(json!({
        "status": "healthy",
        "service": "tenant-service",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

/// Readiness check endpoint
async fn readiness_check() -> Json<Value> {
    Json(json!({
        "status": "ready",
        "service": "tenant-service"
    }))
}

/// Metrics endpoint handler
async fn metrics_handler(State(state): State<AppState>) -> String {
    state.metrics.render()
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
        // Test health check endpoint
        // This would require test database setup
    }

    #[tokio::test]
    async fn test_readiness_check() {
        let response = readiness_check().await;
        assert_eq!(response.0["status"], "ready");
    }
}
