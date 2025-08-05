//! ADX CORE - File Service Configuration
//!
//! This module handles all configuration for the file service including
//! database, storage, temporal, and service-specific settings.

use adx_shared_types::file::StorageProvider;
use anyhow::Result;
use config::{Config, ConfigError, Environment, File};
use serde::{Deserialize, Serialize};
use std::env;

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Server configuration
    pub server: ServerConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Storage configuration
    pub storage: StorageConfig,

    /// Temporal configuration
    pub temporal: TemporalConfig,

    /// Security configuration
    pub security: SecurityConfig,

    /// Processing configuration
    pub processing: ProcessingConfig,

    /// Metrics configuration
    pub metrics: MetricsConfig,

    /// Logging configuration
    pub logging: LoggingConfig,

    /// File service specific configuration
    pub file_service: FileServiceConfig,
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Port to listen on
    pub port: u16,

    /// Host to bind to
    pub host: String,

    /// Maximum number of concurrent connections
    pub max_connections: usize,

    /// Request timeout in seconds
    pub request_timeout: u64,

    /// Keep-alive timeout in seconds
    pub keep_alive_timeout: u64,

    /// Enable TLS
    pub tls_enabled: bool,

    /// TLS certificate path
    pub tls_cert_path: Option<String>,

    /// TLS private key path
    pub tls_key_path: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 8083,
            host: "0.0.0.0".to_string(),
            max_connections: 1000,
            request_timeout: 30,
            keep_alive_timeout: 5,
            tls_enabled: false,
            tls_cert_path: None,
            tls_key_path: None,
        }
    }
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database URL
    pub url: String,

    /// Maximum number of connections in the pool
    pub max_connections: u32,

    /// Minimum number of connections in the pool
    pub min_connections: u32,

    /// Connection timeout in seconds
    pub connection_timeout: u64,

    /// Idle timeout in seconds
    pub idle_timeout: u64,

    /// Maximum lifetime of a connection in seconds
    pub max_lifetime: u64,

    /// Enable SQL logging
    pub log_queries: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgresql://postgres:password@localhost:5432/adx_files".to_string(),
            max_connections: 20,
            min_connections: 5,
            connection_timeout: 30,
            idle_timeout: 600,
            max_lifetime: 3600,
            log_queries: false,
        }
    }
}

/// Storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    /// Storage provider to use
    pub provider: StorageProvider,

    /// Local storage configuration
    pub local: LocalStorageConfig,

    /// S3 storage configuration
    pub s3: S3StorageConfig,

    /// Global storage settings
    pub global: GlobalStorageConfig,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            provider: StorageProvider::Local,
            local: LocalStorageConfig::default(),
            s3: S3StorageConfig::default(),
            global: GlobalStorageConfig::default(),
        }
    }
}

/// Local storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalStorageConfig {
    /// Root path for file storage
    pub root_path: String,

    /// Create directories if they don't exist
    pub create_dirs: bool,

    /// Set file permissions (octal)
    pub file_permissions: Option<u32>,

    /// Set directory permissions (octal)
    pub dir_permissions: Option<u32>,
}

impl Default for LocalStorageConfig {
    fn default() -> Self {
        Self {
            root_path: "./storage/files".to_string(),
            create_dirs: true,
            file_permissions: Some(0o644),
            dir_permissions: Some(0o755),
        }
    }
}

/// S3 storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3StorageConfig {
    /// S3 bucket name
    pub bucket: String,

    /// AWS region
    pub region: String,

    /// AWS access key ID (optional, can use IAM roles)
    pub access_key_id: Option<String>,

    /// AWS secret access key (optional, can use IAM roles)
    pub secret_access_key: Option<String>,

    /// S3 endpoint URL (for S3-compatible services)
    pub endpoint_url: Option<String>,

    /// Path prefix for all files
    pub prefix: String,

    /// Server-side encryption
    pub encryption: S3EncryptionConfig,

    /// Multipart upload configuration
    pub multipart: S3MultipartConfig,
}

impl Default for S3StorageConfig {
    fn default() -> Self {
        Self {
            bucket: "adx-files".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: None,
            secret_access_key: None,
            endpoint_url: None,
            prefix: "files/".to_string(),
            encryption: S3EncryptionConfig::default(),
            multipart: S3MultipartConfig::default(),
        }
    }
}

/// S3 encryption configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3EncryptionConfig {
    /// Enable server-side encryption
    pub enabled: bool,

    /// Encryption algorithm (AES256, aws:kms)
    pub algorithm: String,

    /// KMS key ID (for aws:kms encryption)
    pub kms_key_id: Option<String>,
}

impl Default for S3EncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: "AES256".to_string(),
            kms_key_id: None,
        }
    }
}

/// S3 multipart upload configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3MultipartConfig {
    /// Minimum part size in bytes (5MB minimum for S3)
    pub part_size: usize,

    /// Maximum number of concurrent parts
    pub max_concurrent_parts: usize,

    /// Threshold for using multipart upload
    pub threshold: usize,
}

impl Default for S3MultipartConfig {
    fn default() -> Self {
        Self {
            part_size: 5 * 1024 * 1024, // 5MB
            max_concurrent_parts: 4,
            threshold: 100 * 1024 * 1024, // 100MB
        }
    }
}

/// Global storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalStorageConfig {
    /// Maximum file size in bytes
    pub max_file_size: i64,

    /// Enable file deduplication
    pub deduplication_enabled: bool,

    /// File retention period in days (None = indefinite)
    pub default_retention_days: Option<u32>,

    /// Enable automatic cleanup of expired files
    pub auto_cleanup_enabled: bool,

    /// Cleanup check interval in hours
    pub cleanup_interval_hours: u32,
}

impl Default for GlobalStorageConfig {
    fn default() -> Self {
        Self {
            max_file_size: 5 * 1024 * 1024 * 1024, // 5GB
            deduplication_enabled: true,
            default_retention_days: None,
            auto_cleanup_enabled: true,
            cleanup_interval_hours: 24,
        }
    }
}

/// Temporal configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalConfig {
    /// Temporal server URL
    pub server_url: String,

    /// Namespace to use
    pub namespace: String,

    /// Task queue for file processing
    pub task_queue: String,

    /// Worker configuration
    pub worker: TemporalWorkerConfig,

    /// Workflow configuration
    pub workflows: TemporalWorkflowConfig,
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            server_url: "http://localhost:7233".to_string(),
            namespace: "default".to_string(),
            task_queue: "file-processing-queue".to_string(),
            worker: TemporalWorkerConfig::default(),
            workflows: TemporalWorkflowConfig::default(),
        }
    }
}

/// Temporal worker configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalWorkerConfig {
    /// Maximum number of concurrent workflow tasks
    pub max_concurrent_workflow_tasks: usize,

    /// Maximum number of concurrent activity tasks
    pub max_concurrent_activity_tasks: usize,

    /// Worker identity
    pub identity: String,

    /// Enable metrics
    pub metrics_enabled: bool,
}

impl Default for TemporalWorkerConfig {
    fn default() -> Self {
        Self {
            max_concurrent_workflow_tasks: 100,
            max_concurrent_activity_tasks: 200,
            identity: "adx-file-service".to_string(),
            metrics_enabled: true,
        }
    }
}

/// Temporal workflow configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalWorkflowConfig {
    /// Default workflow timeout in seconds
    pub default_timeout: u64,

    /// Default retry policy
    pub default_retry_attempts: u32,

    /// Workflow execution timeout in seconds
    pub execution_timeout: u64,

    /// Schedule-to-close timeout in seconds
    pub schedule_to_close_timeout: u64,
}

impl Default for TemporalWorkflowConfig {
    fn default() -> Self {
        Self {
            default_timeout: 3600, // 1 hour
            default_retry_attempts: 3,
            execution_timeout: 7200,         // 2 hours
            schedule_to_close_timeout: 3600, // 1 hour
        }
    }
}

/// Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// JWT secret for token verification
    pub jwt_secret: String,

    /// JWT token expiration in seconds
    pub jwt_expiration: u64,

    /// Enable CORS
    pub cors_enabled: bool,

    /// Allowed CORS origins
    pub cors_origins: Vec<String>,

    /// Rate limiting configuration
    pub rate_limit: RateLimitConfig,

    /// File security settings
    pub file_security: FileSecurityConfig,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "your-secret-key-change-in-production".to_string(),
            jwt_expiration: 3600, // 1 hour
            cors_enabled: true,
            cors_origins: vec!["*".to_string()],
            rate_limit: RateLimitConfig::default(),
            file_security: FileSecurityConfig::default(),
        }
    }
}

/// Rate limiting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Enable rate limiting
    pub enabled: bool,

    /// Requests per window
    pub requests_per_window: u32,

    /// Window duration in seconds
    pub window_seconds: u64,

    /// Rate limit for uploads (separate limit)
    pub upload_requests_per_window: u32,

    /// Upload window duration in seconds
    pub upload_window_seconds: u64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            requests_per_window: 1000,
            window_seconds: 3600, // 1 hour
            upload_requests_per_window: 50,
            upload_window_seconds: 3600, // 1 hour
        }
    }
}

/// File security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSecurityConfig {
    /// Enable virus scanning
    pub virus_scanning_enabled: bool,

    /// Allowed MIME types (empty = all allowed)
    pub allowed_mime_types: Vec<String>,

    /// Blocked MIME types
    pub blocked_mime_types: Vec<String>,

    /// Maximum filename length
    pub max_filename_length: usize,

    /// Enable content validation
    pub content_validation_enabled: bool,

    /// Enable file signature validation
    pub signature_validation_enabled: bool,
}

impl Default for FileSecurityConfig {
    fn default() -> Self {
        Self {
            virus_scanning_enabled: true,
            allowed_mime_types: Vec::new(),
            blocked_mime_types: vec![
                "application/x-executable".to_string(),
                "application/x-dosexec".to_string(),
                "application/x-msdos-program".to_string(),
                "application/x-msdownload".to_string(),
            ],
            max_filename_length: 255,
            content_validation_enabled: true,
            signature_validation_enabled: true,
        }
    }
}

/// Processing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingConfig {
    /// Enable thumbnail generation
    pub thumbnails_enabled: bool,

    /// Thumbnail configuration
    pub thumbnails: ThumbnailConfig,

    /// Metadata extraction configuration
    pub metadata_extraction: MetadataExtractionConfig,

    /// Content indexing configuration
    pub content_indexing: ContentIndexingConfig,
}

impl Default for ProcessingConfig {
    fn default() -> Self {
        Self {
            thumbnails_enabled: true,
            thumbnails: ThumbnailConfig::default(),
            metadata_extraction: MetadataExtractionConfig::default(),
            content_indexing: ContentIndexingConfig::default(),
        }
    }
}

/// Thumbnail generation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailConfig {
    /// Thumbnail sizes to generate
    pub sizes: Vec<ThumbnailSize>,

    /// Image quality (1-100)
    pub quality: u8,

    /// Image format for thumbnails
    pub format: String,

    /// Maximum source image size for thumbnail generation
    pub max_source_size: i64,
}

impl Default for ThumbnailConfig {
    fn default() -> Self {
        Self {
            sizes: vec![
                ThumbnailSize {
                    name: "small".to_string(),
                    width: 150,
                    height: 150,
                },
                ThumbnailSize {
                    name: "medium".to_string(),
                    width: 300,
                    height: 300,
                },
                ThumbnailSize {
                    name: "large".to_string(),
                    width: 600,
                    height: 600,
                },
            ],
            quality: 85,
            format: "jpeg".to_string(),
            max_source_size: 50 * 1024 * 1024, // 50MB
        }
    }
}

/// Thumbnail size configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailSize {
    /// Size name identifier
    pub name: String,

    /// Thumbnail width
    pub width: u32,

    /// Thumbnail height
    pub height: u32,
}

/// Metadata extraction configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataExtractionConfig {
    /// Enable metadata extraction
    pub enabled: bool,

    /// Extract EXIF data from images
    pub extract_exif: bool,

    /// Extract video metadata
    pub extract_video_metadata: bool,

    /// Extract audio metadata
    pub extract_audio_metadata: bool,

    /// Extract document metadata
    pub extract_document_metadata: bool,
}

impl Default for MetadataExtractionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            extract_exif: true,
            extract_video_metadata: true,
            extract_audio_metadata: true,
            extract_document_metadata: true,
        }
    }
}

/// Content indexing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentIndexingConfig {
    /// Enable content indexing
    pub enabled: bool,

    /// Index text content for search
    pub index_text_content: bool,

    /// Index document content
    pub index_document_content: bool,

    /// Maximum file size for content indexing
    pub max_file_size: i64,
}

impl Default for ContentIndexingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            index_text_content: true,
            index_document_content: true,
            max_file_size: 10 * 1024 * 1024, // 10MB
        }
    }
}

/// Metrics configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    /// Enable metrics collection
    pub enabled: bool,

    /// Metrics server port
    pub port: u16,

    /// Metrics endpoint path
    pub path: String,

    /// Enable detailed metrics
    pub detailed_metrics: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 9090,
            path: "/metrics".to_string(),
            detailed_metrics: false,
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level
    pub level: String,

    /// Log format (json, text)
    pub format: String,

    /// Enable structured logging
    pub structured: bool,

    /// Log file path (optional)
    pub file_path: Option<String>,

    /// Enable audit logging
    pub audit_enabled: bool,

    /// Audit log file path
    pub audit_file_path: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "json".to_string(),
            structured: true,
            file_path: None,
            audit_enabled: true,
            audit_file_path: None,
        }
    }
}

/// File service specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileServiceConfig {
    /// Service name
    pub name: String,

    /// Service version
    pub version: String,

    /// Enable development mode
    pub dev_mode: bool,

    /// Upload chunk size in bytes
    pub upload_chunk_size: usize,

    /// Maximum concurrent uploads per user
    pub max_concurrent_uploads: usize,

    /// File cleanup configuration
    pub cleanup: FileCleanupConfig,
}

impl Default for FileServiceConfig {
    fn default() -> Self {
        Self {
            name: "adx-file-service".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            dev_mode: false,
            upload_chunk_size: 1024 * 1024, // 1MB
            max_concurrent_uploads: 5,
            cleanup: FileCleanupConfig::default(),
        }
    }
}

/// File cleanup configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCleanupConfig {
    /// Enable automatic cleanup
    pub enabled: bool,

    /// Cleanup interval in hours
    pub interval_hours: u32,

    /// Clean up temporary files older than this (hours)
    pub temp_file_ttl_hours: u32,

    /// Clean up failed uploads older than this (hours)
    pub failed_upload_ttl_hours: u32,

    /// Clean up orphaned files (files without database records)
    pub cleanup_orphaned_files: bool,
}

impl Default for FileCleanupConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_hours: 24,
            temp_file_ttl_hours: 24,
            failed_upload_ttl_hours: 72,
            cleanup_orphaned_files: true,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            storage: StorageConfig::default(),
            temporal: TemporalConfig::default(),
            security: SecurityConfig::default(),
            processing: ProcessingConfig::default(),
            metrics: MetricsConfig::default(),
            logging: LoggingConfig::default(),
            file_service: FileServiceConfig::default(),
        }
    }
}

impl AppConfig {
    /// Load configuration from environment variables and config files
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut builder = Config::builder();

        // Add default configuration
        builder = builder.add_source(Config::try_from(&AppConfig::default())?);

        // Add configuration file if it exists
        if let Ok(config_path) = env::var("ADX_CONFIG_PATH") {
            builder = builder.add_source(File::with_name(&config_path).required(false));
        } else {
            // Try common config locations
            builder = builder
                .add_source(File::with_name("config/file-service").required(false))
                .add_source(File::with_name("/etc/adx/file-service").required(false));
        }

        // Add environment variables with prefix
        builder = builder.add_source(
            Environment::with_prefix("ADX_FILE")
                .prefix_separator("_")
                .separator("__"),
        );

        // Build and return configuration
        builder.build()?.try_deserialize()
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<()> {
        // Validate server configuration
        if self.server.port == 0 {
            return Err(anyhow::anyhow!("Server port cannot be 0"));
        }

        // Validate database configuration
        if self.database.url.is_empty() {
            return Err(anyhow::anyhow!("Database URL cannot be empty"));
        }

        // Validate storage configuration
        match self.storage.provider {
            StorageProvider::Local => {
                if self.storage.local.root_path.is_empty() {
                    return Err(anyhow::anyhow!("Local storage root path cannot be empty"));
                }
            }
            StorageProvider::S3 => {
                if self.storage.s3.bucket.is_empty() {
                    return Err(anyhow::anyhow!("S3 bucket name cannot be empty"));
                }
                if self.storage.s3.region.is_empty() {
                    return Err(anyhow::anyhow!("S3 region cannot be empty"));
                }
            }
            _ => {
                return Err(anyhow::anyhow!(
                    "Unsupported storage provider: {:?}",
                    self.storage.provider
                ));
            }
        }

        // Validate Temporal configuration
        if self.temporal.server_url.is_empty() {
            return Err(anyhow::anyhow!("Temporal server URL cannot be empty"));
        }

        // Validate security configuration
        if self.security.jwt_secret.is_empty() {
            return Err(anyhow::anyhow!("JWT secret cannot be empty"));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.server.port, 8083);
        assert_eq!(config.storage.provider, StorageProvider::Local);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default();

        // Test invalid port
        config.server.port = 0;
        assert!(config.validate().is_err());

        // Reset and test empty database URL
        config = AppConfig::default();
        config.database.url = String::new();
        assert!(config.validate().is_err());

        // Reset and test empty JWT secret
        config = AppConfig::default();
        config.security.jwt_secret = String::new();
        assert!(config.validate().is_err());
    }
}
