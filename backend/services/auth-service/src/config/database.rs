//! Database configuration for ADX CORE Authentication Service
//!
//! This module handles database-specific configuration including:
//! - Connection pool settings
//! - Migration configuration
//! - Performance tuning
//! - Multi-tenant settings

use serde::{Deserialize, Serialize};
use std::time::Duration;
use anyhow::Result;

/// Database configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    /// Database connection URL
    pub url: String,

    /// Maximum number of connections in the pool
    pub max_connections: u32,

    /// Minimum number of connections in the pool
    pub min_connections: u32,

    /// Connection timeout
    pub connection_timeout: Duration,

    /// Idle timeout for connections
    pub idle_timeout: Duration,

    /// Maximum lifetime of a connection
    pub max_lifetime: Duration,

    /// Enable SQL logging
    pub enable_logging: bool,

    /// SQL log level
    pub log_level: String,

    /// Enable slow query logging
    pub log_slow_queries: bool,

    /// Slow query threshold
    pub slow_query_threshold: Duration,

    /// Enable connection pool metrics
    pub enable_metrics: bool,

    /// Migration settings
    pub migration: MigrationConfig,

    /// SSL configuration
    pub ssl: SslConfig,

    /// Read replica configuration
    pub read_replica: Option<ReadReplicaConfig>,
}

/// Migration configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MigrationConfig {
    /// Enable automatic migrations on startup
    pub auto_migrate: bool,

    /// Migration directory path
    pub migration_dir: String,

    /// Migration table name
    pub migration_table: String,

    /// Enable migration locking
    pub enable_locking: bool,

    /// Migration timeout
    pub timeout: Duration,
}

/// SSL configuration for database connections
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SslConfig {
    /// Enable SSL
    pub enabled: bool,

    /// SSL mode (require, prefer, disable)
    pub mode: String,

    /// Path to SSL certificate
    pub cert_path: Option<String>,

    /// Path to SSL key
    pub key_path: Option<String>,

    /// Path to CA certificate
    pub ca_path: Option<String>,
}

/// Read replica configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReadReplicaConfig {
    /// Read replica connection URL
    pub url: String,

    /// Maximum connections for read replica
    pub max_connections: u32,

    /// Connection timeout for read replica
    pub connection_timeout: Duration,

    /// Enable read replica for specific operations
    pub enable_for_reads: bool,

    /// Load balancing strategy for multiple replicas
    pub load_balancing: String,
}

impl DatabaseConfig {
    /// Create a new database configuration with defaults
    pub fn new(url: String) -> Self {
        Self {
            url,
            max_connections: 10,
            min_connections: 1,
            connection_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(600), // 10 minutes
            max_lifetime: Duration::from_secs(3600), // 1 hour
            enable_logging: false,
            log_level: "info".to_string(),
            log_slow_queries: true,
            slow_query_threshold: Duration::from_millis(500),
            enable_metrics: true,
            migration: MigrationConfig::default(),
            ssl: SslConfig::default(),
            read_replica: None,
        }
    }

    /// Validate database configuration
    pub fn validate(&self) -> Result<()> {
        if self.url.is_empty() {
            anyhow::bail!("Database URL cannot be empty");
        }

        if self.max_connections == 0 {
            anyhow::bail!("Maximum connections must be greater than 0");
        }

        if self.min_connections > self.max_connections {
            anyhow::bail!("Minimum connections cannot be greater than maximum connections");
        }

        // Validate SSL configuration if enabled
        if self.ssl.enabled {
            match self.ssl.mode.as_str() {
                "require" | "prefer" | "disable" => {},
                _ => anyhow::bail!("Invalid SSL mode: {}", self.ssl.mode),
            }
        }

        Ok(())
    }

    /// Get connection options for SQLx
    pub fn get_connect_options(&self) -> sqlx::postgres::PgConnectOptions {
        let mut options = self.url.parse::<sqlx::postgres::PgConnectOptions>()
            .expect("Invalid database URL");

        // Configure SSL if enabled
        if self.ssl.enabled {
            options = match self.ssl.mode.as_str() {
                "require" => options.ssl_mode(sqlx::postgres::PgSslMode::Require),
                "prefer" => options.ssl_mode(sqlx::postgres::PgSslMode::Prefer),
                "disable" => options.ssl_mode(sqlx::postgres::PgSslMode::Disable),
                _ => options,
            };
        }

        options
    }

    /// Get connection pool options
    pub fn get_pool_options(&self) -> sqlx::postgres::PgPoolOptions {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(self.max_connections)
            .min_connections(self.min_connections)
            .acquire_timeout(self.connection_timeout)
            .idle_timeout(Some(self.idle_timeout))
            .max_lifetime(Some(self.max_lifetime))
    }

    /// Check if read replicas are configured
    pub fn has_read_replica(&self) -> bool {
        self.read_replica.is_some()
    }

    /// Get read replica URL if configured
    pub fn get_read_replica_url(&self) -> Option<&str> {
        self.read_replica.as_ref().map(|r| r.url.as_str())
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self::new("postgresql://adx:password@localhost:5432/adx_core".to_string())
    }
}

impl Default for MigrationConfig {
    fn default() -> Self {
        Self {
            auto_migrate: true,
            migration_dir: "migrations".to_string(),
            migration_table: "_sqlx_migrations".to_string(),
            enable_locking: true,
            timeout: Duration::from_secs(300), // 5 minutes
        }
    }
}

impl Default for SslConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: "prefer".to_string(),
            cert_path: None,
            key_path: None,
            ca_path: None,
        }
    }
}

/// Database connection pool wrapper with metrics
#[derive(Debug, Clone)]
pub struct DatabasePool {
    /// Primary database pool
    pub primary: sqlx::PgPool,

    /// Optional read replica pool
    pub read_replica: Option<sqlx::PgPool>,

    /// Configuration
    pub config: DatabaseConfig,
}

impl DatabasePool {
    /// Create a new database pool from configuration
    pub async fn new(config: DatabaseConfig) -> Result<Self> {
        // Validate configuration
        config.validate()?;

        // Create primary connection pool
        let connect_options = config.get_connect_options();
        let pool_options = config.get_pool_options();

        let primary = pool_options
            .connect_with(connect_options)
            .await?;

        // Create read replica pool if configured
        let read_replica = if let Some(replica_config) = &config.read_replica {
            let replica_options = replica_config.url.parse::<sqlx::postgres::PgConnectOptions>()?;
            let replica_pool_options = sqlx::postgres::PgPoolOptions::new()
                .max_connections(replica_config.max_connections)
                .acquire_timeout(replica_config.connection_timeout);

            Some(replica_pool_options.connect_with(replica_options).await?)
        } else {
            None
        };

        Ok(Self {
            primary,
            read_replica,
            config,
        })
    }

    /// Get a connection from the primary pool
    pub async fn acquire(&self) -> Result<sqlx::pool::PoolConnection<sqlx::Postgres>, sqlx::Error> {
        self.primary.acquire().await
    }

    /// Get a connection from the read replica pool if available, otherwise primary
    pub async fn acquire_read(&self) -> Result<sqlx::pool::PoolConnection<sqlx::Postgres>, sqlx::Error> {
        if let Some(ref replica) = self.read_replica {
            replica.acquire().await
        } else {
            self.primary.acquire().await
        }
    }

    /// Get the primary pool
    pub fn primary_pool(&self) -> &sqlx::PgPool {
        &self.primary
    }

    /// Get the read replica pool if available
    pub fn read_replica_pool(&self) -> Option<&sqlx::PgPool> {
        self.read_replica.as_ref()
    }

    /// Check if the database is healthy
    pub async fn health_check(&self) -> Result<(), sqlx::Error> {
        sqlx::query("SELECT 1")
            .execute(&self.primary)
            .await?;

        if let Some(ref replica) = self.read_replica {
            sqlx::query("SELECT 1")
                .execute(replica)
                .await?;
        }

        Ok(())
    }

    /// Get connection pool statistics
    pub fn stats(&self) -> DatabaseStats {
        DatabaseStats {
            primary_connections: self.primary.size(),
            primary_idle_connections: self.primary.num_idle(),
            read_replica_connections: self.read_replica.as_ref().map(|r| r.size()),
            read_replica_idle_connections: self.read_replica.as_ref().map(|r| r.num_idle()),
        }
    }

    /// Close all connections
    pub async fn close(&self) {
        self.primary.close().await;
        if let Some(ref replica) = self.read_replica {
            replica.close().await;
        }
    }
}

/// Database connection statistics
#[derive(Debug, Clone, Serialize)]
pub struct DatabaseStats {
    pub primary_connections: u32,
    pub primary_idle_connections: u32,
    pub read_replica_connections: Option<u32>,
    pub read_replica_idle_connections: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_config_default() {
        let config = DatabaseConfig::default();
        assert!(!config.url.is_empty());
        assert!(config.max_connections > 0);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_database_config_validation() {
        let mut config = DatabaseConfig::default();

        // Test empty URL
        config.url = "".to_string();
        assert!(config.validate().is_err());

        // Test invalid connection counts
        config.url = "postgresql://localhost:5432/test".to_string();
        config.max_connections = 0;
        assert!(config.validate().is_err());

        // Test min > max connections
        config.max_connections = 10;
        config.min_connections = 20;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_ssl_config() {
        let mut config = DatabaseConfig::default();
        config.ssl.enabled = true;
        config.ssl.mode = "require".to_string();
        assert!(config.validate().is_ok());

        config.ssl.mode = "invalid".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_migration_config() {
        let migration_config = MigrationConfig::default();
        assert!(migration_config.auto_migrate);
        assert!(!migration_config.migration_dir.is_empty());
    }
}
