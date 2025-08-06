//! ADX CORE - Tenant Service Models
//!
//! This module contains all data models used by the tenant service including:
//! - Tenant entities and related data structures
//! - Membership and role management models
//! - Invitation and onboarding models
//! - Billing and subscription models
//! - Audit and event models

pub mod audit;
pub mod billing;
pub mod invitation;
pub mod membership;
pub mod settings;
pub mod tenant;

// Re-export all public types
pub use audit::*;
pub use billing::*;
pub use invitation::*;
pub use membership::*;
pub use settings::*;
pub use tenant::*;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

/// Standard pagination parameters
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PaginationParams {
    #[validate(range(min = 1, max = 1000))]
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub cursor: Option<String>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            limit: Some(20),
            offset: Some(0),
            cursor: None,
        }
    }
}

/// Standard pagination response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMetadata,
}

/// Pagination metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationMetadata {
    pub total: Option<u64>,
    pub limit: u32,
    pub offset: u32,
    pub has_next: bool,
    pub has_previous: bool,
    pub next_cursor: Option<String>,
    pub previous_cursor: Option<String>,
}

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ApiError>,
    pub metadata: Option<ResponseMetadata>,
}

/// API error structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
    pub trace_id: Option<String>,
}

/// Response metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMetadata {
    pub timestamp: DateTime<Utc>,
    pub request_id: String,
    pub version: String,
}

/// Common fields for all entities
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EntityMetadata {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub version: i32,
}

/// Audit trail information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditContext {
    pub user_id: Option<Uuid>,
    pub tenant_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub request_id: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub changes: Option<serde_json::Value>,
}

/// Standard filter operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOperation {
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Contains,
    StartsWith,
    EndsWith,
    In,
    NotIn,
    IsNull,
    IsNotNull,
}

/// Generic filter for API queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filter {
    pub field: String,
    pub operation: FilterOperation,
    pub value: Option<serde_json::Value>,
}

/// Sort direction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Sort specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sort {
    pub field: String,
    pub direction: SortDirection,
}

/// Query parameters for list endpoints
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct QueryParams {
    #[serde(flatten)]
    pub pagination: PaginationParams,
    pub filters: Option<Vec<Filter>>,
    pub sort: Option<Vec<Sort>>,
    pub search: Option<String>,
}

impl Default for QueryParams {
    fn default() -> Self {
        Self {
            pagination: PaginationParams::default(),
            filters: None,
            sort: None,
            search: None,
        }
    }
}

/// Helper trait for models with common operations
pub trait Model {
    type Id;

    fn id(&self) -> &Self::Id;
    fn created_at(&self) -> &DateTime<Utc>;
    fn updated_at(&self) -> &DateTime<Utc>;
}

/// Helper trait for tenant-scoped models
pub trait TenantScoped {
    fn tenant_id(&self) -> &Uuid;
}

/// Helper trait for user-scoped models
pub trait UserScoped {
    fn user_id(&self) -> &Uuid;
}

/// Validation result type
pub type ValidationResult<T> = Result<T, ValidationErrors>;

/// Custom validation errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationErrors {
    pub errors: Vec<ValidationError>,
}

/// Individual validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub code: String,
    pub message: String,
    pub value: Option<serde_json::Value>,
}

impl std::fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Validation failed: {:?}", self.errors)
    }
}

impl std::error::Error for ValidationErrors {}

/// Helper macros for common model operations
#[macro_export]
macro_rules! impl_model {
    ($type:ty, $id_type:ty) => {
        impl Model for $type {
            type Id = $id_type;

            fn id(&self) -> &Self::Id {
                &self.id
            }

            fn created_at(&self) -> &DateTime<Utc> {
                &self.created_at
            }

            fn updated_at(&self) -> &DateTime<Utc> {
                &self.updated_at
            }
        }
    };
}

#[macro_export]
macro_rules! impl_tenant_scoped {
    ($type:ty) => {
        impl TenantScoped for $type {
            fn tenant_id(&self) -> &Uuid {
                &self.tenant_id
            }
        }
    };
}

#[macro_export]
macro_rules! impl_user_scoped {
    ($type:ty) => {
        impl UserScoped for $type {
            fn user_id(&self) -> &Uuid {
                &self.user_id
            }
        }
    };
}

/// Helper function to create API success response
pub fn success_response<T>(data: T) -> ApiResponse<T> {
    ApiResponse {
        success: true,
        data: Some(data),
        error: None,
        metadata: Some(ResponseMetadata {
            timestamp: Utc::now(),
            request_id: Uuid::new_v4().to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }),
    }
}

/// Helper function to create API error response
pub fn error_response(code: &str, message: &str) -> ApiResponse<()> {
    ApiResponse {
        success: false,
        data: None,
        error: Some(ApiError {
            code: code.to_string(),
            message: message.to_string(),
            details: None,
            trace_id: Some(Uuid::new_v4().to_string()),
        }),
        metadata: Some(ResponseMetadata {
            timestamp: Utc::now(),
            request_id: Uuid::new_v4().to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }),
    }
}

/// Helper function to create paginated response
pub fn paginated_response<T>(
    data: Vec<T>,
    total: Option<u64>,
    limit: u32,
    offset: u32,
) -> PaginatedResponse<T> {
    let has_next = if let Some(total) = total {
        offset + limit < total as u32
    } else {
        data.len() as u32 == limit
    };

    let has_previous = offset > 0;

    PaginatedResponse {
        data,
        pagination: PaginationMetadata {
            total,
            limit,
            offset,
            has_next,
            has_previous,
            next_cursor: None, // TODO: Implement cursor-based pagination
            previous_cursor: None,
        },
    }
}
