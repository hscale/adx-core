//! ADX CORE Workflow Service - Utilities Module
//!
//! This module provides shared utilities, validation functions, error handling,
//! and helper functions used across the workflow service.

pub mod error;
pub mod helpers;
pub mod metrics;
pub mod security;
pub mod validation;

// Re-export commonly used items
pub use validation::{
    validate_cron_expression, validate_execution_input, validate_template_schema,
    validate_tenant_access, validate_workflow_definition, ValidationError, ValidationResult,
};

pub use error::{
    ErrorCode, ErrorContext, ExecutionError, MonitoringError, SchedulerError, TemplateError,
    WorkflowError,
};

pub use helpers::{
    create_audit_entry, format_duration, generate_execution_id, generate_workflow_id,
    parse_workflow_metadata, sanitize_input, AuditAction, AuditContext,
};

pub use metrics::{
    increment_counter, record_histogram, set_gauge, ExecutionMetrics, MetricsCollector,
    PerformanceMetrics, WorkflowMetrics,
};

pub use security::{
    check_tenant_isolation, mask_sensitive_data, sanitize_user_input, validate_permissions,
    Permission, SecurityContext,
};

/// Common result type for workflow operations
pub type WorkflowResult<T> = Result<T, WorkflowError>;

/// Common result type for execution operations
pub type ExecutionResult<T> = Result<T, ExecutionError>;

/// Common result type for template operations
pub type TemplateResult<T> = Result<T, TemplateError>;

/// Common pagination parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub sort_by: Option<String>,
    pub sort_order: Option<SortOrder>,
}

/// Sort order enumeration
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Asc,
    Desc,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            limit: Some(20),
            sort_by: Some("created_at".to_string()),
            sort_order: Some(SortOrder::Desc),
        }
    }
}

impl PaginationParams {
    /// Get the offset for database queries
    pub fn offset(&self) -> u32 {
        let page = self.page.unwrap_or(1);
        let limit = self.limit.unwrap_or(20);
        (page.saturating_sub(1)) * limit
    }

    /// Get the limit for database queries
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(20).min(100) // Cap at 100 items per page
    }

    /// Get the sort clause for database queries
    pub fn sort_clause(&self) -> String {
        let column = self.sort_by.as_deref().unwrap_or("created_at");
        let order = match self.sort_order.as_ref().unwrap_or(&SortOrder::Desc) {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        };
        format!("{} {}", column, order)
    }
}

/// Common filter parameters for queries
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FilterParams {
    pub tenant_id: Option<uuid::Uuid>,
    pub user_id: Option<uuid::Uuid>,
    pub status: Option<String>,
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_after: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_before: Option<chrono::DateTime<chrono::Utc>>,
    pub tags: Option<Vec<String>>,
    pub search: Option<String>,
}

/// Standard API response wrapper
#[derive(Debug, serde::Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub metadata: Option<ResponseMetadata>,
}

/// Response metadata for paginated results
#[derive(Debug, serde::Serialize)]
pub struct ResponseMetadata {
    pub page: u32,
    pub limit: u32,
    pub total: u64,
    pub total_pages: u32,
    pub has_next: bool,
    pub has_prev: bool,
}

impl<T> ApiResponse<T> {
    /// Create a successful response
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            metadata: None,
        }
    }

    /// Create a successful response with metadata
    pub fn success_with_metadata(data: T, metadata: ResponseMetadata) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            metadata: Some(metadata),
        }
    }

    /// Create an error response
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
            metadata: None,
        }
    }
}

impl ResponseMetadata {
    /// Create metadata from pagination parameters and total count
    pub fn from_pagination(params: &PaginationParams, total: u64) -> Self {
        let page = params.page.unwrap_or(1);
        let limit = params.limit();
        let total_pages = ((total as f64) / (limit as f64)).ceil() as u32;

        Self {
            page,
            limit,
            total,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }
}

/// Utility functions for common operations
pub mod utils {
    use super::*;
    use std::collections::HashMap;

    /// Convert a HashMap to query parameters string
    pub fn map_to_query_params(params: &HashMap<String, String>) -> String {
        params
            .iter()
            .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// Parse query parameters from a string
    pub fn parse_query_params(query: &str) -> HashMap<String, String> {
        query
            .split('&')
            .filter_map(|param| {
                let mut parts = param.splitn(2, '=');
                match (parts.next(), parts.next()) {
                    (Some(key), Some(value)) => Some((
                        urlencoding::decode(key).unwrap_or_default().to_string(),
                        urlencoding::decode(value).unwrap_or_default().to_string(),
                    )),
                    _ => None,
                }
            })
            .collect()
    }

    /// Generate a random string of specified length
    pub fn generate_random_string(length: usize) -> String {
        use rand::{distributions::Alphanumeric, Rng};
        rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(length)
            .map(char::from)
            .collect()
    }

    /// Hash a string using SHA-256
    pub fn hash_string(input: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Convert bytes to human-readable format
    pub fn format_bytes(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        if bytes == 0 {
            return "0 B".to_string();
        }

        let base = 1024_f64;
        let exp = (bytes as f64).log(base).floor() as usize;
        let unit = UNITS.get(exp).unwrap_or(&"TB");
        let size = bytes as f64 / base.powi(exp as i32);

        format!("{:.1} {}", size, unit)
    }

    /// Check if a string is a valid email address
    pub fn is_valid_email(email: &str) -> bool {
        email_address::EmailAddress::is_valid(email)
    }

    /// Truncate a string to a maximum length
    pub fn truncate_string(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}...", &s[..max_len.saturating_sub(3)])
        }
    }

    /// Convert a duration to human-readable format
    pub fn humanize_duration(duration: std::time::Duration) -> String {
        let total_seconds = duration.as_secs();

        if total_seconds < 60 {
            format!("{}s", total_seconds)
        } else if total_seconds < 3600 {
            let minutes = total_seconds / 60;
            let seconds = total_seconds % 60;
            if seconds == 0 {
                format!("{}m", minutes)
            } else {
                format!("{}m {}s", minutes, seconds)
            }
        } else if total_seconds < 86400 {
            let hours = total_seconds / 3600;
            let remaining = total_seconds % 3600;
            let minutes = remaining / 60;
            if minutes == 0 {
                format!("{}h", hours)
            } else {
                format!("{}h {}m", hours, minutes)
            }
        } else {
            let days = total_seconds / 86400;
            let remaining = total_seconds % 86400;
            let hours = remaining / 3600;
            if hours == 0 {
                format!("{}d", days)
            } else {
                format!("{}d {}h", days, hours)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_params_offset() {
        let params = PaginationParams {
            page: Some(3),
            limit: Some(10),
            sort_by: None,
            sort_order: None,
        };
        assert_eq!(params.offset(), 20);
    }

    #[test]
    fn test_pagination_params_limit() {
        let params = PaginationParams {
            page: None,
            limit: Some(200), // Should be capped at 100
            sort_by: None,
            sort_order: None,
        };
        assert_eq!(params.limit(), 100);
    }

    #[test]
    fn test_sort_clause() {
        let params = PaginationParams {
            page: None,
            limit: None,
            sort_by: Some("name".to_string()),
            sort_order: Some(SortOrder::Asc),
        };
        assert_eq!(params.sort_clause(), "name ASC");
    }

    #[test]
    fn test_response_metadata() {
        let params = PaginationParams {
            page: Some(2),
            limit: Some(10),
            sort_by: None,
            sort_order: None,
        };
        let metadata = ResponseMetadata::from_pagination(&params, 25);

        assert_eq!(metadata.page, 2);
        assert_eq!(metadata.limit, 10);
        assert_eq!(metadata.total, 25);
        assert_eq!(metadata.total_pages, 3);
        assert!(metadata.has_next);
        assert!(metadata.has_prev);
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(utils::format_bytes(0), "0 B");
        assert_eq!(utils::format_bytes(1024), "1.0 KB");
        assert_eq!(utils::format_bytes(1536), "1.5 KB");
        assert_eq!(utils::format_bytes(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn test_humanize_duration() {
        use std::time::Duration;

        assert_eq!(utils::humanize_duration(Duration::from_secs(30)), "30s");
        assert_eq!(utils::humanize_duration(Duration::from_secs(90)), "1m 30s");
        assert_eq!(utils::humanize_duration(Duration::from_secs(3660)), "1h 1m");
        assert_eq!(utils::humanize_duration(Duration::from_secs(86400)), "1d");
    }

    #[test]
    fn test_truncate_string() {
        assert_eq!(utils::truncate_string("hello", 10), "hello");
        assert_eq!(utils::truncate_string("hello world", 8), "hello...");
    }
}
