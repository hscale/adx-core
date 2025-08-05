//! ADX CORE - Storage Provider Factory and Trait
//!
//! This module provides a unified interface for different storage providers
//! through an enum and factory pattern, making it easy to switch between
//! storage backends at runtime.

use super::{LocalStorage, S3Storage, StorageProviderTrait, StorageResult};
use crate::config::{StorageConfig, S3StorageConfig, LocalStorageConfig};
use adx_shared_types::file::StorageProvider as StorageProviderType;
use async_trait::async_trait;
use std::sync::Arc;

/// Storage provider enumeration that wraps concrete implementations
#[derive(Debug, Clone)]
pub enum StorageProvider {
    /// Local filesystem storage
    Local(Arc<LocalStorage>),
    /// Amazon S3 storage
    S3(Arc<S3Storage>),
}

impl StorageProvider {
    /// Create a new storage provider from configuration
    pub async fn from_config(config: &StorageConfig) -> StorageResult<Self> {
        match config.provider {
            StorageProviderType::Local => {
                let storage = LocalStorage::new_with_options(
                    &config.local.root_path,
                    config.local.create_dirs,
                    config.local.file_permissions,
                    config.local.dir_permissions,
                ).await?;
                Ok(StorageProvider::Local(Arc::new(storage)))
            }
            StorageProviderType::S3 => {
                let storage = S3Storage::new(&config.s3).await?;
                Ok(StorageProvider::S3(Arc::new(storage)))
            }
            _ => Err(super::StorageError::Configuration {
                message: format!("Unsupported storage provider: {:?}", config.provider),
            }),
        }
    }

    /// Create a local storage provider
    pub async fn local(root_path: &str) -> StorageResult<Self> {
        let storage = LocalStorage::new(root_path).await?;
        Ok(StorageProvider::Local(Arc::new(storage)))
    }

    /// Create a local storage provider with custom options
    pub async fn local_with_options(
        root_path: &str,
        create_dirs: bool,
        file_permissions: Option<u32>,
        dir_permissions: Option<u32>,
    ) -> StorageResult<Self> {
        let storage = LocalStorage::new_with_options(
            root_path,
            create_dirs,
            file_permissions,
            dir_permissions,
        ).await?;
        Ok(StorageProvider::Local(Arc::new(storage)))
    }

    /// Create an S3 storage provider
    pub async fn s3(config: &S3StorageConfig) -> StorageResult<Self> {
        let storage = S3Storage::new(config).await?;
        Ok(StorageProvider::S3(Arc::new(storage)))
    }

    /// Get the storage provider type
    pub fn provider_type(&self) -> StorageProviderType {
        match self {
            StorageProvider::Local(_) => StorageProviderType::Local,
            StorageProvider::S3(_) => StorageProviderType::S3,
        }
    }

    /// Get the underlying storage provider for type-specific operations
    pub fn as_local(&self) -> Option<&LocalStorage> {
        match self {
            StorageProvider::Local(storage) => Some(storage.as_ref()),
            _ => None,
        }
    }

    /// Get the underlying S3 storage provider for type-specific operations
    pub fn as_s3(&self) -> Option<&S3Storage> {
        match self {
            StorageProvider::S3(storage) => Some(storage.as_ref()),
            _ => None,
        }
    }

    /// Check if this is a local storage provider
    pub fn is_local(&self) -> bool {
        matches!(self, StorageProvider::Local(_))
    }

    /// Check if this is an S3 storage provider
    pub fn is_s3(&self) -> bool {
        matches!(self, StorageProvider::S3(_))
    }

    /// Get a human-readable description of the storage provider
    pub fn description(&self) -> String {
        match self {
            StorageProvider::Local(_) => "Local Filesystem Storage".to_string(),
            StorageProvider::S3(_) => "Amazon S3 Storage".to_string(),
        }
    }
}

// Implement the storage provider trait for the enum by delegating to the underlying implementation
#[async_trait]
impl StorageProviderTrait for StorageProvider {
    async fn upload<R>(
        &self,
        path: &str,
        reader: R,
        options: super::UploadOptions,
    ) -> StorageResult<super::StorageFileMetadata>
    where
        R: tokio::io::AsyncRead + Send + Unpin + 'static,
    {
        match self {
            StorageProvider::Local(storage) => storage.upload(path, reader, options).await,
            StorageProvider::S3(storage) => storage.upload(path, reader, options).await,
        }
    }

    async fn upload_bytes(
        &self,
        path: &str,
        data: bytes::Bytes,
        options: super::UploadOptions,
    ) -> StorageResult<super::StorageFileMetadata> {
        match self {
            StorageProvider::Local(storage) => storage.upload_bytes(path, data, options).await,
            StorageProvider::S3(storage) => storage.upload_bytes(path, data, options).await,
        }
    }

    async fn download(
        &self,
        path: &str,
        options: super::DownloadOptions,
    ) -> StorageResult<bytes::Bytes> {
        match self {
            StorageProvider::Local(storage) => storage.download(path, options).await,
            StorageProvider::S3(storage) => storage.download(path, options).await,
        }
    }

    async fn download_to_writer<W>(
        &self,
        path: &str,
        writer: W,
        options: super::DownloadOptions,
    ) -> StorageResult<u64>
    where
        W: tokio::io::AsyncWrite + Send + Unpin + 'static,
    {
        match self {
            StorageProvider::Local(storage) => storage.download_to_writer(path, writer, options).await,
            StorageProvider::S3(storage) => storage.download_to_writer(path, writer, options).await,
        }
    }

    async fn get_metadata(&self, path: &str) -> StorageResult<super::StorageFileMetadata> {
        match self {
            StorageProvider::Local(storage) => storage.get_metadata(path).await,
            StorageProvider::S3(storage) => storage.get_metadata(path).await,
        }
    }

    async fn exists(&self, path: &str) -> StorageResult<bool> {
        match self {
            StorageProvider::Local(storage) => storage.exists(path).await,
            StorageProvider::S3(storage) => storage.exists(path).await,
        }
    }

    async fn delete(&self, path: &str) -> StorageResult<()> {
        match self {
            StorageProvider::Local(storage) => storage.delete(path).await,
            StorageProvider::S3(storage) => storage.delete(path).await,
        }
    }

    async fn delete_batch(&self, paths: &[String]) -> StorageResult<Vec<(String, StorageResult<()>)>> {
        match self {
            StorageProvider::Local(storage) => storage.delete_batch(paths).await,
            StorageProvider::S3(storage) => storage.delete_batch(paths).await,
        }
    }

    async fn copy(&self, from: &str, to: &str) -> StorageResult<super::StorageFileMetadata> {
        match self {
            StorageProvider::Local(storage) => storage.copy(from, to).await,
            StorageProvider::S3(storage) => storage.copy(from, to).await,
        }
    }

    async fn move_file(&self, from: &str, to: &str) -> StorageResult<super::StorageFileMetadata> {
        match self {
            StorageProvider::Local(storage) => storage.move_file(from, to).await,
            StorageProvider::S3(storage) => storage.move_file(from, to).await,
        }
    }

    async fn list(&self, prefix: &str, limit: Option<usize>) -> StorageResult<Vec<String>> {
        match self {
            StorageProvider::Local(storage) => storage.list(prefix, limit).await,
            StorageProvider::S3(storage) => storage.list(prefix, limit).await,
        }
    }

    async fn generate_presigned_url(
        &self,
        path: &str,
        options: super::PreSignedUrlOptions,
    ) -> StorageResult<String> {
        match self {
            StorageProvider::Local(storage) => storage.generate_presigned_url(path, options).await,
            StorageProvider::S3(storage) => storage.generate_presigned_url(path, options).await,
        }
    }

    async fn start_multipart_upload(
        &self,
        path: &str,
        options: super::UploadOptions,
    ) -> StorageResult<super::MultipartUpload> {
        match self {
            StorageProvider::Local(storage) => storage.start_multipart_upload(path, options).await,
            StorageProvider::S3(storage) => storage.start_multipart_upload(path, options).await,
        }
    }

    async fn upload_part(
        &self,
        upload: &super::MultipartUpload,
        part_number: u32,
        data: bytes::Bytes,
    ) -> StorageResult<super::UploadPart> {
        match self {
            StorageProvider::Local(storage) => storage.upload_part(upload, part_number, data).await,
            StorageProvider::S3(storage) => storage.upload_part(upload, part_number, data).await,
        }
    }

    async fn complete_multipart_upload(
        &self,
        upload: &super::MultipartUpload,
        parts: Vec<super::UploadPart>,
    ) -> StorageResult<super::StorageFileMetadata> {
        match self {
            StorageProvider::Local(storage) => storage.complete_multipart_upload(upload, parts).await,
            StorageProvider::S3(storage) => storage.complete_multipart_upload(upload, parts).await,
        }
    }

    async fn abort_multipart_upload(&self, upload: &super::MultipartUpload) -> StorageResult<()> {
        match self {
            StorageProvider::Local(storage) => storage.abort_multipart_upload(upload).await,
            StorageProvider::S3(storage) => storage.abort_multipart_upload(upload).await,
        }
    }

    async fn get_usage_stats(&self) -> StorageResult<super::StorageUsageStats> {
        match self {
            StorageProvider::Local(storage) => storage.get_usage_stats().await,
            StorageProvider::S3(storage) => storage.get_usage_stats().await,
        }
    }

    async fn health_check(&self) -> StorageResult<super::StorageHealthStatus> {
        match self {
            StorageProvider::Local(storage) => storage.health_check().await,
            StorageProvider::S3(storage) => storage.health_check().await,
        }
    }
}

/// Storage provider factory for creating providers based on configuration
pub struct StorageProviderFactory;

impl StorageProviderFactory {
    /// Create a storage provider from configuration
    pub async fn create_from_config(config: &StorageConfig) -> StorageResult<StorageProvider> {
        StorageProvider::from_config(config).await
    }

    /// Create a local storage provider
    pub async fn create_local(root_path: &str) -> StorageResult<StorageProvider> {
        StorageProvider::local(root_path).await
    }

    /// Create a local storage provider with options
    pub async fn create_local_with_options(
        config: &LocalStorageConfig,
    ) -> StorageResult<StorageProvider> {
        StorageProvider::local_with_options(
            &config.root_path,
            config.create_dirs,
            config.file_permissions,
            config.dir_permissions,
        ).await
    }

    /// Create an S3 storage provider
    pub async fn create_s3(config: &S3StorageConfig) -> StorageResult<StorageProvider> {
        StorageProvider::s3(config).await
    }

    /// Get all supported storage provider types
    pub fn supported_providers() -> Vec<StorageProviderType> {
        vec![
            StorageProviderType::Local,
            StorageProviderType::S3,
        ]
    }

    /// Check if a storage provider type is supported
    pub fn is_supported(provider_type: &StorageProviderType) -> bool {
        matches!(
            provider_type,
            StorageProviderType::Local | StorageProviderType::S3
        )
    }

    /// Get a description of a storage provider type
    pub fn get_provider_description(provider_type: &StorageProviderType) -> &'static str {
        match provider_type {
            StorageProviderType::Local => "Local filesystem storage with file system operations",
            StorageProviderType::S3 => "Amazon S3 compatible storage with cloud features",
            StorageProviderType::Gcs => "Google Cloud Storage (not yet implemented)",
            StorageProviderType::Azure => "Azure Blob Storage (not yet implemented)",
        }
    }

    /// Get the capabilities of a storage provider type
    pub fn get_provider_capabilities(provider_type: &StorageProviderType) -> StorageCapabilities {
        match provider_type {
            StorageProviderType::Local => StorageCapabilities {
                supports_presigned_urls: false,
                supports_multipart_upload: false,
                supports_versioning: false,
                supports_metadata: true,
                supports_encryption: false,
                supports_batch_operations: true,
                max_file_size: Some(5 * 1024 * 1024 * 1024 * 1024), // 5TB (filesystem limit)
                max_batch_size: Some(1000),
            },
            StorageProviderType::S3 => StorageCapabilities {
                supports_presigned_urls: true,
                supports_multipart_upload: true,
                supports_versioning: true,
                supports_metadata: true,
                supports_encryption: true,
                supports_batch_operations: true,
                max_file_size: Some(5 * 1024 * 1024 * 1024 * 1024), // 5TB
                max_batch_size: Some(1000),
            },
            _ => StorageCapabilities::default(),
        }
    }
}

/// Storage provider capabilities
#[derive(Debug, Clone)]
pub struct StorageCapabilities {
    /// Whether the provider supports pre-signed URLs
    pub supports_presigned_urls: bool,
    /// Whether the provider supports multipart uploads
    pub supports_multipart_upload: bool,
    /// Whether the provider supports file versioning
    pub supports_versioning: bool,
    /// Whether the provider supports custom metadata
    pub supports_metadata: bool,
    /// Whether the provider supports server-side encryption
    pub supports_encryption: bool,
    /// Whether the provider supports batch operations
    pub supports_batch_operations: bool,
    /// Maximum file size supported (in bytes)
    pub max_file_size: Option<u64>,
    /// Maximum batch operation size
    pub max_batch_size: Option<usize>,
}

impl Default for StorageCapabilities {
    fn default() -> Self {
        Self {
            supports_presigned_urls: false,
            supports_multipart_upload: false,
            supports_versioning: false,
            supports_metadata: false,
            supports_encryption: false,
            supports_batch_operations: false,
            max_file_size: None,
            max_batch_size: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_create_local_storage() {
        let temp_dir = TempDir::new().unwrap();
        let provider = StorageProvider::local(temp_dir.path().to_str().unwrap())
            .await
            .unwrap();

        assert!(provider.is_local());
        assert!(!provider.is_s3());
        assert_eq!(provider.provider_type(), StorageProviderType::Local);
    }

    #[test]
    fn test_storage_capabilities() {
        let local_caps = StorageProviderFactory::get_provider_capabilities(&StorageProviderType::Local);
        assert!(!local_caps.supports_presigned_urls);
        assert!(local_caps.supports_metadata);

        let s3_caps = StorageProviderFactory::get_provider_capabilities(&StorageProviderType::S3);
        assert!(s3_caps.supports_presigned_urls);
        assert!(s3_caps.supports_multipart_upload);
        assert!(s3_caps.supports_encryption);
    }

    #[test]
    fn test_supported_providers() {
        let providers = StorageProviderFactory::supported_providers();
        assert!(providers.contains(&StorageProviderType::Local));
        assert!(providers.contains(&StorageProviderType::S3));

        assert!(StorageProviderFactory::is_supported(&StorageProviderType::Local));
        assert!(StorageProviderFactory::is_supported(&StorageProviderType::S3));
        assert!(!StorageProviderFactory::is_supported(&StorageProviderType::Gcs));
    }

    #[test]
    fn test_provider_descriptions() {
        let local_desc = StorageProviderFactory::get_provider_description(&StorageProviderType::Local);
        assert!(local_desc.contains("filesystem"));

        let s3_desc = StorageProviderFactory::get_provider_description(&StorageProviderType::S3);
        assert!(s3_desc.contains("S3"));
    }
}
