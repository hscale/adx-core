//! Database connection management and pooling utilities

use crate::{DatabaseError, DatabaseResult, DEFAULT_CONNECTION_TIMEOUT_SECONDS, DEFAULT_IDLE_TIMEOUT_SECONDS, DEFAULT_MAX_CONNECTIONS, DEFAULT_MIN_CONNECTIONS};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;
use url::Url;

/// Database connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database URL
    pub database_url: String,
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Minimum number of connections in the pool
    pub min_connections: u32,
    /// Connection timeout in seconds
    pub connect_timeout_seconds: u64,
    /// Idle timeout in seconds
    pub idle_timeout_seconds: u64,
    /// Enable statement logging
    pub log_statements: bool,
    /// Enable slow query logging
    pub log_slow_statements: bool,
    /// Slow query threshold in milliseconds
    pub slow_statement_threshold_ms: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            database_url: "postgresql://localhost:5432/adx_core".to_string(),
            max_connections: DEFAULT_MAX_CONNECTIONS,
            min_connections: DEFAULT_MIN_CONNECTIONS,
            connect_timeout_seconds: DEFAULT_CONNECTION_TIMEOUT_SECONDS,
            idle_timeout_seconds: DEFAULT_IDLE_TIMEOUT_SECONDS,
            log_statements: false,
            log_slow_statements: true,
            slow_statement_threshold_ms: 1000,
        }
    }
}

/// Database connection manager
pub struct ConnectionManager {
    pool: PgPool,
    config: DatabaseConfig,
}

impl ConnectionManager {
    /// Create a new connection manager with the given configuration
    pub async fn new(config: DatabaseConfig) -> DatabaseResult<Self> {
        let pool = Self::create_pool(&config).await?;

        Ok(Self { pool, config })
    }

    /// Create a connection manager from environment variables
    pub async fn from_env() -> DatabaseResult<Self> {
        let config = Self::config_from_env()?;
        Self::new(config).await
    }

    /// Get the connection pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Get the configuration
    pub fn config(&self) -> &DatabaseConfig {
        &self.config
    }

    /// Check if the database connection is healthy
    pub async fn health_check(&self) -> DatabaseResult<bool> {
        match sqlx::query("SELECT 1").fetch_one(&self.pool).await {
            Ok(_) => Ok(true),
            Err(e) => {
                tracing::warn!("Database health check failed: {}", e);
                Ok(false)
            }
        }
    }

    /// Get connection pool stats
    pub fn pool_stats(&self) -> PoolStats {
        PoolStats {
            size: self.pool.size(),
            idle: self.pool.num_idle(),
            used: self.pool.size() - self.pool.num_idle(),
            max_size: self.config.max_connections,
        }
    }

    /// Close the connection pool
    pub async fn close(&self) {
        self.pool.close().await;
    }

    /// Create the connection pool
    async fn create_pool(config: &DatabaseConfig) -> DatabaseResult<PgPool> {
        // Validate database URL
        Url::parse(&config.database_url)
            .map_err(|e| DatabaseError::ConfigError(format!("Invalid database URL: {}", e)))?;

        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(Duration::from_secs(config.connect_timeout_seconds))
            .idle_timeout(Duration::from_secs(config.idle_timeout_seconds))
            .test_before_acquire(true)
            .connect(&config.database_url)
            .await
            .map_err(|e| DatabaseError::ConnectionError(e.to_string()))?;

        Ok(pool)
    }

    /// Load configuration from environment variables
    fn config_from_env() -> DatabaseResult<DatabaseConfig> {
        let mut config = DatabaseConfig::default();

        if let Ok(database_url) = std::env::var("DATABASE_URL") {
            config.database_url = database_url;
        }

        if let Ok(max_connections) = std::env::var("DATABASE_MAX_CONNECTIONS") {
            config.max_connections = max_connections
                .parse()
                .map_err(|e| DatabaseError::ConfigError(format!("Invalid max_connections: {}", e)))?;
        }

        if let Ok(min_connections) = std::env::var("DATABASE_MIN_CONNECTIONS") {
            config.min_connections = min_connections
                .parse()
                .map_err(|e| DatabaseError::ConfigError(format!("Invalid min_connections: {}", e)))?;
        }

        if let Ok(connect_timeout) = std::env::var("DATABASE_CONNECT_TIMEOUT_SECONDS") {
            config.connect_timeout_seconds = connect_timeout
                .parse()
                .map_err(|e| DatabaseError::ConfigError(format!("Invalid connect_timeout: {}", e)))?;
        }

        if let Ok(idle_timeout) = std::env::var("DATABASE_IDLE_TIMEOUT_SECONDS") {
            config.idle_timeout_seconds = idle_timeout
                .parse()
                .map_err(|e| DatabaseError::ConfigError(format!("Invalid idle_timeout: {}", e)))?;
        }

        if let Ok(log_statements) = std::env::var("DATABASE_LOG_STATEMENTS") {
            config.log_statements = log_statements
                .parse()
                .unwrap_or(false);
        }

        Ok(config)
    }
}

/// Connection pool statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolStats {
    /// Total pool size
    pub size: u32,
    /// Number of idle connections
    pub idle: u32,
    /// Number of used connections
    pub used: u32,
    /// Maximum pool size
    pub max_size: u32,
}

impl PoolStats {
    /// Get pool utilization as a percentage
    pub fn utilization_percentage(&self) -> f64 {
        if self.max_size == 0 {
            0.0
        } else {
            (self.used as f64 / self.max_size as f64) * 100.0
        }
    }

    /// Check if the pool is nearly full
    pub fn is_nearly_full(&self) -> bool {
        self.utilization_percentage() > 80.0
    }
}

/// Database transaction wrapper
pub struct DatabaseTransaction<'a> {
    tx: sqlx::Transaction<'a, sqlx::Postgres>,
}

impl<'a> DatabaseTransaction<'a> {
    /// Create a new transaction from a pool
    pub async fn begin(pool: &'a PgPool) -> DatabaseResult<Self> {
        let tx = pool.begin().await?;
        Ok(Self { tx })
    }

    /// Commit the transaction
    pub async fn commit(self) -> DatabaseResult<()> {
        self.tx.commit().await?;
        Ok(())
    }

    /// Rollback the transaction
    pub async fn rollback(self) -> DatabaseResult<()> {
        self.tx.rollback().await?;
        Ok(())
    }

    /// Get a reference to the underlying transaction
    pub fn as_mut(&mut self) -> &mut sqlx::Transaction<'a, sqlx::Postgres> {
        &mut self.tx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_config_default() {
        let config = DatabaseConfig::default();
        assert_eq!(config.max_connections, DEFAULT_MAX_CONNECTIONS);
        assert_eq!(config.min_connections, DEFAULT_MIN_CONNECTIONS);
        assert_eq!(config.connect_timeout_seconds, DEFAULT_CONNECTION_TIMEOUT_SECONDS);
        assert_eq!(config.idle_timeout_seconds, DEFAULT_IDLE_TIMEOUT_SECONDS);
        assert!(!config.log_statements);
        assert!(config.log_slow_statements);
    }

    #[test]
    fn test_pool_stats_utilization() {
        let stats = PoolStats {
            size: 10,
            idle: 2,
            used: 8,
            max_size: 10,
        };

        assert_eq!(stats.utilization_percentage(), 80.0);
        assert!(stats.is_nearly_full());

        let stats = PoolStats {
            size: 5,
            idle: 3,
            used: 2,
            max_size: 10,
        };

        assert_eq!(stats.utilization_percentage(), 20.0);
        assert!(!stats.is_nearly_full());
    }

    #[tokio::test]
    async fn test_config_from_env() {
        // Set environment variables
        std::env::set_var("DATABASE_URL", "postgresql://test:test@localhost/testdb");
        std::env::set_var("DATABASE_MAX_CONNECTIONS", "50");
        std::env::set_var("DATABASE_MIN_CONNECTIONS", "10");

        let config = ConnectionManager::config_from_env().unwrap();

        assert_eq!(config.database_url, "postgresql://test:test@localhost/testdb");
        assert_eq!(config.max_connections, 50);
        assert_eq!(config.min_connections, 10);

        // Clean up
        std::env::remove_var("DATABASE_URL");
        std::env::remove_var("DATABASE_MAX_CONNECTIONS");
        std::env::remove_var("DATABASE_MIN_CONNECTIONS");
    }

    #[test]
    fn test_database_config_serialization() {
        let config = DatabaseConfig {
            database_url: "postgresql://localhost/test".to_string(),
            max_connections: 25,
            min_connections: 5,
            connect_timeout_seconds: 30,
            idle_timeout_seconds: 600,
            log_statements: true,
            log_slow_statements: false,
            slow_statement_threshold_ms: 2000,
        };

        let serialized = serde_json::to_string(&config).unwrap();
        let deserialized: DatabaseConfig = serde_json::from_str(&serialized).unwrap();

        assert_eq!(config.database_url, deserialized.database_url);
        assert_eq!(config.max_connections, deserialized.max_connections);
        assert_eq!(config.min_connections, deserialized.min_connections);
        assert_eq!(config.log_statements, deserialized.log_statements);
    }
}
