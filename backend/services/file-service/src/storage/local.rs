//! ADX CORE - Local Filesystem Storage Provider
//!
//! This module implements the storage provider trait for local filesystem storage.
//! It provides file operations on the local filesystem with proper error handling,
//! security checks, and metadata management.

use super::{
    DownloadOptions, MultipartUpload, PreSignedUrlOptions, StorageError, StorageFileMetadata,
    StorageHealthStatus, StorageProviderTrait, StorageResult, StorageUsageStats, UploadOptions,
    UploadPart,
};
use async_trait::async_trait;
use bytes::Bytes;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tokio::fs;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tracing::{debug, error, info, warn};

/// Local filesystem storage provider
#[derive(Debug, Clone)]
pub struct LocalStorage {
    /// Root directory for file storage
    root_path: PathBuf,
    /// Whether to create directories automatically
    create_dirs: bool,
    /// File permissions (Unix only)
    file_permissions: Option<u32>,
    /// Directory permissions (Unix only)
    dir_permissions: Option<u32>,
}

impl LocalStorage {
    /// Create a new local storage provider
    pub async fn new(root_path: &str) -> StorageResult<Self> {
        Self::new_with_options(root_path, true, Some(0o644), Some(0o755)).await
    }

    /// Create a new local storage provider with custom options
    pub async fn new_with_options(
        root_path: &str,
        create_dirs: bool,
        file_permissions: Option<u32>,
        dir_permissions: Option<u32>,
    ) -> StorageResult<Self> {
        let root_path = PathBuf::from(root_path);

        // Create root directory if it doesn't exist and create_dirs is true
        if create_dirs && !root_path.exists() {
            fs::create_dir_all(&root_path).await.map_err(|e| {
                error!("Failed to create root directory {:?}: {}", root_path, e);
                StorageError::Configuration {
                    message: format!("Failed to create root directory: {}", e),
                }
            })?;

            info!("Created local storage root directory: {:?}", root_path);

            // Set directory permissions on Unix systems
            #[cfg(unix)]
            if let Some(perms) = dir_permissions {
                use std::os::unix::fs::PermissionsExt;
                let permissions = std::fs::Permissions::from_mode(perms);
                std::fs::set_permissions(&root_path, permissions).map_err(|e| {
                    warn!("Failed to set directory permissions: {}", e);
                    StorageError::Configuration {
                        message: format!("Failed to set directory permissions: {}", e),
                    }
                })?;
            }
        }

        // Verify root directory exists and is accessible
        if !root_path.exists() {
            return Err(StorageError::Configuration {
                message: format!("Root directory does not exist: {:?}", root_path),
            });
        }

        if !root_path.is_dir() {
            return Err(StorageError::Configuration {
                message: format!("Root path is not a directory: {:?}", root_path),
            });
        }

        // Test write access
        let test_file = root_path.join(".write_test");
        match fs::write(&test_file, b"test").await {
            Ok(_) => {
                let _ = fs::remove_file(&test_file).await;
            }
            Err(e) => {
                return Err(StorageError::Configuration {
                    message: format!("No write access to root directory: {}", e),
                });
            }
        }

        Ok(Self {
            root_path,
            create_dirs,
            file_permissions,
            dir_permissions,
        })
    }

    /// Get the full filesystem path for a storage path
    fn get_full_path(&self, path: &str) -> StorageResult<PathBuf> {
        // Validate the path
        super::utils::validate_storage_path(path)?;

        let full_path = self.root_path.join(path);

        // Ensure the path is within the root directory (prevent directory traversal)
        if let Ok(canonical_root) = self.root_path.canonicalize() {
            if let Ok(canonical_path) = full_path.canonicalize() {
                if !canonical_path.starts_with(canonical_root) {
                    return Err(StorageError::InvalidPath {
                        path: path.to_string(),
                    });
                }
            }
        }

        Ok(full_path)
    }

    /// Ensure the parent directory exists
    async fn ensure_parent_dir(&self, file_path: &Path) -> StorageResult<()> {
        if let Some(parent) = file_path.parent() {
            if !parent.exists() {
                if self.create_dirs {
                    fs::create_dir_all(parent).await.map_err(|e| {
                        error!("Failed to create parent directory {:?}: {}", parent, e);
                        StorageError::Io { source: e }
                    })?;

                    // Set directory permissions on Unix systems
                    #[cfg(unix)]
                    if let Some(perms) = self.dir_permissions {
                        use std::os::unix::fs::PermissionsExt;
                        let permissions = std::fs::Permissions::from_mode(perms);
                        std::fs::set_permissions(parent, permissions).map_err(|e| {
                            warn!("Failed to set directory permissions: {}", e);
                            StorageError::Io { source: e }
                        })?;
                    }
                } else {
                    return Err(StorageError::InvalidPath {
                        path: file_path.display().to_string(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Set file permissions after creation
    async fn set_file_permissions(&self, file_path: &Path) -> StorageResult<()> {
        #[cfg(unix)]
        if let Some(perms) = self.file_permissions {
            use std::os::unix::fs::PermissionsExt;
            let permissions = std::fs::Permissions::from_mode(perms);
            fs::set_permissions(file_path, permissions)
                .await
                .map_err(|e| {
                    warn!("Failed to set file permissions: {}", e);
                    StorageError::Io { source: e }
                })?;
        }
        Ok(())
    }

    /// Get file metadata from filesystem
    async fn get_file_metadata(&self, file_path: &Path) -> StorageResult<StorageFileMetadata> {
        let metadata = fs::metadata(file_path).await.map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => StorageError::FileNotFound {
                path: file_path.display().to_string(),
            },
            _ => StorageError::Io { source: e },
        })?;

        let last_modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|duration| {
                chrono::DateTime::from_timestamp(duration.as_secs() as i64, 0)
                    .unwrap_or_default()
                    .and_utc()
            });

        let content_type = file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| super::utils::get_mime_type(&format!("file.{}", ext)));

        Ok(StorageFileMetadata {
            size: metadata.len(),
            content_type,
            last_modified,
            etag: None, // Local filesystem doesn't have ETags
            metadata: HashMap::new(),
        })
    }

    /// Calculate directory size recursively
    async fn calculate_directory_size(&self, dir: &Path) -> u64 {
        let mut total_size = 0;

        if let Ok(mut entries) = fs::read_dir(dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                if let Ok(metadata) = entry.metadata().await {
                    if metadata.is_file() {
                        total_size += metadata.len();
                    } else if metadata.is_dir() {
                        total_size += self.calculate_directory_size(&entry.path()).await;
                    }
                }
            }
        }

        total_size
    }

    /// Count files recursively
    async fn count_files(&self, dir: &Path) -> u64 {
        let mut file_count = 0;

        if let Ok(mut entries) = fs::read_dir(dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                if let Ok(metadata) = entry.metadata().await {
                    if metadata.is_file() {
                        file_count += 1;
                    } else if metadata.is_dir() {
                        file_count += self.count_files(&entry.path()).await;
                    }
                }
            }
        }

        file_count
    }
}

#[async_trait]
impl StorageProviderTrait for LocalStorage {
    async fn upload<R>(
        &self,
        path: &str,
        mut reader: R,
        _options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata>
    where
        R: AsyncRead + Send + Unpin + 'static,
    {
        debug!("Uploading file to local storage: {}", path);

        let file_path = self.get_full_path(path)?;

        // Ensure parent directory exists
        self.ensure_parent_dir(&file_path).await?;

        // Check if file already exists
        if file_path.exists() {
            return Err(StorageError::FileExists {
                path: path.to_string(),
            });
        }

        // Create and write to file
        let mut file = fs::File::create(&file_path).await.map_err(|e| {
            error!("Failed to create file {:?}: {}", file_path, e);
            StorageError::Io { source: e }
        })?;

        let mut buffer = [0u8; 8192];
        let mut total_bytes = 0u64;

        loop {
            let bytes_read = reader.read(&mut buffer).await.map_err(|e| {
                error!("Failed to read from source: {}", e);
                StorageError::Io { source: e }
            })?;

            if bytes_read == 0 {
                break;
            }

            file.write_all(&buffer[..bytes_read]).await.map_err(|e| {
                error!("Failed to write to file: {}", e);
                StorageError::Io { source: e }
            })?;

            total_bytes += bytes_read as u64;
        }

        file.flush().await.map_err(|e| {
            error!("Failed to flush file: {}", e);
            StorageError::Io { source: e }
        })?;

        // Set file permissions
        self.set_file_permissions(&file_path).await?;

        // Get metadata
        let metadata = self.get_file_metadata(&file_path).await?;

        info!("Successfully uploaded file: {} ({} bytes)", path, total_bytes);
        Ok(metadata)
    }

    async fn upload_bytes(
        &self,
        path: &str,
        data: Bytes,
        _options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata> {
        debug!("Uploading bytes to local storage: {} ({} bytes)", path, data.len());

        let file_path = self.get_full_path(path)?;

        // Ensure parent directory exists
        self.ensure_parent_dir(&file_path).await?;

        // Check if file already exists
        if file_path.exists() {
            return Err(StorageError::FileExists {
                path: path.to_string(),
            });
        }

        // Write data to file
        fs::write(&file_path, &data).await.map_err(|e| {
            error!("Failed to write file {:?}: {}", file_path, e);
            StorageError::Io { source: e }
        })?;

        // Set file permissions
        self.set_file_permissions(&file_path).await?;

        // Get metadata
        let metadata = self.get_file_metadata(&file_path).await?;

        info!("Successfully uploaded bytes: {} ({} bytes)", path, data.len());
        Ok(metadata)
    }

    async fn download(&self, path: &str, options: DownloadOptions) -> StorageResult<Bytes> {
        debug!("Downloading file from local storage: {}", path);

        let file_path = self.get_full_path(path)?;

        if !file_path.exists() {
            return Err(StorageError::FileNotFound {
                path: path.to_string(),
            });
        }

        let mut file = fs::File::open(&file_path).await.map_err(|e| {
            error!("Failed to open file {:?}: {}", file_path, e);
            match e.kind() {
                std::io::ErrorKind::NotFound => StorageError::FileNotFound {
                    path: path.to_string(),
                },
                std::io::ErrorKind::PermissionDenied => StorageError::AccessDenied {
                    path: path.to_string(),
                },
                _ => StorageError::Io { source: e },
            }
        })?;

        let file_size = file.metadata().await.map_err(StorageError::from)?.len();

        // Handle range requests
        let (start, end) = if let Some((range_start, range_end)) = options.range {
            let start = range_start;
            let end = range_end.unwrap_or(file_size - 1).min(file_size - 1);

            if start > end || start >= file_size {
                return Err(StorageError::InvalidPath {
                    path: format!("Invalid range: {}-{}", start, end),
                });
            }

            // Seek to start position
            use tokio::io::AsyncSeekExt;
            file.seek(std::io::SeekFrom::Start(start))
                .await
                .map_err(StorageError::from)?;

            (start, end)
        } else {
            (0, file_size - 1)
        };

        let bytes_to_read = (end - start + 1) as usize;
        let mut buffer = vec![0u8; bytes_to_read];

        file.read_exact(&mut buffer).await.map_err(|e| {
            error!("Failed to read file: {}", e);
            StorageError::Io { source: e }
        })?;

        debug!("Successfully downloaded file: {} ({} bytes)", path, buffer.len());
        Ok(Bytes::from(buffer))
    }

    async fn download_to_writer<W>(
        &self,
        path: &str,
        mut writer: W,
        options: DownloadOptions,
    ) -> StorageResult<u64>
    where
        W: AsyncWrite + Send + Unpin + 'static,
    {
        debug!("Downloading file to writer from local storage: {}", path);

        let file_path = self.get_full_path(path)?;

        if !file_path.exists() {
            return Err(StorageError::FileNotFound {
                path: path.to_string(),
            });
        }

        let mut file = fs::File::open(&file_path).await.map_err(|e| {
            error!("Failed to open file {:?}: {}", file_path, e);
            StorageError::Io { source: e }
        })?;

        let file_size = file.metadata().await.map_err(StorageError::from)?.len();

        // Handle range requests
        let bytes_to_copy = if let Some((range_start, range_end)) = options.range {
            let start = range_start;
            let end = range_end.unwrap_or(file_size - 1).min(file_size - 1);

            if start > end || start >= file_size {
                return Err(StorageError::InvalidPath {
                    path: format!("Invalid range: {}-{}", start, end),
                });
            }

            // Seek to start position
            use tokio::io::AsyncSeekExt;
            file.seek(std::io::SeekFrom::Start(start))
                .await
                .map_err(StorageError::from)?;

            end - start + 1
        } else {
            file_size
        };

        // Copy data with a limited reader if needed
        let bytes_copied = if bytes_to_copy < file_size {
            let limited_reader = file.take(bytes_to_copy);
            tokio::io::copy(&mut limited_reader.into_inner(), &mut writer)
                .await
                .map_err(StorageError::from)?
        } else {
            tokio::io::copy(&mut file, &mut writer)
                .await
                .map_err(StorageError::from)?
        };

        writer.flush().await.map_err(StorageError::from)?;

        debug!("Successfully downloaded file to writer: {} ({} bytes)", path, bytes_copied);
        Ok(bytes_copied)
    }

    async fn get_metadata(&self, path: &str) -> StorageResult<StorageFileMetadata> {
        let file_path = self.get_full_path(path)?;
        self.get_file_metadata(&file_path).await
    }

    async fn exists(&self, path: &str) -> StorageResult<bool> {
        let file_path = self.get_full_path(path)?;
        Ok(file_path.exists())
    }

    async fn delete(&self, path: &str) -> StorageResult<()> {
        debug!("Deleting file from local storage: {}", path);

        let file_path = self.get_full_path(path)?;

        if !file_path.exists() {
            return Err(StorageError::FileNotFound {
                path: path.to_string(),
            });
        }

        fs::remove_file(&file_path).await.map_err(|e| {
            error!("Failed to delete file {:?}: {}", file_path, e);
            match e.kind() {
                std::io::ErrorKind::NotFound => StorageError::FileNotFound {
                    path: path.to_string(),
                },
                std::io::ErrorKind::PermissionDenied => StorageError::AccessDenied {
                    path: path.to_string(),
                },
                _ => StorageError::Io { source: e },
            }
        })?;

        info!("Successfully deleted file: {}", path);
        Ok(())
    }

    async fn delete_batch(&self, paths: &[String]) -> StorageResult<Vec<(String, StorageResult<()>)>> {
        debug!("Batch deleting {} files from local storage", paths.len());

        let mut results = Vec::with_capacity(paths.len());

        for path in paths {
            let result = self.delete(path).await;
            results.push((path.clone(), result));
        }

        Ok(results)
    }

    async fn copy(&self, from: &str, to: &str) -> StorageResult<StorageFileMetadata> {
        debug!("Copying file in local storage: {} -> {}", from, to);

        let from_path = self.get_full_path(from)?;
        let to_path = self.get_full_path(to)?;

        if !from_path.exists() {
            return Err(StorageError::FileNotFound {
                path: from.to_string(),
            });
        }

        if to_path.exists() {
            return Err(StorageError::FileExists {
                path: to.to_string(),
            });
        }

        // Ensure parent directory exists for destination
        self.ensure_parent_dir(&to_path).await?;

        // Copy the file
        fs::copy(&from_path, &to_path).await.map_err(|e| {
            error!("Failed to copy file {:?} -> {:?}: {}", from_path, to_path, e);
            StorageError::Io { source: e }
        })?;

        // Set file permissions
        self.set_file_permissions(&to_path).await?;

        // Get metadata
        let metadata = self.get_file_metadata(&to_path).await?;

        info!("Successfully copied file: {} -> {}", from, to);
        Ok(metadata)
    }

    async fn list(&self, prefix: &str, limit: Option<usize>) -> StorageResult<Vec<String>> {
        debug!("Listing files with prefix: {}", prefix);

        let prefix_path = if prefix.is_empty() {
            self.root_path.clone()
        } else {
            self.get_full_path(prefix)?
        };

        let mut files = Vec::new();
        let mut count = 0;

        fn collect_files(
            dir: &Path,
            root: &Path,
            files: &mut Vec<String>,
            count: &mut usize,
            limit: Option<usize>,
        ) -> std::io::Result<()> {
            if let Some(max) = limit {
                if *count >= max {
                    return Ok(());
                }
            }

            let mut entries = std::fs::read_dir(dir)?;
            while let Some(entry) = entries.next() {
                let entry = entry?;
                let path = entry.path();

                if path.is_file() {
                    if let Ok(relative_path) = path.strip_prefix(root) {
                        if let Some(path_str) = relative_path.to_str() {
                            files.push(path_str.replace('\\', "/"));
                            *count += 1;

                            if let Some(max) = limit {
                                if *count >= max {
                                    return Ok(());
                                }
                            }
                        }
                    }
                } else if path.is_dir() {
                    collect_files(&path, root, files, count, limit)?;
                }
            }

            Ok(())
        }

        if prefix_path.is_dir() {
            collect_files(&prefix_path, &self.root_path, &mut files, &mut count, limit)
                .map_err(StorageError::from)?;
        } else if prefix_path.is_file() {
            if let Ok(relative_path) = prefix_path.strip_prefix(&self.root_path) {
                if let Some(path_str) = relative_path.to_str() {
                    files.push(path_str.replace('\\', "/"));
                }
            }
        }

        debug!("Listed {} files with prefix: {}", files.len(), prefix);
        Ok(files)
    }

    async fn generate_presigned_url(
        &self,
        _path: &str,
        _options: PreSignedUrlOptions,
    ) -> StorageResult<String> {
        // Local filesystem doesn't support pre-signed URLs
        Err(StorageError::Internal {
            message: "Pre-signed URLs not supported for local storage".to_string(),
        })
    }

    async fn start_multipart_upload(
        &self,
        _path: &str,
        _options: UploadOptions,
    ) -> StorageResult<MultipartUpload> {
        // Local filesystem doesn't need multipart uploads for most cases
        Err(StorageError::Internal {
            message: "Multipart uploads not implemented for local storage".to_string(),
        })
    }

    async fn upload_part(
        &self,
        _upload: &MultipartUpload,
        _part_number: u32,
        _data: Bytes,
    ) -> StorageResult<UploadPart> {
        Err(StorageError::Internal {
            message: "Multipart uploads not implemented for local storage".to_string(),
        })
    }

    async fn complete_multipart_upload(
        &self,
        _upload: &MultipartUpload,
        _parts: Vec<UploadPart>,
    ) -> StorageResult<StorageFileMetadata> {
        Err(StorageError::Internal {
            message: "Multipart uploads not implemented for local storage".to_string(),
        })
    }

    async fn abort_multipart_upload(&self, _upload: &MultipartUpload) -> StorageResult<()> {
        Err(StorageError::Internal {
            message: "Multipart uploads not implemented for local storage".to_string(),
        })
    }

    async fn get_usage_stats(&self) -> StorageResult<StorageUsageStats> {
        debug!("Calculating storage usage statistics");

        let total_size = self.calculate_directory_size(&self.root_path).await;
        let file_count = self.count_files(&self.root_path).await;

        // Try to get available space
        let available_size = if let Ok(metadata) = fs::metadata(&self.root_path).await {
            // This is a simplified approach - in reality, you'd want to use platform-specific
            // APIs to get actual filesystem space information
            None
        } else {
            None
        };

        Ok(StorageUsageStats {
            file_count,
            total_size,
            available_size,
            quota: None,
        })
    }

    async fn health_check(&self) -> StorageResult<StorageHealthStatus> {
        let start = std::time::Instant::now();

        // Test basic operations
        let test_result = async {
            // Check if root directory is accessible
            if !self.root_path.exists() {
                return Err("Root directory does not exist".to_string());
            }

            // Test write access
            let test_file = self.root_path.join(".health_check");
            fs::write(&test_file, b"health_check")
                .await
                .map_err(|e| format!("Write test failed: {}", e))?;

            // Test read access
            fs::read(&test_file)
                .await
                .map_err(|e| format!("Read test failed: {}", e))?;

            // Clean up
            let _ = fs::remove_file(&test_file).await;

            Ok(())
        }
        .await;

        let response_time_ms = start.elapsed().as_millis() as u64;

        let (is_healthy, message) = match test_result {
            Ok(_) => (true, "Local storage is healthy".to_string()),
            Err(error) => (false, format!("Local storage health check failed: {}", error)),
        };

        let mut metrics = HashMap::new();
        metrics.insert("root_path".to_string(), self.root_path.display().to_string());
        metrics.insert("response_time_ms".to_string(), response_time_ms.to_string());

        Ok(StorageHealthStatus {
            is_healthy,
            message,
            response_time_ms,
            metrics,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use tokio::io::AsyncReadExt;

    async fn create_test_storage() -> (LocalStorage, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(temp_dir.path().to_str().unwrap())
            .await
            .unwrap();
        (storage, temp_dir)
    }

    #[tokio::test]
    async fn test_upload_and_download() {
        let (storage, _temp_dir) = create_test_storage().await;

        let test_data = Bytes::from("Hello, World!");
        let path = "test/file.txt";

        // Upload
        let metadata = storage
            .upload_bytes(path, test_data.clone(), UploadOptions::default())
            .await
            .unwrap();

        assert_eq!(metadata.size, test_data.len() as u64);

        // Download
        let downloaded = storage
            .download(path, DownloadOptions::default())
            .await
            .unwrap();

        assert_eq!(downloaded, test_data);
    }

    #[tokio::test]
    async fn test_file_operations() {
        let (storage, _temp_dir) = create_test_storage().await;

        let test_data = Bytes::from("Test data");
        let path = "operations/test.txt";

        // Upload
        storage
            .upload_bytes(path, test_data, UploadOptions::default())
            .await
            .unwrap();

        // Check exists
        assert!(storage.exists(path).await.unwrap());

        // Get metadata
        let metadata = storage.get_metadata(path).await.unwrap();
        assert_eq!(metadata.size, 9);

        // Copy
        let copy_path = "operations/test_copy.txt";
        storage.copy(path, copy_path).await.unwrap();
        assert!(storage.exists(copy_path).await.unwrap());

        // Delete
        storage.delete(path).await.unwrap();
        assert!(!storage.exists(path).await.unwrap());

        // Original copy should still exist
        assert!(storage.exists(copy_path).await.unwrap());
    }

    #[tokio::test]
    async fn test_list_files() {
        let (storage, _temp_dir) = create_test_storage().await;

        // Upload test files
        for i in 0..5 {
            let path = format!("list_test/file_{}.txt", i);
            let data = Bytes::from(format!("File {}", i));
            storage
                .upload_bytes(&path, data, UploadOptions::default())
                .await
                .unwrap();
        }

        // List all files
        let files = storage.list("list_test/", None).await.unwrap();
        assert_eq!(files.len(), 5);

        // List with limit
        let files = storage.list("list_test/", Some(3)).await.unwrap();
        assert_eq!(files.len(), 3);
    }

    #[tokio::test]
    async fn test_range_download() {
        let (storage, _temp_dir) = create_test_storage().await;

        let test_data = Bytes::from("0123456789");
        let path = "range_test.txt";

        // Upload
        storage
            .upload_bytes(path, test_data, UploadOptions::default())
            .await
            .unwrap();

        // Download range
        let options = DownloadOptions {
            range: Some((2, Some(5))),
            ..Default::default()
        };

        let partial_data = storage.download(path, options).await.unwrap();
        assert_eq!(partial_data, Bytes::from("2345"));
    }

    #[tokio::test]
    async fn test_health_check() {
        let (storage, _temp_dir) = create_test_storage().await;

        let health = storage.health_check().await.unwrap();
        assert!(health.is_healthy);
        assert!(health.response_time_ms < 1000); // Should be very fast for local storage
    }

    #[tokio::test]
    async fn test_usage_stats() {
        let (storage, _temp_dir) = create_test_storage().await;

        // Upload some test files
        for i in 0..3 {
            let path = format!("stats_test/file_{}.txt", i);
            let data = Bytes::from(vec![0u8; 100]); // 100 bytes each
            storage
                .upload_bytes(&path, data, UploadOptions::default())
                .await
                .unwrap();
        }

        let stats = storage.get_usage_stats().await.unwrap();
        assert_eq!(stats.file_count, 3);
        assert_eq!(stats.total_size, 300);
    }
}
