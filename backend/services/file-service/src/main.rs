//! ADX CORE - File Management Service
//!
//! This service handles file upload, storage, processing, and management
//! with integrated Temporal workflows for async processing tasks.

use anyhow::Result;
use axum::{
    extract::DefaultBodyLimit,
    http::{header, Method},
    middleware,
    routing::{delete, get, patch, post},
    Router,
};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    limit::RequestBodyLimitLayer,
    trace::TraceLayer,
};
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod activities;
mod config;
mod handlers;
mod middleware as service_middleware;
mod models;
mod processors;
mod repositories;
mod services;
mod storage;
mod utils;
mod workflows;

use config::{AppConfig, DatabaseConfig, StorageConfig, TemporalConfig};
use handlers::{
    files::{
        create_file, delete_file, download_file, get_file, list_files, update_file, upload_file,
    },
    health::health_check,
    shares::{create_share, delete_share, get_share, list_shares},
    thumbnails::{get_thumbnail, list_thumbnails},
};
use repositories::FileRepository;
use services::{FileService, ProcessingService, StorageService, ThumbnailService};
use storage::{LocalStorage, S3Storage, StorageProvider};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// File service for business logic
    pub file_service: Arc<FileService>,
    /// Processing service for file operations
    pub processing_service: Arc<ProcessingService>,
    /// Storage service abstraction
    pub storage_service: Arc<StorageService>,
    /// Thumbnail generation service
    pub thumbnail_service: Arc<ThumbnailService>,
    /// Application configuration
    pub config: Arc<AppConfig>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing()?;

    info!("Starting ADX File Service...");

    // Load configuration
    let config = Arc::new(AppConfig::from_env()?);
    info!("Configuration loaded successfully");

    // Initialize database connection
    let db_pool = init_database(&config.database).await?;
    info!("Database connection established");

    // Initialize storage providers
    let storage_provider = init_storage_provider(&config.storage).await?;
    info!("Storage provider initialized: {:?}", config.storage.provider);

    // Initialize Temporal client
    let temporal_client = init_temporal_client(&config.temporal).await?;
    info!("Temporal client connected");

    // Initialize repositories
    let file_repository = Arc::new(FileRepository::new(db_pool.clone()));

    // Initialize services
    let storage_service = Arc::new(StorageService::new(storage_provider));
    let processing_service = Arc::new(ProcessingService::new(
        temporal_client.clone(),
        config.clone(),
    ));
    let thumbnail_service = Arc::new(ThumbnailService::new(
        storage_service.clone(),
        config.clone(),
    ));
    let file_service = Arc::new(FileService::new(
        file_repository,
        storage_service.clone(),
        processing_service.clone(),
        config.clone(),
    ));

    // Create application state
    let app_state = AppState {
        file_service,
        processing_service,
        storage_service,
        thumbnail_service,
        config: config.clone(),
    };

    // Build application router
    let app = create_router(app_state.clone()).await?;

    // Start metrics server if enabled
    if config.metrics.enabled {
        tokio::spawn(start_metrics_server(config.metrics.port));
    }

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!("File service listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("File service shutdown complete");
    Ok(())
}

/// Initialize tracing/logging system
fn init_tracing() -> Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "adx_file_service=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    Ok(())
}

/// Initialize database connection pool
async fn init_database(config: &DatabaseConfig) -> Result<sqlx::PgPool> {
    use sqlx::postgres::PgPoolOptions;

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(config.connection_timeout))
        .idle_timeout(Duration::from_secs(config.idle_timeout))
        .max_lifetime(Duration::from_secs(config.max_lifetime))
        .connect(&config.url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

/// Initialize storage provider based on configuration
async fn init_storage_provider(config: &StorageConfig) -> Result<Arc<dyn StorageProvider>> {
    let provider: Arc<dyn StorageProvider> = match config.provider {
        adx_shared_types::file::StorageProvider::Local => {
            Arc::new(LocalStorage::new(&config.local.root_path).await?)
        }
        adx_shared_types::file::StorageProvider::S3 => {
            Arc::new(S3Storage::new(&config.s3).await?)
        }
        _ => {
            return Err(anyhow::anyhow!(
                "Unsupported storage provider: {:?}",
                config.provider
            ));
        }
    };

    Ok(provider)
}

/// Initialize Temporal client
async fn init_temporal_client(
    config: &TemporalConfig,
) -> Result<temporal_client::Client> {
    use temporal_client::{ClientOptions, ClientOptionsBuilder};

    let options = ClientOptionsBuilder::default()
        .target_url(config.server_url.clone())
        .client_name("adx-file-service".to_string())
        .client_version(env!("CARGO_PKG_VERSION").to_string())
        .build()?;

    let client = temporal_client::Client::connect(options).await?;

    Ok(client)
}

/// Create the main application router
async fn create_router(state: AppState) -> Result<Router> {
    // File management routes
    let files_router = Router::new()
        .route("/", get(list_files).post(create_file))
        .route("/upload", post(upload_file))
        .route("/:file_id", get(get_file).patch(update_file).delete(delete_file))
        .route("/:file_id/download", get(download_file))
        .with_state(state.clone());

    // File sharing routes
    let shares_router = Router::new()
        .route("/", get(list_shares).post(create_share))
        .route("/:share_id", get(get_share).delete(delete_share))
        .with_state(state.clone());

    // Thumbnail routes
    let thumbnails_router = Router::new()
        .route("/:file_id", get(list_thumbnails))
        .route("/:file_id/:size", get(get_thumbnail))
        .with_state(state.clone());

    // Health check routes
    let health_router = Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(health_check))
        .with_state(state.clone());

    // Main application router
    let app = Router::new()
        .nest("/api/v1/files", files_router)
        .nest("/api/v1/shares", shares_router)
        .nest("/api/v1/thumbnails", thumbnails_router)
        .nest("/", health_router)
        .layer(
            ServiceBuilder::new()
                // Request body size limit (5GB)
                .layer(DefaultBodyLimit::max(5 * 1024 * 1024 * 1024))
                // CORS layer
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
                        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
                        .max_age(Duration::from_secs(3600)),
                )
                // Compression
                .layer(CompressionLayer::new())
                // Request tracing
                .layer(TraceLayer::new_for_http())
                // Authentication middleware
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    service_middleware::auth::auth_middleware,
                ))
                // Rate limiting middleware
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    service_middleware::rate_limit::rate_limit_middleware,
                ))
                // Tenant isolation middleware
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    service_middleware::tenant::tenant_middleware,
                )),
        );

    Ok(app)
}

/// Start metrics server for Prometheus scraping
async fn start_metrics_server(port: u16) -> Result<()> {
    use axum::routing::get;
    use metrics_exporter_prometheus::PrometheusBuilder;

    // Initialize Prometheus metrics exporter
    let builder = PrometheusBuilder::new();
    builder.install()?;

    // Create metrics router
    let metrics_app = Router::new().route("/metrics", get(metrics_handler));

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Metrics server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, metrics_app).await?;

    Ok(())
}

/// Metrics endpoint handler
async fn metrics_handler() -> String {
    use metrics_exporter_prometheus::PrometheusHandle;
    use std::sync::OnceLock;

    static PROMETHEUS_HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();

    let handle = PROMETHEUS_HANDLE.get_or_init(|| {
        let builder = metrics_exporter_prometheus::PrometheusBuilder::new();
        builder.install_recorder().unwrap()
    });

    handle.render()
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
        _ = ctrl_c => {
            info!("Received Ctrl+C, initiating graceful shutdown");
        },
        _ = terminate => {
            info!("Received SIGTERM, initiating graceful shutdown");
        },
    }

    warn!("Signal received, starting graceful shutdown");
}

/// Initialize and start Temporal workers
async fn start_temporal_workers(
    client: temporal_client::Client,
    config: Arc<AppConfig>,
) -> Result<()> {
    use temporal_sdk::{Worker, WorkerOptions};

    let mut worker = Worker::new(
        client,
        "file-processing-queue",
        WorkerOptions::default(),
    );

    // Register workflows
    worker.register_wf(workflows::upload_processing::upload_processing_workflow);
    worker.register_wf(workflows::virus_scanning::virus_scanning_workflow);
    worker.register_wf(workflows::thumbnail_generation::thumbnail_generation_workflow);

    // Register activities
    worker.register_activity(activities::storage::upload_file_activity);
    worker.register_activity(activities::storage::delete_file_activity);
    worker.register_activity(activities::processing::virus_scan_activity);
    worker.register_activity(activities::processing::extract_metadata_activity);
    worker.register_activity(activities::processing::generate_thumbnail_activity);
    worker.register_activity(activities::security::validate_file_activity);

    // Start worker
    info!("Starting Temporal worker for file processing");
    worker.run().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    #[tokio::test]
    async fn test_health_check() {
        let config = Arc::new(AppConfig::default());
        let app_state = create_test_app_state(config).await;
        let app = create_router(app_state).await.unwrap();

        let server = TestServer::new(app).unwrap();
        let response = server.get("/health").await;

        assert_eq!(response.status_code(), 200);
    }

    async fn create_test_app_state(config: Arc<AppConfig>) -> AppState {
        // Mock implementation for testing
        todo!("Implement test app state creation")
    }
}
