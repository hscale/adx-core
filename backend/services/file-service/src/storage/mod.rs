//! ADX CORE - Storage Provider Abstraction
//!
//! This module provides abstraction over different storage providers
//! (local filesystem, S3, etc.) with a common interface for file operations.

use async_trait::async_trait;
use bytes::Bytes;
use std::collections::HashMap;
use std::io;
use std::path::Path;
use tokio::io::AsyncRead;
use uuid::Uuid;

pub mod local;
pub mod provider;
pub mod s3;

pub use local::LocalStorage;
pub use provider::StorageProvider;
pub use s3::S3Storage;

/// Storage operation result
pub type StorageResult<T> = Result<T, StorageError>;

/// Storage operation errors
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Access denied: {path}")]
    AccessDenied { path: String },

    #[error("Storage quota exceeded")]
    QuotaExceeded,

    #[error("Invalid file path: {path}")]
    InvalidPath { path: String },

    #[error("File already exists: {path}")]
    FileExists { path: String },

    #[error("IO error: {source}")]
    Io {
        #[from]
        source: io::Error,
    },

    #[error("Network error: {message}")]
    Network { message: String },

    #[error("Authentication failed")]
    AuthenticationFailed,

    #[error("Configuration error: {message}")]
    Configuration { message: String },

    #[error("Internal storage error: {message}")]
    Internal { message: String },
}

/// File metadata from storage
#[derive(Debug, Clone)]
pub struct StorageFileMetadata {
    /// File size in bytes
    pub size: u64,
    /// MIME type if available
    pub content_type: Option<String>,
    /// Last modified timestamp
    pub last_modified: Option<chrono::DateTime<chrono::Utc>>,
    /// ETag or version identifier
    pub etag: Option<String>,
    /// Additional provider-specific metadata
    pub metadata: HashMap<String, String>,
}

/// Upload options for storage operations
#[derive(Debug, Clone, Default)]
pub struct UploadOptions {
    /// Content type to set
    pub content_type: Option<String>,
    /// File metadata
    pub metadata: HashMap<String, String>,
    /// Cache control headers
    pub cache_control: Option<String>,
    /// Content encoding
    pub content_encoding: Option<String>,
    /// Server-side encryption options
    pub encryption: Option<EncryptionOptions>,
}

/// Encryption options for storage
#[derive(Debug, Clone)]
pub struct EncryptionOptions {
    /// Encryption algorithm
    pub algorithm: String,
    /// KMS key ID (for cloud providers)
    pub key_id: Option<String>,
    /// Custom encryption key
    pub key: Option<String>,
}

/// Download options for storage operations
#[derive(Debug, Clone, Default)]
pub struct DownloadOptions {
    /// Byte range to download (start, end)
    pub range: Option<(u64, Option<u64>)>,
    /// If-Modified-Since header
    pub if_modified_since: Option<chrono::DateTime<chrono::Utc>>,
    /// If-None-Match header (ETag)
    pub if_none_match: Option<String>,
}

/// Pre-signed URL options
#[derive(Debug, Clone)]
pub struct PreSignedUrlOptions {
    /// URL expiration time
    pub expires_in: std::time::Duration,
    /// HTTP method for the URL
    pub method: PreSignedUrlMethod,
    /// Content type restriction
    pub content_type: Option<String>,
    /// Content length restriction
    pub content_length_range: Option<(u64, u64)>,
}

/// HTTP methods for pre-signed URLs
#[derive(Debug, Clone)]
pub enum PreSignedUrlMethod {
    Get,
    Put,
    Post,
    Delete,
}

impl Default for PreSignedUrlOptions {
    fn default() -> Self {
        Self {
            expires_in: std::time::Duration::from_secs(3600), // 1 hour
            method: PreSignedUrlMethod::Get,
            content_type: None,
            content_length_range: None,
        }
    }
}

/// Multipart upload session
#[derive(Debug, Clone)]
pub struct MultipartUpload {
    /// Upload session ID
    pub upload_id: String,
    /// File path/key
    pub key: String,
    /// Upload metadata
    pub metadata: HashMap<String, String>,
}

/// Multipart upload part
#[derive(Debug, Clone)]
pub struct UploadPart {
    /// Part number (1-based)
    pub part_number: u32,
    /// Part ETag
    pub etag: String,
    /// Part size in bytes
    pub size: u64,
}

/// Storage provider trait
#[async_trait]
pub trait StorageProviderTrait: Send + Sync {
    /// Upload a file to storage
    async fn upload<R>(
        &self,
        path: &str,
        reader: R,
        options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata>
    where
        R: AsyncRead + Send + Unpin + 'static;

    /// Upload bytes to storage
    async fn upload_bytes(
        &self,
        path: &str,
        data: Bytes,
        options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata>;

    /// Download a file from storage
    async fn download(&self, path: &str, options: DownloadOptions) -> StorageResult<Bytes>;

    /// Download a file to a writer
    async fn download_to_writer<W>(
        &self,
        path: &str,
        writer: W,
        options: DownloadOptions,
    ) -> StorageResult<u64>
    where
        W: tokio::io::AsyncWrite + Send + Unpin + 'static;

    /// Get file metadata
    async fn get_metadata(&self, path: &str) -> StorageResult<StorageFileMetadata>;

    /// Check if file exists
    async fn exists(&self, path: &str) -> StorageResult<bool>;

    /// Delete a file
    async fn delete(&self, path: &str) -> StorageResult<()>;

    /// Delete multiple files
    async fn delete_batch(&self, paths: &[String]) -> StorageResult<Vec<(String, StorageResult<()>)>>;

    /// Copy a file
    async fn copy(&self, from: &str, to: &str) -> StorageResult<StorageFileMetadata>;

    /// Move a file
    async fn move_file(&self, from: &str, to: &str) -> StorageResult<StorageFileMetadata> {
        let metadata = self.copy(from, to).await?;
        self.delete(from).await?;
        Ok(metadata)
    }

    /// List files with prefix
    async fn list(&self, prefix: &str, limit: Option<usize>) -> StorageResult<Vec<String>>;

    /// Generate pre-signed URL for file access
    async fn generate_presigned_url(
        &self,
        path: &str,
        options: PreSignedUrlOptions,
    ) -> StorageResult<String>;

    /// Start multipart upload
    async fn start_multipart_upload(
        &self,
        path: &str,
        options: UploadOptions,
    ) -> StorageResult<MultipartUpload>;

    /// Upload a part in multipart upload
    async fn upload_part(
        &self,
        upload: &MultipartUpload,
        part_number: u32,
        data: Bytes,
    ) -> StorageResult<UploadPart>;

    /// Complete multipart upload
    async fn complete_multipart_upload(
        &self,
        upload: &MultipartUpload,
        parts: Vec<UploadPart>,
    ) -> StorageResult<StorageFileMetadata>;

    /// Abort multipart upload
    async fn abort_multipart_upload(&self, upload: &MultipartUpload) -> StorageResult<()>;

    /// Get storage usage statistics
    async fn get_usage_stats(&self) -> StorageResult<StorageUsageStats>;

    /// Health check for storage provider
    async fn health_check(&self) -> StorageResult<StorageHealthStatus>;
}

/// Storage usage statistics
#[derive(Debug, Clone)]
pub struct StorageUsageStats {
    /// Total number of files
    pub file_count: u64,
    /// Total storage used in bytes
    pub total_size: u64,
    /// Available storage in bytes (if applicable)
    pub available_size: Option<u64>,
    /// Storage quota in bytes (if applicable)
    pub quota: Option<u64>,
}

/// Storage health status
#[derive(Debug, Clone)]
pub struct StorageHealthStatus {
    /// Whether storage is healthy
    pub is_healthy: bool,
    /// Health check message
    pub message: String,
    /// Response time in milliseconds
    pub response_time_ms: u64,
    /// Additional health metrics
    pub metrics: HashMap<String, String>,
}

/// Utility functions for storage operations
pub mod utils {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::path::Path;

    /// Generate a unique storage path for a file
    pub fn generate_storage_path(
        tenant_id: &Uuid,
        file_id: &Uuid,
        original_name: &str,
    ) -> String {
        let extension = Path::new(original_name)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        let extension_part = if extension.is_empty() {
            String::new()
        } else {
            format!(".{}", extension)
        };

        format!(
            "tenants/{}/files/{}/{}{}",
            tenant_id, file_id, file_id, extension_part
        )
    }

    /// Generate a storage path for thumbnails
    pub fn generate_thumbnail_path(
        tenant_id: &Uuid,
        file_id: &Uuid,
        size: &str,
        format: &str,
    ) -> String {
        format!(
            "tenants/{}/thumbnails/{}/{}.{}",
            tenant_id, file_id, size, format
        )
    }

    /// Sanitize filename for storage
    pub fn sanitize_filename(filename: &str) -> String {
        filename
            .chars()
            .map(|c| match c {
                // Replace problematic characters
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                // Keep alphanumeric and common safe characters
                c if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') => c,
                // Replace everything else with underscore
                _ => '_',
            })
            .collect::<String>()
            .trim()
            .to_string()
    }

    /// Calculate SHA-256 hash of data
    pub fn calculate_hash(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }

    /// Calculate SHA-256 hash from async reader
    pub async fn calculate_hash_from_reader<R>(mut reader: R) -> io::Result<String>
    where
        R: tokio::io::AsyncRead + Unpin,
    {
        use tokio::io::AsyncReadExt;

        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];

        loop {
            let bytes_read = reader.read(&mut buffer).await?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }

        Ok(hex::encode(hasher.finalize()))
    }

    /// Validate storage path
    pub fn validate_storage_path(path: &str) -> Result<(), StorageError> {
        if path.is_empty() {
            return Err(StorageError::InvalidPath {
                path: path.to_string(),
            });
        }

        // Check for path traversal attempts
        if path.contains("..") || path.contains("//") {
            return Err(StorageError::InvalidPath {
                path: path.to_string(),
            });
        }

        // Check for absolute paths
        if path.starts_with('/') || path.contains(':') {
            return Err(StorageError::InvalidPath {
                path: path.to_string(),
            });
        }

        Ok(())
    }

    /// Get MIME type from file extension
    pub fn get_mime_type(filename: &str) -> String {
        mime_guess::from_path(filename)
            .first_or_octet_stream()
            .to_string()
    }

    /// Check if MIME type is allowed
    pub fn is_mime_type_allowed(
        mime_type: &str,
        allowed_types: &[String],
        blocked_types: &[String],
    ) -> bool {
        // Check blocked types first
        if blocked_types.iter().any(|blocked| mime_type == blocked) {
            return false;
        }

        // If no allowed types specified, allow all (except blocked)
        if allowed_types.is_empty() {
            return true;
        }

        // Check if mime type is in allowed list
        allowed_types.iter().any(|allowed| {
            // Support wildcard matching (e.g., "image/*")
            if allowed.ends_with("/*") {
                let prefix = &allowed[..allowed.len() - 2];
                mime_type.starts_with(prefix)
            } else {
                mime_type == allowed
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_storage_path() {
        let tenant_id = Uuid::new_v4();
        let file_id = Uuid::new_v4();
        let path = utils::generate_storage_path(&tenant_id, &file_id, "test.jpg");

        assert!(path.contains(&tenant_id.to_string()));
        assert!(path.contains(&file_id.to_string()));
        assert!(path.ends_with(".jpg"));
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(utils::sanitize_filename("test.jpg"), "test.jpg");
        assert_eq!(utils::sanitize_filename("test/file.jpg"), "test_file.jpg");
        assert_eq!(utils::sanitize_filename("test:file?.jpg"), "test_file_.jpg");
        assert_eq!(utils::sanitize_filename("  test  "), "test");
    }

    #[test]
    fn test_validate_storage_path() {
        assert!(utils::validate_storage_path("valid/path.jpg").is_ok());
        assert!(utils::validate_storage_path("../invalid").is_err());
        assert!(utils::validate_storage_path("/absolute").is_err());
        assert!(utils::validate_storage_path("").is_err());
    }

    #[test]
    fn test_mime_type_checking() {
        let allowed = vec!["image/*".to_string(), "text/plain".to_string()];
        let blocked = vec!["application/x-executable".to_string()];

        assert!(utils::is_mime_type_allowed("image/jpeg", &allowed, &blocked));
        assert!(utils::is_mime_type_allowed("image/png", &allowed, &blocked));
        assert!(utils::is_mime_type_allowed("text/plain", &allowed, &blocked));
        assert!(!utils::is_mime_type_allowed("video/mp4", &allowed, &blocked));
        assert!(!utils::is_mime_type_allowed("application/x-executable", &allowed, &blocked));
    }

    #[test]
    fn test_calculate_hash() {
        let data = b"test data";
        let hash = utils::calculate_hash(data);
        assert_eq!(hash.len(), 64); // SHA-256 produces 64 character hex string
    }
}
