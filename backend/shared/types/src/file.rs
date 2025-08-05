//! ADX CORE - File Management Types
//!
//! This module contains all shared types related to file management,
//! metadata, storage, and processing within the ADX system.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

/// File metadata stored in the database
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileMetadata {
    /// Unique file identifier
    pub id: Uuid,

    /// Tenant this file belongs to
    pub tenant_id: Uuid,

    /// User who uploaded the file
    pub uploaded_by: Uuid,

    /// Original filename as provided by user
    pub original_name: String,

    /// Sanitized filename used for storage
    pub storage_name: String,

    /// File storage path/key
    pub storage_path: String,

    /// Storage provider used (local, s3, etc.)
    pub storage_provider: StorageProvider,

    /// File size in bytes
    pub size: i64,

    /// MIME type of the file
    pub mime_type: String,

    /// File extension (without dot)
    pub extension: Option<String>,

    /// SHA-256 hash of file content
    pub content_hash: String,

    /// Current processing status
    pub status: FileStatus,

    /// File access visibility
    pub visibility: FileVisibility,

    /// Additional metadata as key-value pairs
    pub metadata: HashMap<String, serde_json::Value>,

    /// File tags for organization
    pub tags: Vec<String>,

    /// When the file was uploaded
    pub created_at: DateTime<Utc>,

    /// When the metadata was last updated
    pub updated_at: DateTime<Utc>,

    /// When the file expires (optional)
    pub expires_at: Option<DateTime<Utc>>,

    /// Version number for optimistic locking
    pub version: i32,
}

/// File upload request structure
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FileUploadRequest {
    /// Original filename
    #[validate(length(min = 1, max = 255))]
    pub filename: String,

    /// File size in bytes
    #[validate(range(min = 1, max = 5368709120))] // 5GB max
    pub size: i64,

    /// MIME type
    #[validate(length(min = 1, max = 255))]
    pub mime_type: String,

    /// File visibility setting
    pub visibility: FileVisibility,

    /// Additional metadata
    pub metadata: Option<HashMap<String, serde_json::Value>>,

    /// File tags
    pub tags: Vec<String>,

    /// Expiration time (optional)
    pub expires_at: Option<DateTime<Utc>>,
}

/// File update request structure
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FileUpdateRequest {
    /// New filename (optional)
    #[validate(length(min = 1, max = 255))]
    pub filename: Option<String>,

    /// New visibility setting (optional)
    pub visibility: Option<FileVisibility>,

    /// Updated metadata (replaces existing)
    pub metadata: Option<HashMap<String, serde_json::Value>>,

    /// Updated tags (replaces existing)
    pub tags: Option<Vec<String>>,

    /// New expiration time (optional)
    pub expires_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: i32,
}

/// File processing status
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum FileStatus {
    /// File is being uploaded
    Uploading,

    /// File upload completed, awaiting processing
    Pending,

    /// File is being processed (virus scan, thumbnails, etc.)
    Processing,

    /// File is ready for use
    Ready,

    /// File processing failed
    Failed,

    /// File has been archived
    Archived,

    /// File has been deleted (soft delete)
    Deleted,
}

impl Default for FileStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// File visibility/access control
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum FileVisibility {
    /// Only accessible by owner
    Private,

    /// Accessible by tenant members
    Tenant,

    /// Publicly accessible (with token)
    Public,

    /// Shared with specific users
    Shared,
}

impl Default for FileVisibility {
    fn default() -> Self {
        Self::Private
    }
}

/// Storage provider enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum StorageProvider {
    /// Local filesystem storage
    Local,

    /// Amazon S3 storage
    S3,

    /// Google Cloud Storage
    Gcs,

    /// Azure Blob Storage
    Azure,
}

impl Default for StorageProvider {
    fn default() -> Self {
        Self::Local
    }
}

/// File download information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDownloadInfo {
    /// File metadata
    pub metadata: FileMetadata,

    /// Pre-signed download URL (for cloud storage)
    pub download_url: Option<String>,

    /// URL expiration time
    pub url_expires_at: Option<DateTime<Utc>>,

    /// Whether this is a direct download or redirect
    pub is_redirect: bool,
}

/// File upload progress information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUploadProgress {
    /// File identifier
    pub file_id: Uuid,

    /// Bytes uploaded so far
    pub bytes_uploaded: i64,

    /// Total file size
    pub total_size: i64,

    /// Upload percentage (0-100)
    pub percentage: f32,

    /// Current upload status
    pub status: FileStatus,

    /// Error message if upload failed
    pub error: Option<String>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// File search/filter criteria
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileSearchCriteria {
    /// Filter by filename (partial match)
    pub filename: Option<String>,

    /// Filter by MIME type
    pub mime_type: Option<String>,

    /// Filter by file extension
    pub extension: Option<String>,

    /// Filter by status
    pub status: Option<FileStatus>,

    /// Filter by visibility
    pub visibility: Option<FileVisibility>,

    /// Filter by tags (any of these tags)
    pub tags: Vec<String>,

    /// Filter by size range
    pub size_min: Option<i64>,
    pub size_max: Option<i64>,

    /// Filter by creation date range
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,

    /// Filter by uploaded user
    pub uploaded_by: Option<Uuid>,

    /// Full-text search in metadata
    pub search_term: Option<String>,
}

/// Pagination parameters for file listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePagination {
    /// Page number (0-based)
    pub page: u32,

    /// Items per page (max 100)
    pub limit: u32,

    /// Sort field
    pub sort_by: FileSortField,

    /// Sort direction
    pub sort_order: SortOrder,
}

impl Default for FilePagination {
    fn default() -> Self {
        Self {
            page: 0,
            limit: 20,
            sort_by: FileSortField::CreatedAt,
            sort_order: SortOrder::Desc,
        }
    }
}

/// File sorting options
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum FileSortField {
    /// Sort by filename
    Name,

    /// Sort by file size
    Size,

    /// Sort by creation date
    CreatedAt,

    /// Sort by last update
    UpdatedAt,

    /// Sort by MIME type
    MimeType,
}

/// Sort order enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SortOrder {
    /// Ascending order
    Asc,

    /// Descending order
    Desc,
}

/// File listing response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileListResponse {
    /// List of files
    pub files: Vec<FileMetadata>,

    /// Total number of files matching criteria
    pub total: u64,

    /// Current page number
    pub page: u32,

    /// Items per page
    pub limit: u32,

    /// Total number of pages
    pub total_pages: u32,

    /// Whether there are more pages
    pub has_next: bool,

    /// Whether there are previous pages
    pub has_prev: bool,
}

/// File processing workflow input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileProcessingWorkflowInput {
    /// File metadata
    pub file_metadata: FileMetadata,

    /// Processing options
    pub processing_options: FileProcessingOptions,

    /// Tenant configuration
    pub tenant_config: TenantFileConfig,
}

/// File processing configuration options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileProcessingOptions {
    /// Enable virus scanning
    pub virus_scan: bool,

    /// Enable thumbnail generation for images
    pub generate_thumbnails: bool,

    /// Enable metadata extraction
    pub extract_metadata: bool,

    /// Enable content indexing for search
    pub index_content: bool,

    /// Custom processing workflows
    pub custom_workflows: Vec<String>,
}

impl Default for FileProcessingOptions {
    fn default() -> Self {
        Self {
            virus_scan: true,
            generate_thumbnails: true,
            extract_metadata: true,
            index_content: false,
            custom_workflows: Vec::new(),
        }
    }
}

/// Tenant-specific file configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantFileConfig {
    /// Maximum file size allowed (bytes)
    pub max_file_size: i64,

    /// Allowed MIME types (empty = all allowed)
    pub allowed_mime_types: Vec<String>,

    /// Blocked MIME types
    pub blocked_mime_types: Vec<String>,

    /// Maximum storage quota (bytes)
    pub storage_quota: Option<i64>,

    /// Default file retention period (days)
    pub default_retention_days: Option<u32>,

    /// Storage provider preference
    pub preferred_storage: StorageProvider,

    /// Processing options
    pub processing_options: FileProcessingOptions,
}

impl Default for TenantFileConfig {
    fn default() -> Self {
        Self {
            max_file_size: 104857600, // 100MB
            allowed_mime_types: Vec::new(),
            blocked_mime_types: vec![
                "application/x-executable".to_string(),
                "application/x-dosexec".to_string(),
            ],
            storage_quota: None,
            default_retention_days: None,
            preferred_storage: StorageProvider::Local,
            processing_options: FileProcessingOptions::default(),
        }
    }
}

/// File thumbnail information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileThumbnail {
    /// Original file ID
    pub file_id: Uuid,

    /// Thumbnail size identifier (e.g., "small", "medium", "large")
    pub size: String,

    /// Thumbnail width in pixels
    pub width: u32,

    /// Thumbnail height in pixels
    pub height: u32,

    /// Thumbnail storage path
    pub storage_path: String,

    /// Thumbnail MIME type
    pub mime_type: String,

    /// Thumbnail file size
    pub size_bytes: i64,

    /// When the thumbnail was generated
    pub created_at: DateTime<Utc>,
}

/// File operation audit log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAuditLog {
    /// Log entry ID
    pub id: Uuid,

    /// File ID that was operated on
    pub file_id: Uuid,

    /// Tenant ID
    pub tenant_id: Uuid,

    /// User who performed the operation
    pub user_id: Uuid,

    /// Operation type
    pub operation: FileOperation,

    /// Operation details/metadata
    pub details: HashMap<String, serde_json::Value>,

    /// Client IP address
    pub client_ip: Option<String>,

    /// User agent
    pub user_agent: Option<String>,

    /// When the operation occurred
    pub timestamp: DateTime<Utc>,
}

/// File operation types for audit logging
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum FileOperation {
    /// File was uploaded
    Upload,

    /// File was downloaded
    Download,

    /// File metadata was updated
    Update,

    /// File was deleted
    Delete,

    /// File was shared
    Share,

    /// File was moved
    Move,

    /// File was copied
    Copy,

    /// File access was granted
    AccessGranted,

    /// File access was revoked
    AccessRevoked,
}

/// Error types for file operations
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
pub enum FileError {
    #[error("File not found: {file_id}")]
    NotFound { file_id: Uuid },

    #[error("Access denied to file: {file_id}")]
    AccessDenied { file_id: Uuid },

    #[error("File size exceeds limit: {size} > {limit}")]
    SizeExceeded { size: i64, limit: i64 },

    #[error("MIME type not allowed: {mime_type}")]
    MimeTypeNotAllowed { mime_type: String },

    #[error("Storage quota exceeded")]
    QuotaExceeded,

    #[error("Invalid file format")]
    InvalidFormat,

    #[error("File is corrupted")]
    Corrupted,

    #[error("Virus detected in file")]
    VirusDetected,

    #[error("Storage provider error: {message}")]
    StorageError { message: String },

    #[error("Processing failed: {reason}")]
    ProcessingFailed { reason: String },

    #[error("Database error: {message}")]
    DatabaseError { message: String },

    #[error("Validation error: {message}")]
    ValidationError { message: String },

    #[error("Internal server error: {message}")]
    InternalError { message: String },
}

/// Result type for file operations
pub type FileResult<T> = Result<T, FileError>;

/// File share information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileShare {
    /// Share ID
    pub id: Uuid,

    /// File being shared
    pub file_id: Uuid,

    /// User who created the share
    pub shared_by: Uuid,

    /// User the file is shared with (optional for public shares)
    pub shared_with: Option<Uuid>,

    /// Share access level
    pub access_level: ShareAccessLevel,

    /// Share expiration time
    pub expires_at: Option<DateTime<Utc>>,

    /// Public share token (for public shares)
    pub share_token: Option<String>,

    /// Whether the share is active
    pub is_active: bool,

    /// When the share was created
    pub created_at: DateTime<Utc>,

    /// When the share was last accessed
    pub last_accessed_at: Option<DateTime<Utc>>,

    /// Number of times the share has been accessed
    pub access_count: u32,
}

/// Share access level enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ShareAccessLevel {
    /// Can only view/download the file
    Read,

    /// Can view and update file metadata
    Write,

    /// Full access including delete
    Admin,
}

impl Default for ShareAccessLevel {
    fn default() -> Self {
        Self::Read
    }
}
