//! ADX CORE Authentication Service
//!
//! Main entry point for the authentication and authorization service.
//! Implements Temporal-First Architecture with multi-tenant security.
//!
//! This service provides:
//! - User authentication and authorization
//! - JWT token management
//! - Multi-factor authentication
//! - Session management
//! - Password reset workflows
//! - User onboarding workflows
//! - SSO integration
//! - Audit logging

use anyhow::{Context, Result};
use axum::{
    extract::Extension,
    http::{HeaderValue, Method, StatusCode},
    response::Json,
    routing::{get, post},
    Router,
};
use config::Config;
use sqlx::postgres::PgPoolOptions;
use std::{net::SocketAddr, sync::Arc, time::Duration};
use temporal_sdk::{Client as TemporalClient, Worker, WorkerBuilder};
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
    timeout::TimeoutLayer,
    compression::CompressionLayer,
};
use tracing::{error, info, warn};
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

use activities::*;
use handlers::*;
use middleware::*;
use models::*;
use repositories::*;
use services::*;
use workflows::*;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub db: Arc<sqlx::PgPool>,

    /// Redis client for caching and sessions
    pub redis: Arc<redis::Client>,

    /// Temporal client for workflow execution
    pub temporal: Arc<TemporalClient>,

    /// Configuration
    pub config: Arc<Config>,

    /// Services
    pub auth_service: Arc<AuthService>,
    pub user_service: Arc<UserService>,
    pub session_service: Arc<SessionService>,
    pub mfa_service: Arc<MfaService>,
    pub password_service: Arc<PasswordService>,
    pub jwt_service: Arc<JwtService>,
    pub email_service: Arc<EmailService>,
    pub audit_service: Arc<AuditService>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting ADX CORE Authentication Service");

    // Load configuration
    let config = Arc::new(Config::load().context("Failed to load configuration")?);
    info!("Configuration loaded for environment: {}", config.service.environment);

    // Initialize database
    let db = init_database(&config).await.context("Failed to initialize database")?;
    info!("Database connection pool initialized");

    // Initialize Redis
    let redis = init_redis(&config).await.context("Failed to initialize Redis")?;
    info!("Redis client initialized");

    // Initialize Temporal client
    let temporal = init_temporal_client(&config).await.context("Failed to initialize Temporal client")?;
    info!("Temporal client connected");

    // Run database migrations
    run_migrations(&db).await.context("Failed to run database migrations")?;
    info!("Database migrations completed");

    // Initialize services
    let app_state = init_services(db, redis, temporal, config.clone()).await?;
    info!("Services initialized");

    // Start Temporal workers
    start_temporal_workers(app_state.clone()).await?;
    info!("Temporal workers started");

    // Create HTTP server
    let app = create_app(app_state.clone());

    // Start metrics server if enabled
    if app_state.config.monitoring.enable_metrics {
        start_metrics_server(app_state.config.monitoring.metrics_port).await?;
    }

    // Start HTTP server
    let addr = SocketAddr::from(([0, 0, 0, 0], app_state.config.service.port));
    info!("Starting HTTP server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("Server error")?;

    info!("ADX CORE Authentication Service stopped");
    Ok(())
}

/// Initialize tracing/logging
fn init_tracing() -> Result<()> {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "adx_auth_service=debug,tower_http=debug".into());

    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    Ok(())
}

/// Initialize database connection pool
async fn init_database(config: &Config) -> Result<Arc<sqlx::PgPool>> {
    let pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .min_connections(config.database.min_connections)
        .acquire_timeout(config.database.connection_timeout)
        .idle_timeout(Some(config.database.idle_timeout))
        .max_lifetime(Some(config.database.max_lifetime))
        .connect(&config.database.url)
        .await
        .context("Failed to create database pool")?;

    // Test connection
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .context("Failed to test database connection")?;

    Ok(Arc::new(pool))
}

/// Initialize Redis client
async fn init_redis(config: &Config) -> Result<Arc<redis::Client>> {
    let client = redis::Client::open(config.redis.url.as_str())
        .context("Failed to create Redis client")?;

    // Test connection
    let mut conn = client.get_async_connection()
        .await
        .context("Failed to test Redis connection")?;

    redis::cmd("PING")
        .query_async::<_, String>(&mut conn)
        .await
        .context("Failed to ping Redis")?;

    Ok(Arc::new(client))
}

/// Initialize Temporal client
async fn init_temporal_client(config: &Config) -> Result<Arc<TemporalClient>> {
    let client = TemporalClient::new(
        &config.temporal.get_server_url(),
        &config.temporal.namespace,
    )
    .await
    .context("Failed to create Temporal client")?;

    Ok(Arc::new(client))
}

/// Run database migrations
async fn run_migrations(db: &sqlx::PgPool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(db)
        .await
        .context("Failed to run migrations")?;

    Ok(())
}

/// Initialize all services
async fn init_services(
    db: Arc<sqlx::PgPool>,
    redis: Arc<redis::Client>,
    temporal: Arc<TemporalClient>,
    config: Arc<Config>,
) -> Result<AppState> {
    // Initialize repositories
    let user_repo = Arc::new(UserRepository::new(db.clone()));
    let session_repo = Arc::new(SessionRepository::new(db.clone(), redis.clone()));
    let audit_repo = Arc::new(AuditRepository::new(db.clone()));
    let token_repo = Arc::new(TokenRepository::new(redis.clone()));
    let role_repo = Arc::new(RoleRepository::new(db.clone()));
    let permission_repo = Arc::new(PermissionRepository::new(db.clone()));

    // Initialize services
    let jwt_service = Arc::new(JwtService::new(config.jwt.clone()));
    let password_service = Arc::new(PasswordService::new(config.security.password_policy.clone()));
    let email_service = Arc::new(EmailService::new(config.email.clone()));
    let audit_service = Arc::new(AuditService::new(audit_repo.clone()));

    let session_service = Arc::new(SessionService::new(
        session_repo.clone(),
        config.security.session_security.clone(),
    ));

    let mfa_service = Arc::new(MfaService::new(
        user_repo.clone(),
        config.security.two_factor_auth.clone(),
    ));

    let user_service = Arc::new(UserService::new(
        user_repo.clone(),
        role_repo.clone(),
        permission_repo.clone(),
        password_service.clone(),
        audit_service.clone(),
    ));

    let auth_service = Arc::new(AuthService::new(
        user_service.clone(),
        session_service.clone(),
        jwt_service.clone(),
        mfa_service.clone(),
        temporal.clone(),
        audit_service.clone(),
    ));

    Ok(AppState {
        db,
        redis,
        temporal,
        config,
        auth_service,
        user_service,
        session_service,
        mfa_service,
        password_service,
        jwt_service,
        email_service,
        audit_service,
    })
}

/// Start Temporal workers
async fn start_temporal_workers(app_state: AppState) -> Result<()> {
    let worker = WorkerBuilder::default()
        .task_queue(&app_state.config.temporal.worker.task_queue)
        .max_concurrent_workflow_tasks(app_state.config.temporal.worker.max_concurrent_workflows)
        .max_concurrent_activity_tasks(app_state.config.temporal.worker.max_concurrent_activities)
        .build();

    // Register workflows
    worker.register_workflow::<UserOnboardingWorkflow>();
    worker.register_workflow::<PasswordResetWorkflow>();
    worker.register_workflow::<SessionManagementWorkflow>();
    worker.register_workflow::<EmailVerificationWorkflow>();
    worker.register_workflow::<UserOffboardingWorkflow>();

    // Register activities
    worker.register_activity::<ValidateUserDataActivity>();
    worker.register_activity::<CreateUserAccountActivity>();
    worker.register_activity::<SetupUserPermissionsActivity>();
    worker.register_activity::<SendWelcomeEmailActivity>();
    worker.register_activity::<SendPasswordResetEmailActivity>();
    worker.register_activity::<SendEmailVerificationActivity>();
    worker.register_activity::<ValidatePasswordResetTokenActivity>();
    worker.register_activity::<UpdatePasswordActivity>();
    worker.register_activity::<CreateSessionActivity>();
    worker.register_activity::<InvalidateSessionActivity>();
    worker.register_activity::<CleanupUserDataActivity>();
    worker.register_activity::<AuditLogActivity>();

    // Start worker in background
    tokio::spawn(async move {
        if let Err(e) = worker.run().await {
            error!("Temporal worker error: {}", e);
        }
    });

    Ok(())
}

/// Create the main application with all routes
fn create_app(state: AppState) -> Router {
    // Create CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
        .allow_headers(Any);

    Router::new()
        // Health check
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))

        // Authentication routes
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/refresh", post(refresh_token))
        .route("/auth/verify-email", post(verify_email))
        .route("/auth/resend-verification", post(resend_email_verification))

        // Password management
        .route("/auth/password/reset", post(request_password_reset))
        .route("/auth/password/reset/confirm", post(confirm_password_reset))
        .route("/auth/password/change", post(change_password))

        // Multi-factor authentication
        .route("/auth/mfa/setup", post(setup_mfa))
        .route("/auth/mfa/verify", post(verify_mfa))
        .route("/auth/mfa/disable", post(disable_mfa))
        .route("/auth/mfa/backup-codes", get(get_backup_codes))
        .route("/auth/mfa/backup-codes/regenerate", post(regenerate_backup_codes))

        // User management
        .route("/users", get(list_users).post(create_user))
        .route("/users/:id", get(get_user).put(update_user).delete(delete_user))
        .route("/users/:id/profile", get(get_user_profile).put(update_user_profile))
        .route("/users/:id/preferences", get(get_user_preferences).put(update_user_preferences))
        .route("/users/:id/sessions", get(get_user_sessions))
        .route("/users/:id/lock", post(lock_user))
        .route("/users/:id/unlock", post(unlock_user))
        .route("/users/:id/roles", get(get_user_roles).put(update_user_roles))

        // Session management
        .route("/sessions", get(list_sessions))
        .route("/sessions/:id", get(get_session).delete(delete_session))
        .route("/sessions/current", get(get_current_session))

        // Role and permission management
        .route("/roles", get(list_roles).post(create_role))
        .route("/roles/:id", get(get_role).put(update_role).delete(delete_role))
        .route("/permissions", get(list_permissions).post(create_permission))
        .route("/permissions/:id", get(get_permission).put(update_permission).delete(delete_permission))

        // Audit logs
        .route("/audit/logs", get(get_audit_logs))
        .route("/audit/events", get(get_audit_events))

        // Statistics and metrics
        .route("/stats/users", get(get_user_statistics))
        .route("/stats/sessions", get(get_session_statistics))
        .route("/stats/security", get(get_security_statistics))

        // Middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(CompressionLayer::new())
                .layer(cors)
                .layer(Extension(state))
        )
}

/// Start metrics server
async fn start_metrics_server(port: u16) -> Result<()> {
    let metrics_app = Router::new()
        .route("/metrics", get(metrics_handler));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Starting metrics server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, metrics_app).await {
            error!("Metrics server error: {}", e);
        }
    });

    Ok(())
}

/// Health check handler
async fn health_check(Extension(state): Extension<AppState>) -> Result<Json<HealthCheck>, StatusCode> {
    let mut dependencies = std::collections::HashMap::new();

    // Check database
    let db_start = std::time::Instant::now();
    let db_health = match sqlx::query("SELECT 1").execute(&*state.db).await {
        Ok(_) => DependencyHealth {
            status: "healthy".to_string(),
            response_time: Some(db_start.elapsed().as_millis() as u64),
            error: None,
            last_check: chrono::Utc::now(),
        },
        Err(e) => DependencyHealth {
            status: "unhealthy".to_string(),
            response_time: Some(db_start.elapsed().as_millis() as u64),
            error: Some(e.to_string()),
            last_check: chrono::Utc::now(),
        },
    };
    dependencies.insert("database".to_string(), db_health);

    // Check Redis
    let redis_start = std::time::Instant::now();
    let redis_health = match state.redis.get_async_connection().await {
        Ok(mut conn) => {
            match redis::cmd("PING").query_async::<_, String>(&mut conn).await {
                Ok(_) => DependencyHealth {
                    status: "healthy".to_string(),
                    response_time: Some(redis_start.elapsed().as_millis() as u64),
                    error: None,
                    last_check: chrono::Utc::now(),
                },
                Err(e) => DependencyHealth {
                    status: "unhealthy".to_string(),
                    response_time: Some(redis_start.elapsed().as_millis() as u64),
                    error: Some(e.to_string()),
                    last_check: chrono::Utc::now(),
                },
            }
        },
        Err(e) => DependencyHealth {
            status: "unhealthy".to_string(),
            response_time: Some(redis_start.elapsed().as_millis() as u64),
            error: Some(e.to_string()),
            last_check: chrono::Utc::now(),
        },
    };
    dependencies.insert("redis".to_string(), redis_health);

    // Determine overall status
    let overall_status = if dependencies.values().all(|d| d.status == "healthy") {
        "healthy"
    } else {
        "unhealthy"
    };

    let health = HealthCheck {
        status: overall_status.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now(),
        dependencies,
    };

    if overall_status == "healthy" {
        Ok(Json(health))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

/// Readiness check handler
async fn readiness_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ready",
        "timestamp": chrono::Utc::now()
    }))
}

/// Metrics handler
async fn metrics_handler() -> String {
    // Return Prometheus metrics
    // This would typically use the metrics crate to export metrics
    "# ADX Auth Service Metrics\n".to_string()
}

/// Graceful shutdown signal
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
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down");
        },
        _ = terminate => {
            info!("Received SIGTERM, shutting down");
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_health_check() {
        // This would require setting up test infrastructure
        // For now, just test that the function compiles
    }

    #[tokio::test]
    async fn test_readiness_check() {
        let app = Router::new().route("/ready", get(readiness_check));
        let server = TestServer::new(app).unwrap();

        let response = server.get("/ready").await;
        response.assert_status_ok();
    }
}
