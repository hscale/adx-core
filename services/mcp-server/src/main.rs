//! # MCP Server
//!
//! Model Context Protocol Server for ADX CORE platform.
//!
//! This service provides a standardized interface for integrating with external AI services
//! and tools through the Model Context Protocol (MCP). It enables secure, scalable AI
//! capabilities for workflow automation within the ADX CORE ecosystem.
//!
//! ## Features
//!
//! - **Protocol Implementation**: Full MCP v1.0+ specification support
//! - **Tool Registry**: Dynamic tool discovery and execution
//! - **Resource Management**: URI-based resource access with caching
//! - **Security**: Enterprise-grade authentication and authorization
//! - **Temporal Integration**: Workflow orchestration for AI operations
//! - **Multi-tenant**: Secure tenant isolation and access controls
//!
//! ## Architecture
//!
//! The server follows ADX CORE's Temporal-first architecture pattern:
//! - Protocol layer handles MCP message parsing and validation
//! - Tool layer manages registration and secure execution
//! - Resource layer provides cached access to external resources
//! - Security layer enforces authentication and tenant isolation
//! - Integration layer connects with other ADX CORE services

use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::signal;
use tracing::{error, info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod service;
mod protocol;
mod tools;
mod resources;
mod security;
mod cache;
mod connections;
mod temporal;
mod metrics;
mod health;

use config::MCPConfig;
use service::MCPServer;

/// Main entry point for the MCP Server
///
/// Initializes logging, loads configuration, starts the server, and handles graceful shutdown.
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing/logging
    init_tracing()?;

    info!("Starting MCP Server for ADX CORE");

    // Load configuration from environment and files
    let config = MCPConfig::load()
        .context("Failed to load configuration")?;

    info!("Configuration loaded successfully");
    info!("Server will bind to {}:{}", config.server.host, config.server.port);
    info!("WebSocket endpoint: {}:{}", config.server.host, config.server.websocket_port);
    info!("Protocol version: {}", config.protocol.version);

    // Create and start the MCP server
    let server = MCPServer::new(config).await
        .context("Failed to create MCP server")?;

    // Start the server
    let server_handle = server.start().await
        .context("Failed to start MCP server")?;

    info!("MCP Server started successfully");
    info!("Ready to accept connections");

    // Wait for shutdown signal
    match wait_for_shutdown().await {
        Ok(signal_name) => {
            info!("Received {} signal, initiating graceful shutdown", signal_name);
        }
        Err(e) => {
            error!("Error waiting for shutdown signal: {}", e);
        }
    }

    // Graceful shutdown
    info!("Shutting down MCP Server...");

    if let Err(e) = server_handle.shutdown().await {
        error!("Error during shutdown: {}", e);
        std::process::exit(1);
    }

    info!("MCP Server shutdown completed");
    Ok(())
}

/// Initialize tracing and logging
///
/// Sets up structured logging with JSON format for production environments
/// and configures OpenTelemetry integration for distributed tracing.
fn init_tracing() -> Result<()> {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "mcp_server=info,tower_http=debug".into());

    let subscriber = tracing_subscriber::registry()
        .with(env_filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_file(true)
                .with_line_number(true)
                .json()
        );

    // Add OpenTelemetry layer if Jaeger endpoint is configured
    if let Ok(jaeger_endpoint) = std::env::var("JAEGER_ENDPOINT") {
        info!("Configuring OpenTelemetry with Jaeger endpoint: {}", jaeger_endpoint);

        // Initialize Jaeger tracer
        let tracer = opentelemetry_jaeger::new_agent_pipeline()
            .with_service_name("mcp-server")
            .with_endpoint(&jaeger_endpoint)
            .install_simple()
            .context("Failed to initialize Jaeger tracer")?;

        let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);
        subscriber.with(telemetry).init();
    } else {
        subscriber.init();
    }

    Ok(())
}

/// Wait for shutdown signals (SIGTERM, SIGINT, or Ctrl+C)
///
/// Returns the name of the signal that was received.
async fn wait_for_shutdown() -> Result<&'static str> {
    use signal::unix::{signal, SignalKind};

    let mut sigterm = signal(SignalKind::terminate())
        .context("Failed to register SIGTERM handler")?;
    let mut sigint = signal(SignalKind::interrupt())
        .context("Failed to register SIGINT handler")?;

    tokio::select! {
        _ = sigterm.recv() => Ok("SIGTERM"),
        _ = sigint.recv() => Ok("SIGINT"),
        _ = signal::ctrl_c() => Ok("Ctrl+C"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::env;

    #[tokio::test]
    async fn test_main_with_minimal_config() {
        // Create temporary directory for test configuration
        let temp_dir = tempdir().unwrap();
        let config_file = temp_dir.path().join("config.yaml");

        // Write minimal test configuration
        let config_content = r#"
server:
  host: "127.0.0.1"
  port: 0
  websocket_port: 0
protocol:
  version: "1.0"
database:
  url: "postgresql://test:test@localhost/test"
temporal:
  host: "localhost"
  port: 7233
  namespace: "test"
"#;
        std::fs::write(&config_file, config_content).unwrap();

        // Set environment variable for config file
        env::set_var("MCP_CONFIG_FILE", config_file.to_str().unwrap());

        // Test configuration loading
        let result = MCPConfig::load();
        assert!(result.is_ok(), "Should load minimal configuration");

        let config = result.unwrap();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.protocol.version, "1.0");

        // Clean up
        env::remove_var("MCP_CONFIG_FILE");
    }

    #[test]
    fn test_tracing_initialization() {
        // Test that tracing initialization doesn't panic
        let result = init_tracing();
        assert!(result.is_ok(), "Tracing initialization should succeed");
    }

    #[tokio::test]
    async fn test_shutdown_signal_handling() {
        // This test verifies the signal handling setup doesn't panic
        // We can't easily test actual signal reception in unit tests

        // Test that signal handlers can be registered
        use signal::unix::{signal, SignalKind};
        let sigterm_result = signal(SignalKind::terminate());
        assert!(sigterm_result.is_ok(), "Should register SIGTERM handler");

        let sigint_result = signal(SignalKind::interrupt());
        assert!(sigint_result.is_ok(), "Should register SIGINT handler");
    }
}
