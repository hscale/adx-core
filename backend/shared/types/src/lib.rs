//! ADX CORE - Shared Types Library
//!
//! This library provides common type definitions and DTOs used across all backend services
//! in the ADX CORE platform. It includes types for authentication, tenant management,
//! file operations, workflow orchestration, and common utilities.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod auth;
pub mod common;
pub mod file;
pub mod tenant;
pub mod workflow;

// Re-export commonly used types
pub use auth::*;
pub use common::*;
pub use file::*;
pub use tenant::*;
pub use workflow::*;

// Re-export commonly used external types
pub use chrono::{DateTime, Utc};
pub use serde::{Deserialize, Serialize};
pub use uuid::Uuid;
pub use validator::Validate;

/// Result type alias for ADX operations
pub type AdxResult<T> = Result<T, AdxError>;

/// Common timestamp type used throughout the platform
pub type Timestamp = DateTime<Utc>;

/// Common ID type used for database entities
pub type EntityId = Uuid;

/// Version information for the shared types library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_is_set() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_entity_id_generation() {
        let id = EntityId::new_v4();
        assert_ne!(id, EntityId::nil());
    }
}
