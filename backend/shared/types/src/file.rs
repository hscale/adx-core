//! File management and storage types

use crate::{common::AdxError, EntityId, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use validator::Validate;

/// File metadata entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileMetadata {
    /// Unique file identifier
    pub id: EntityId,
    /// Tenant ID this file belongs to
    pub tenant_id: EntityId,
    /// User ID who uploaded the file
    pub uploaded_by: EntityId,
    /// Original filename
    pub filename: String,
    /// File extension
    pub extension: Option<String>,
    /// MIME type
    pub mime_type: String,
    /// File size in bytes
    pub size_bytes: u64,
    /// File hash (SHA-256)
    pub hash: String,
    /// Storage path or key
    pub storage_path: String,
    /// Storage provider used
    pub storage_provider: StorageProvider,
    /// File status
    pub status: FileStatus,
    /// File visibility
    pub visibility: FileVisibility,
    /// File tags
    pub tags: Vec<String>,
    /// File description
    pub description: Option<String>,
    /// Parent folder ID
    pub folder_id: Option<EntityId>,
    /// Download count
    pub download_count: u64,
    /// Last download timestamp
    pub last_downloaded_at: Option<Timestamp>,
    /// Virus scan result
    pub virus_scan_result: Option<VirusScanResult>,
    /// File metadata extracted from content
    pub extracted_metadata: Option<serde_json::Value>,
    /// File creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// File deletion timestamp (soft delete)
    pub deleted_at: Option<Timestamp>,
}

/// File upload request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FileUploadRequest {
    /// Original filename
    #[validate(length(min = 1, max = 255))]
    pub filename: String,
    /// MIME type
    pub mime_type: String,
    /// File size in bytes
    #[validate(range(min = 1, max = 1073741824))] // 1GB max
    pub size_bytes: u64,
    /// File visibility
    pub visibility: Option<FileVisibility>,
    /// File description
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    /// File tags
    pub tags: Option<Vec<String>>,
    /// Parent folder ID
    pub folder_id: Option<EntityId>,
}

/// File update request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FileUpdateRequest {
    /// New filename
    #[validate(length(min = 1, max = 255))]
    pub filename: Option<String>,
    /// File visibility
    pub visibility: Option<FileVisibility>,
    /// File description
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    /// File tags
    pub tags: Option<Vec<String>>,
    /// Parent folder ID
    pub folder_id: Option<EntityId>,
}

/// Storage provider enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum StorageProvider {
    /// Local filesystem storage
    Local,
    /// Amazon S3
    S3,
    /// Google Cloud Storage
    Gcs,
    /// Azure Blob Storage
    Azure,
    /// MinIO (S3-compatible)
    Minio,
}

/// File status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    /// File is being uploaded
    Uploading,
    /// File upload is complete and being processed
    Processing,
    /// File is available for use
    Available,
    /// File processing failed
    Failed,
    /// File is being archived
    Archiving,
    /// File is archived
    Archived,
    /// File is marked for deletion
    PendingDeletion,
}

/// File visibility settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FileVisibility {
    /// File is private to the user
    Private,
    /// File is shared within the tenant
    Tenant,
    /// File is publicly accessible
    Public,
    /// File is shared with specific users
    Shared,
}

/// Virus scan result
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VirusScanResult {
    /// Whether the file is clean
    pub is_clean: bool,
    /// Scanner used
    pub scanner: String,
    /// Scan timestamp
    pub scanned_at: Timestamp,
    /// Threats found (if any)
    pub threats: Vec<String>,
    /// Scan details
    pub details: Option<serde_json::Value>,
}

/// File folder entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileFolder {
    /// Unique folder identifier
    pub id: EntityId,
    /// Tenant ID this folder belongs to
    pub tenant_id: EntityId,
    /// User ID who created the folder
    pub created_by: EntityId,
    /// Folder name
    pub name: String,
    /// Folder description
    pub description: Option<String>,
    /// Parent folder ID (None for root folders)
    pub parent_id: Option<EntityId>,
    /// Folder path (e.g., "/Documents/Projects")
    pub path: String,
    /// Folder visibility
    pub visibility: FileVisibility,
    /// Folder creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
    /// Folder deletion timestamp (soft delete)
    pub deleted_at: Option<Timestamp>,
}

/// Folder creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateFolderRequest {
    /// Folder name
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    /// Folder description
    #[validate(length(max = 500))]
    pub description: Option<String>,
    /// Parent folder ID
    pub parent_id: Option<EntityId>,
    /// Folder visibility
    pub visibility: Option<FileVisibility>,
}

/// File share entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileShare {
    /// Unique share identifier
    pub id: EntityId,
    /// File ID being shared
    pub file_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User who created the share
    pub shared_by: EntityId,
    /// User the file is shared with (if specific user)
    pub shared_with: Option<EntityId>,
    /// Share token for public links
    pub share_token: Option<String>,
    /// Share permissions
    pub permissions: SharePermissions,
    /// Share expiration
    pub expires_at: Option<Timestamp>,
    /// Whether the share requires a password
    pub password_protected: bool,
    /// Share creation timestamp
    pub created_at: Timestamp,
    /// Last access timestamp
    pub last_accessed_at: Option<Timestamp>,
    /// Access count
    pub access_count: u64,
}

/// Share permissions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SharePermissions {
    /// Can view/download the file
    pub can_view: bool,
    /// Can edit the file metadata
    pub can_edit: bool,
    /// Can delete the file
    pub can_delete: bool,
    /// Can share the file with others
    pub can_share: bool,
}

impl Default for SharePermissions {
    fn default() -> Self {
        Self {
            can_view: true,
            can_edit: false,
            can_delete: false,
            can_share: false,
        }
    }
}

/// File share creation request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateFileShareRequest {
    /// File ID to share
    pub file_id: EntityId,
    /// User to share with (optional for public shares)
    pub shared_with: Option<EntityId>,
    /// Share permissions
    pub permissions: Option<SharePermissions>,
    /// Share expiration
    pub expires_at: Option<Timestamp>,
    /// Whether the share requires a password
    pub password_protected: Option<bool>,
    /// Password for protected shares
    #[validate(length(min = 6, max = 128))]
    pub password: Option<String>,
}

/// File download request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDownloadRequest {
    /// File ID to download
    pub file_id: EntityId,
    /// Share token (for shared files)
    pub share_token: Option<String>,
    /// Password (for password-protected shares)
    pub password: Option<String>,
    /// Whether to increment download count
    pub track_download: Option<bool>,
}

/// File download response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDownloadResponse {
    /// Download URL (signed URL for cloud storage)
    pub download_url: String,
    /// URL expiration timestamp
    pub expires_at: Timestamp,
    /// File metadata
    pub metadata: FileMetadata,
}

/// File upload session for large files
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileUploadSession {
    /// Unique upload session identifier
    pub id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User ID who initiated the upload
    pub user_id: EntityId,
    /// Original filename
    pub filename: String,
    /// Total file size
    pub total_size_bytes: u64,
    /// Uploaded size so far
    pub uploaded_size_bytes: u64,
    /// Chunk size for multipart upload
    pub chunk_size_bytes: u64,
    /// Upload session status
    pub status: UploadSessionStatus,
    /// Storage provider session ID
    pub provider_session_id: Option<String>,
    /// Upload session expiration
    pub expires_at: Timestamp,
    /// Session creation timestamp
    pub created_at: Timestamp,
    /// Last update timestamp
    pub updated_at: Timestamp,
}

/// Upload session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum UploadSessionStatus {
    /// Session is active and accepting chunks
    Active,
    /// Upload is complete, finalizing
    Completing,
    /// Upload completed successfully
    Completed,
    /// Upload was aborted
    Aborted,
    /// Upload session expired
    Expired,
    /// Upload failed
    Failed,
}

/// File processing job
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileProcessingJob {
    /// Unique job identifier
    pub id: EntityId,
    /// File ID being processed
    pub file_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Processing job type
    pub job_type: ProcessingJobType,
    /// Job status
    pub status: ProcessingJobStatus,
    /// Job progress (0-100)
    pub progress: u8,
    /// Job result data
    pub result: Option<serde_json::Value>,
    /// Error message (if failed)
    pub error_message: Option<String>,
    /// Job creation timestamp
    pub created_at: Timestamp,
    /// Job start timestamp
    pub started_at: Option<Timestamp>,
    /// Job completion timestamp
    pub completed_at: Option<Timestamp>,
}

/// Processing job types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingJobType {
    /// Extract metadata from file
    MetadataExtraction,
    /// Generate thumbnail for image/video
    ThumbnailGeneration,
    /// Scan file for viruses
    VirusScanning,
    /// Convert file format
    FormatConversion,
    /// Extract text content (OCR, document parsing)
    TextExtraction,
    /// Compress file
    Compression,
    /// Encrypt file
    Encryption,
}

/// Processing job status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingJobStatus {
    /// Job is queued for processing
    Queued,
    /// Job is currently being processed
    Processing,
    /// Job completed successfully
    Completed,
    /// Job failed
    Failed,
    /// Job was cancelled
    Cancelled,
}

/// File statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileStatistics {
    /// Tenant ID
    pub tenant_id: EntityId,
    /// Total number of files
    pub total_files: u64,
    /// Total storage used in bytes
    pub total_storage_bytes: u64,
    /// Files by status
    pub files_by_status: HashMap<FileStatus, u64>,
    /// Files by type (MIME type)
    pub files_by_type: HashMap<String, u64>,
    /// Storage by provider
    pub storage_by_provider: HashMap<StorageProvider, u64>,
    /// Statistics calculation timestamp
    pub calculated_at: Timestamp,
}

/// File operation audit log
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileAuditLog {
    /// Unique audit log identifier
    pub id: EntityId,
    /// File ID
    pub file_id: EntityId,
    /// Tenant ID
    pub tenant_id: EntityId,
    /// User who performed the operation
    pub user_id: EntityId,
    /// Operation performed
    pub operation: FileOperation,
    /// IP address of the client
    pub client_ip: Option<String>,
    /// User agent string
    pub user_agent: Option<String>,
    /// Additional operation details
    pub details: Option<serde_json::Value>,
    /// Operation timestamp
    pub timestamp: Timestamp,
}

/// File operations for audit logging
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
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
    /// Share was revoked
    Unshare,
    /// File was moved to different folder
    Move,
    /// File was copied
    Copy,
    /// File was restored from trash
    Restore,
}

/// File errors specific to file operations
#[derive(Debug, Clone, PartialEq)]
pub enum FileError {
    /// File not found
    FileNotFound,
    /// File already exists
    FileAlreadyExists,
    /// Unsupported file type
    UnsupportedFileType,
    /// File too large
    FileTooLarge,
    /// Storage quota exceeded
    StorageQuotaExceeded,
    /// Virus detected in file
    VirusDetected,
    /// Upload session not found
    UploadSessionNotFound,
    /// Upload session expired
    UploadSessionExpired,
    /// Invalid chunk
    InvalidChunk,
    /// Processing failed
    ProcessingFailed(String),
    /// Storage provider error
    StorageProviderError(String),
    /// Share not found
    ShareNotFound,
    /// Share expired
    ShareExpired,
    /// Invalid share password
    InvalidSharePassword,
    /// Insufficient permissions
    InsufficientPermissions,
}

impl From<FileError> for AdxError {
    fn from(file_error: FileError) -> Self {
        match file_error {
            FileError::FileNotFound => AdxError::NotFound {
                resource_type: "File".to_string(),
                resource_id: "unknown".to_string(),
            },
            FileError::FileAlreadyExists => AdxError::Conflict {
                message: "File already exists".to_string(),
            },
            FileError::UnsupportedFileType => AdxError::Validation {
                message: "Unsupported file type".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::FileTooLarge => AdxError::Validation {
                message: "File size exceeds maximum allowed size".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::StorageQuotaExceeded => AdxError::RateLimit {
                message: "Storage quota exceeded".to_string(),
            },
            FileError::VirusDetected => AdxError::Validation {
                message: "Virus detected in file".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::UploadSessionNotFound => AdxError::NotFound {
                resource_type: "UploadSession".to_string(),
                resource_id: "unknown".to_string(),
            },
            FileError::UploadSessionExpired => AdxError::Validation {
                message: "Upload session has expired".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::InvalidChunk => AdxError::Validation {
                message: "Invalid file chunk".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::ProcessingFailed(msg) => AdxError::Internal {
                message: format!("File processing failed: {}", msg),
            },
            FileError::StorageProviderError(msg) => AdxError::ExternalService {
                service: "Storage Provider".to_string(),
                message: msg,
            },
            FileError::ShareNotFound => AdxError::NotFound {
                resource_type: "FileShare".to_string(),
                resource_id: "unknown".to_string(),
            },
            FileError::ShareExpired => AdxError::Validation {
                message: "File share has expired".to_string(),
                field_errors: std::collections::HashMap::new(),
            },
            FileError::InvalidSharePassword => AdxError::Authentication {
                message: "Invalid share password".to_string(),
            },
            FileError::InsufficientPermissions => AdxError::Authorization {
                message: "Insufficient permissions to access file".to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_status_serialization() {
        let status = FileStatus::Available;
        let serialized = serde_json::to_string(&status).unwrap();
        assert_eq!(serialized, "\"available\"");

        let deserialized: FileStatus = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, FileStatus::Available);
    }

    #[test]
    fn test_file_visibility_serialization() {
        let visibility = FileVisibility::Private;
        let serialized = serde_json::to_string(&visibility).unwrap();
        assert_eq!(serialized, "\"private\"");
    }

    #[test]
    fn test_storage_provider_serialization() {
        let provider = StorageProvider::S3;
        let serialized = serde_json::to_string(&provider).unwrap();
        assert_eq!(serialized, "\"s3\"");
    }

    #[test]
    fn test_share_permissions_default() {
        let permissions = SharePermissions::default();
        assert!(permissions.can_view);
        assert!(!permissions.can_edit);
        assert!(!permissions.can_delete);
        assert!(!permissions.can_share);
    }

    #[test]
    fn test_file_error_conversion() {
        let file_error = FileError::FileTooLarge;
        let adx_error: AdxError = file_error.into();

        match adx_error {
            AdxError::Validation { message, .. } => {
                assert_eq!(message, "File size exceeds maximum allowed size");
            }
            _ => panic!("Expected Validation error"),
        }
    }

    #[test]
    fn test_upload_session_status() {
        let status = UploadSessionStatus::Active;
        assert_eq!(status, UploadSessionStatus::Active);
    }

    #[test]
    fn test_processing_job_type() {
        let job_type = ProcessingJobType::VirusScanning;
        let serialized = serde_json::to_string(&job_type).unwrap();
        assert_eq!(serialized, "\"virus_scanning\"");
    }
}
