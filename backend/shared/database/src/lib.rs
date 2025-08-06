//! ADX CORE - Database Utilities Library
//!
//! This library provides shared database utilities including connection management,
//! tenant-aware queries, migrations, and common database patterns used across
//! all backend services in the ADX CORE platform.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod connection;
pub mod migrations;
pub mod tenant_aware;

// Re-export commonly used types
pub use connection::*;
pub use migrations::*;
pub use tenant_aware::*;

// Re-export SQLx types for convenience
pub use sqlx::{
    postgres::{PgPool, PgPoolOptions, PgRow},
    Error as SqlxError, Pool, Postgres, Row, Transaction,
};

// Re-export shared types
pub use adx_shared_types::{EntityId, Timestamp};

// Re-export commonly used external types
pub use chrono::{DateTime, Utc};
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;

/// Result type alias for database operations
pub type DatabaseResult<T> = Result<T, DatabaseError>;

/// Common error types for database operations
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    /// SQLx database error
    #[error("Database error: {0}")]
    SqlxError(#[from] sqlx::Error),

    /// Connection pool error
    #[error("Connection pool error: {0}")]
    PoolError(String),

    /// Migration error
    #[error("Migration error: {0}")]
    MigrationError(String),

    /// Tenant isolation violation
    #[error("Tenant isolation violation: {0}")]
    TenantViolation(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Connection error
    #[error("Connection error: {0}")]
    ConnectionError(String),

    /// Transaction error
    #[error("Transaction error: {0}")]
    TransactionError(String),
}

impl From<serde_json::Error> for DatabaseError {
    fn from(err: serde_json::Error) -> Self {
        Self::SerializationError(err.to_string())
    }
}

/// Version information for the database utilities library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default database connection timeout in seconds
pub const DEFAULT_CONNECTION_TIMEOUT_SECONDS: u64 = 30;

/// Default database idle timeout in seconds
pub const DEFAULT_IDLE_TIMEOUT_SECONDS: u64 = 600;

/// Default maximum database connections
pub const DEFAULT_MAX_CONNECTIONS: u32 = 20;

/// Default minimum database connections
pub const DEFAULT_MIN_CONNECTIONS: u32 = 5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_is_set() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_default_constants() {
        assert_eq!(DEFAULT_CONNECTION_TIMEOUT_SECONDS, 30);
        assert_eq!(DEFAULT_IDLE_TIMEOUT_SECONDS, 600);
        assert_eq!(DEFAULT_MAX_CONNECTIONS, 20);
        assert_eq!(DEFAULT_MIN_CONNECTIONS, 5);
    }

    #[test]
    fn test_database_error_conversion() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json");
        assert!(json_err.is_err());

        let db_err: DatabaseError = json_err.unwrap_err().into();
        match db_err {
            DatabaseError::SerializationError(_) => {}
            _ => panic!("Expected SerializationError"),
        }
    }
}
