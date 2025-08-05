//! ADX CORE - S3 Storage Provider
//!
//! This module implements the storage provider trait for Amazon S3 and S3-compatible
//! storage services. It provides comprehensive file operations with proper error handling,
//! multipart upload support, and pre-signed URL generation.

use super::{
    DownloadOptions, MultipartUpload, PreSignedUrlMethod, PreSignedUrlOptions, StorageError,
    StorageFileMetadata, StorageHealthStatus, StorageProviderTrait, StorageResult,
    StorageUsageStats, UploadOptions, UploadPart,
};
use async_trait::async_trait;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::{
    config::Builder as S3ConfigBuilder,
    error::SdkError,
    operation::{
        complete_multipart_upload::CompleteMultipartUploadError,
        create_multipart_upload::CreateMultipartUploadError,
        delete_object::DeleteObjectError,
        get_object::GetObjectError,
        head_object::HeadObjectError,
        put_object::PutObjectError,
        upload_part::UploadPartError,
    },
    primitives::ByteStream,
    types::{
        CompletedMultipartUpload, CompletedPart, Delete, ObjectIdentifier, ServerSideEncryption,
    },
    Client as S3Client,
};
use aws_types::credentials::{Credentials, SharedCredentialsProvider};
use bytes::Bytes;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tracing::{debug, error, info, warn};

/// S3 storage configuration
#[derive(Debug, Clone)]
pub struct S3Config {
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
    /// Server-side encryption configuration
    pub encryption: S3EncryptionConfig,
    /// Multipart upload configuration
    pub multipart: S3MultipartConfig,
}

/// S3 encryption configuration
#[derive(Debug, Clone)]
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
#[derive(Debug, Clone)]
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

/// S3 storage provider
#[derive(Debug, Clone)]
pub struct S3Storage {
    /// S3 client
    client: S3Client,
    /// S3 configuration
    config: S3Config,
}

impl S3Storage {
    /// Create a new S3 storage provider
    pub async fn new(config: &crate::config::S3StorageConfig) -> StorageResult<Self> {
        let aws_config = Self::build_aws_config(config).await?;
        let client = S3Client::new(&aws_config);

        let s3_config = S3Config {
            bucket: config.bucket.clone(),
            region: config.region.clone(),
            access_key_id: config.access_key_id.clone(),
            secret_access_key: config.secret_access_key.clone(),
            endpoint_url: config.endpoint_url.clone(),
            prefix: config.prefix.clone(),
            encryption: S3EncryptionConfig {
                enabled: config.encryption.enabled,
                algorithm: config.encryption.algorithm.clone(),
                kms_key_id: config.encryption.kms_key_id.clone(),
            },
            multipart: S3MultipartConfig {
                part_size: config.multipart.part_size,
                max_concurrent_parts: config.multipart.max_concurrent_parts,
                threshold: config.multipart.threshold,
            },
        };

        let storage = Self {
            client,
            config: s3_config,
        };

        // Test connection
        storage.test_connection().await?;

        Ok(storage)
    }

    /// Build AWS configuration
    async fn build_aws_config(
        config: &crate::config::S3StorageConfig,
    ) -> StorageResult<aws_config::SdkConfig> {
        let mut builder = aws_config::defaults(BehaviorVersion::latest())
            .region(Region::new(config.region.clone()));

        // Set custom endpoint if provided (for S3-compatible services)
        if let Some(endpoint_url) = &config.endpoint_url {
            builder = builder.endpoint_url(endpoint_url);
        }

        // Set credentials if provided
        if let (Some(access_key), Some(secret_key)) =
            (&config.access_key_id, &config.secret_access_key)
        {
            let credentials = Credentials::new(
                access_key,
                secret_key,
                None, // session_token
                None, // expiry
                "adx-file-service",
            );
            builder = builder.credentials_provider(SharedCredentialsProvider::new(credentials));
        }

        Ok(builder.load().await)
    }

    /// Test S3 connection
    async fn test_connection(&self) -> StorageResult<()> {
        debug!("Testing S3 connection to bucket: {}", self.config.bucket);

        self.client
            .head_bucket()
            .bucket(&self.config.bucket)
            .send()
            .await
            .map_err(|e| {
                error!("Failed to connect to S3 bucket {}: {}", self.config.bucket, e);
                StorageError::Configuration {
                    message: format!("S3 connection test failed: {}", e),
                }
            })?;

        info!("Successfully connected to S3 bucket: {}", self.config.bucket);
        Ok(())
    }

    /// Get the full S3 key for a storage path
    fn get_s3_key(&self, path: &str) -> String {
        if self.config.prefix.is_empty() {
            path.to_string()
        } else {
            format!("{}{}", self.config.prefix, path)
        }
    }

    /// Convert S3 error to storage error
    fn convert_s3_error(error: &dyn std::error::Error) -> StorageError {
        let error_str = error.to_string().to_lowercase();

        if error_str.contains("nosuchkey") || error_str.contains("not found") {
            StorageError::FileNotFound {
                path: "unknown".to_string(), // S3 errors don't always include the key
            }
        } else if error_str.contains("access") || error_str.contains("forbidden") {
            StorageError::AccessDenied {
                path: "unknown".to_string(),
            }
        } else if error_str.contains("quota") || error_str.contains("limit") {
            StorageError::QuotaExceeded
        } else {
            StorageError::Internal {
                message: error.to_string(),
            }
        }
    }

    /// Get server-side encryption settings
    fn get_encryption_settings(&self) -> Option<ServerSideEncryption> {
        if !self.config.encryption.enabled {
            return None;
        }

        match self.config.encryption.algorithm.as_str() {
            "AES256" => Some(ServerSideEncryption::Aes256),
            "aws:kms" => Some(ServerSideEncryption::AwsKms),
            _ => None,
        }
    }

    /// Calculate multipart upload parts
    fn calculate_parts(&self, total_size: usize) -> Vec<(usize, usize)> {
        let part_size = self.config.multipart.part_size;
        let mut parts = Vec::new();
        let mut offset = 0;

        while offset < total_size {
            let size = std::cmp::min(part_size, total_size - offset);
            parts.push((offset, size));
            offset += size;
        }

        parts
    }
}

#[async_trait]
impl StorageProviderTrait for S3Storage {
    async fn upload<R>(
        &self,
        path: &str,
        reader: R,
        options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata>
    where
        R: AsyncRead + Send + Unpin + 'static,
    {
        debug!("Uploading file to S3: {}", path);

        let key = self.get_s3_key(path);
        let body = ByteStream::from_async_read(reader, Some(1024 * 1024)); // 1MB buffer

        let mut put_request = self
            .client
            .put_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .body(body);

        // Set content type
        if let Some(content_type) = options.content_type {
            put_request = put_request.content_type(content_type);
        }

        // Set server-side encryption
        if let Some(encryption) = self.get_encryption_settings() {
            put_request = put_request.server_side_encryption(encryption);

            if let Some(kms_key_id) = &self.config.encryption.kms_key_id {
                put_request = put_request.ssekms_key_id(kms_key_id);
            }
        }

        // Set metadata
        for (key, value) in options.metadata {
            put_request = put_request.metadata(key, value);
        }

        // Set cache control
        if let Some(cache_control) = options.cache_control {
            put_request = put_request.cache_control(cache_control);
        }

        // Set content encoding
        if let Some(content_encoding) = options.content_encoding {
            put_request = put_request.content_encoding(content_encoding);
        }

        let result = put_request.send().await.map_err(|e| match e {
            SdkError::ServiceError(ref service_error) => match service_error.err() {
                PutObjectError::NoSuchBucket(_) => StorageError::Configuration {
                    message: format!("S3 bucket not found: {}", self.config.bucket),
                },
                _ => Self::convert_s3_error(service_error.err()),
            },
            _ => StorageError::Network {
                message: e.to_string(),
            },
        })?;

        // Get metadata
        let metadata = self.get_metadata(path).await?;

        info!("Successfully uploaded file to S3: {} (ETag: {:?})", path, result.e_tag());
        Ok(metadata)
    }

    async fn upload_bytes(
        &self,
        path: &str,
        data: Bytes,
        options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata> {
        debug!("Uploading bytes to S3: {} ({} bytes)", path, data.len());

        // Use multipart upload for large files
        if data.len() >= self.config.multipart.threshold {
            return self.upload_large_bytes(path, data, options).await;
        }

        let key = self.get_s3_key(path);
        let body = ByteStream::from(data);

        let mut put_request = self
            .client
            .put_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .body(body);

        // Set content type
        if let Some(content_type) = options.content_type {
            put_request = put_request.content_type(content_type);
        }

        // Set server-side encryption
        if let Some(encryption) = self.get_encryption_settings() {
            put_request = put_request.server_side_encryption(encryption);

            if let Some(kms_key_id) = &self.config.encryption.kms_key_id {
                put_request = put_request.ssekms_key_id(kms_key_id);
            }
        }

        // Set metadata
        for (key, value) in options.metadata {
            put_request = put_request.metadata(key, value);
        }

        let result = put_request.send().await.map_err(|e| match e {
            SdkError::ServiceError(ref service_error) => match service_error.err() {
                PutObjectError::NoSuchBucket(_) => StorageError::Configuration {
                    message: format!("S3 bucket not found: {}", self.config.bucket),
                },
                _ => Self::convert_s3_error(service_error.err()),
            },
            _ => StorageError::Network {
                message: e.to_string(),
            },
        })?;

        // Get metadata
        let metadata = self.get_metadata(path).await?;

        info!("Successfully uploaded bytes to S3: {} (ETag: {:?})", path, result.e_tag());
        Ok(metadata)
    }

    async fn download(&self, path: &str, options: DownloadOptions) -> StorageResult<Bytes> {
        debug!("Downloading file from S3: {}", path);

        let key = self.get_s3_key(path);

        let mut get_request = self
            .client
            .get_object()
            .bucket(&self.config.bucket)
            .key(&key);

        // Set range if specified
        if let Some((start, end)) = options.range {
            let range_header = if let Some(end) = end {
                format!("bytes={}-{}", start, end)
            } else {
                format!("bytes={}-", start)
            };
            get_request = get_request.range(range_header);
        }

        // Set conditional headers
        if let Some(if_modified_since) = options.if_modified_since {
            get_request = get_request.if_modified_since(
                aws_smithy_types::DateTime::from_system_time(
                    SystemTime::UNIX_EPOCH + Duration::from_secs(if_modified_since.timestamp() as u64),
                ).unwrap()
            );
        }

        if let Some(if_none_match) = options.if_none_match {
            get_request = get_request.if_none_match(if_none_match);
        }

        let result = get_request.send().await.map_err(|e| match e {
            SdkError::ServiceError(ref service_error) => match service_error.err() {
                GetObjectError::NoSuchKey(_) => StorageError::FileNotFound {
                    path: path.to_string(),
                },
                _ => Self::convert_s3_error(service_error.err()),
            },
            _ => StorageError::Network {
                message: e.to_string(),
            },
        })?;

        let body_bytes = result.body.collect().await.map_err(|e| {
            error!("Failed to read S3 object body: {}", e);
            StorageError::Network {
                message: e.to_string(),
            }
        })?;

        let data = body_bytes.into_bytes();
        debug!("Successfully downloaded file from S3: {} ({} bytes)", path, data.len());
        Ok(data)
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
        debug!("Downloading file from S3 to writer: {}", path);

        let data = self.download(path, options).await?;
        let bytes_written = data.len() as u64;

        writer.write_all(&data).await.map_err(|e| {
            error!("Failed to write to output stream: {}", e);
            StorageError::Io { source: e }
        })?;

        writer.flush().await.map_err(|e| {
            error!("Failed to flush output stream: {}", e);
            StorageError::Io { source: e }
        })?;

        debug!("Successfully downloaded file to writer: {} ({} bytes)", path, bytes_written);
        Ok(bytes_written)
    }

    async fn get_metadata(&self, path: &str) -> StorageResult<StorageFileMetadata> {
        let key = self.get_s3_key(path);

        let result = self
            .client
            .head_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .send()
            .await
            .map_err(|e| match e {
                SdkError::ServiceError(ref service_error) => match service_error.err() {
                    HeadObjectError::NotFound(_) => StorageError::FileNotFound {
                        path: path.to_string(),
                    },
                    _ => Self::convert_s3_error(service_error.err()),
                },
                _ => StorageError::Network {
                    message: e.to_string(),
                },
            })?;

        let size = result.content_length().unwrap_or(0) as u64;
        let content_type = result.content_type().map(|s| s.to_string());
        let last_modified = result
            .last_modified()
            .and_then(|dt| dt.to_chrono_utc().ok());
        let etag = result.e_tag().map(|s| s.to_string());

        let metadata = result
            .metadata()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect::<HashMap<String, String>>()
            })
            .unwrap_or_default();

        Ok(StorageFileMetadata {
            size,
            content_type,
            last_modified,
            etag,
            metadata,
        })
    }

    async fn exists(&self, path: &str) -> StorageResult<bool> {
        match self.get_metadata(path).await {
            Ok(_) => Ok(true),
            Err(StorageError::FileNotFound { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    async fn delete(&self, path: &str) -> StorageResult<()> {
        debug!("Deleting file from S3: {}", path);

        let key = self.get_s3_key(path);

        self.client
            .delete_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .send()
            .await
            .map_err(|e| match e {
                SdkError::ServiceError(ref service_error) => match service_error.err() {
                    DeleteObjectError::NoSuchKey(_) => StorageError::FileNotFound {
                        path: path.to_string(),
                    },
                    _ => Self::convert_s3_error(service_error.err()),
                },
                _ => StorageError::Network {
                    message: e.to_string(),
                },
            })?;

        info!("Successfully deleted file from S3: {}", path);
        Ok(())
    }

    async fn delete_batch(&self, paths: &[String]) -> StorageResult<Vec<(String, StorageResult<()>)>> {
        debug!("Batch deleting {} files from S3", paths.len());

        if paths.is_empty() {
            return Ok(Vec::new());
        }

        // S3 allows up to 1000 objects per delete request
        const MAX_BATCH_SIZE: usize = 1000;
        let mut results = Vec::with_capacity(paths.len());

        for chunk in paths.chunks(MAX_BATCH_SIZE) {
            let objects: Vec<ObjectIdentifier> = chunk
                .iter()
                .map(|path| {
                    ObjectIdentifier::builder()
                        .key(self.get_s3_key(path))
                        .build()
                        .unwrap()
                })
                .collect();

            let delete = Delete::builder().set_objects(Some(objects)).build().unwrap();

            let result = self
                .client
                .delete_objects()
                .bucket(&self.config.bucket)
                .delete(delete)
                .send()
                .await;

            match result {
                Ok(output) => {
                    // Process successful deletions
                    if let Some(deleted) = output.deleted() {
                        for deleted_obj in deleted {
                            if let Some(key) = deleted_obj.key() {
                                // Find the original path that corresponds to this key
                                let original_path = chunk
                                    .iter()
                                    .find(|path| self.get_s3_key(path) == key)
                                    .cloned()
                                    .unwrap_or_else(|| key.to_string());
                                results.push((original_path, Ok(())));
                            }
                        }
                    }

                    // Process errors
                    if let Some(errors) = output.errors() {
                        for error in errors {
                            if let Some(key) = error.key() {
                                let original_path = chunk
                                    .iter()
                                    .find(|path| self.get_s3_key(path) == key)
                                    .cloned()
                                    .unwrap_or_else(|| key.to_string());

                                let storage_error = if let Some(code) = error.code() {
                                    match code {
                                        "NoSuchKey" => StorageError::FileNotFound {
                                            path: original_path.clone(),
                                        },
                                        "AccessDenied" => StorageError::AccessDenied {
                                            path: original_path.clone(),
                                        },
                                        _ => StorageError::Internal {
                                            message: error.message().unwrap_or("Unknown error").to_string(),
                                        },
                                    }
                                } else {
                                    StorageError::Internal {
                                        message: "Unknown S3 delete error".to_string(),
                                    }
                                };

                                results.push((original_path, Err(storage_error)));
                            }
                        }
                    }
                }
                Err(e) => {
                    // If the entire batch fails, mark all files as failed
                    for path in chunk {
                        results.push((
                            path.clone(),
                            Err(StorageError::Network {
                                message: e.to_string(),
                            }),
                        ));
                    }
                }
            }
        }

        Ok(results)
    }

    async fn copy(&self, from: &str, to: &str) -> StorageResult<StorageFileMetadata> {
        debug!("Copying file in S3: {} -> {}", from, to);

        let from_key = self.get_s3_key(from);
        let to_key = self.get_s3_key(to);
        let copy_source = format!("{}/{}", self.config.bucket, from_key);

        let mut copy_request = self
            .client
            .copy_object()
            .bucket(&self.config.bucket)
            .key(&to_key)
            .copy_source(&copy_source);

        // Set server-side encryption
        if let Some(encryption) = self.get_encryption_settings() {
            copy_request = copy_request.server_side_encryption(encryption);

            if let Some(kms_key_id) = &self.config.encryption.kms_key_id {
                copy_request = copy_request.ssekms_key_id(kms_key_id);
            }
        }

        copy_request.send().await.map_err(|e| match e {
            SdkError::ServiceError(ref service_error) => {
                Self::convert_s3_error(service_error.err())
            }
            _ => StorageError::Network {
                message: e.to_string(),
            },
        })?;

        // Get metadata for the copied file
        let metadata = self.get_metadata(to).await?;

        info!("Successfully copied file in S3: {} -> {}", from, to);
        Ok(metadata)
    }

    async fn list(&self, prefix: &str, limit: Option<usize>) -> StorageResult<Vec<String>> {
        debug!("Listing files with prefix: {}", prefix);

        let s3_prefix = self.get_s3_key(prefix);
        let mut request = self
            .client
            .list_objects_v2()
            .bucket(&self.config.bucket)
            .prefix(&s3_prefix);

        if let Some(limit) = limit {
            request = request.max_keys(limit as i32);
        }

        let result = request.send().await.map_err(|e| {
            error!("Failed to list S3 objects: {}", e);
            StorageError::Network {
                message: e.to_string(),
            }
        })?;

        let mut files = Vec::new();

        if let Some(objects) = result.contents() {
            for object in objects {
                if let Some(key) = object.key() {
                    // Remove the prefix to get the relative path
                    let relative_path = if !self.config.prefix.is_empty() && key.starts_with(&self.config.prefix) {
                        &key[self.config.prefix.len()..]
                    } else {
                        key
                    };
                    files.push(relative_path.to_string());
                }
            }
        }

        debug!("Listed {} files with prefix: {}", files.len(), prefix);
        Ok(files)
    }

    async fn generate_presigned_url(
        &self,
        path: &str,
        options: PreSignedUrlOptions,
    ) -> StorageResult<String> {
        debug!("Generating pre-signed URL for: {}", path);

        let key = self.get_s3_key(path);

        let config = aws_sdk_s3::presigning::PresigningConfig::expires_in(options.expires_in)
            .map_err(|e| StorageError::Configuration {
                message: format!("Invalid presigning duration: {}", e),
            })?;

        let presigned_request = match options.method {
            PreSignedUrlMethod::Get => {
                let mut request = self
                    .client
                    .get_object()
                    .bucket(&self.config.bucket)
                    .key(&key);

                if let Some(content_type) = options.content_type {
                    request = request.response_content_type(content_type);
                }

                request.presigned(config).await
            }
            PreSignedUrlMethod::Put => {
                let mut request = self
                    .client
                    .put_object()
                    .bucket(&self.config.bucket)
                    .key(&key);

                if let Some(content_type) = options.content_type {
                    request = request.content_type(content_type);
                }

                if let Some((min, max)) = options.content_length_range {
                    request = request.content_length(min as i64);
                    // Note: S3 doesn't directly support content length range in presigned URLs
                    // This would need to be handled via policy documents for POST uploads
                }

                request.presigned(config).await
            }
            PreSignedUrlMethod::Post => {
                // POST presigned URLs are more complex and require policy documents
                return Err(StorageError::Internal {
                    message: "POST presigned URLs not yet implemented".to_string(),
                });
            }
            PreSignedUrlMethod::Delete => {
                self.client
                    .delete_object()
                    .bucket(&self.config.bucket)
                    .key(&key)
                    .presigned(config)
                    .await
            }
        }
        .map_err(|e| StorageError::Internal {
            message: format!("Failed to generate presigned URL: {}", e),
        })?;

        let url = presigned_request.uri().to_string();
        debug!("Generated pre-signed URL for: {}", path);
        Ok(url)
    }

    async fn start_multipart_upload(
        &self,
        path: &str,
        options: UploadOptions,
    ) -> StorageResult<MultipartUpload> {
        debug!("Starting multipart upload for: {}", path);

        let key = self.get_s3_key(path);

        let mut request = self
            .client
            .create_multipart_upload()
            .bucket(&self.config.bucket)
            .key(&key);

        // Set content type
        if let Some(content_type) = &options.content_type {
            request = request.content_type(content_type);
        }

        // Set server-side encryption
        if let Some(encryption) = self.get_encryption_settings() {
            request = request.server_side_encryption(encryption);

            if let Some(kms_key_id) = &self.config.encryption.kms_key_id {
                request = request.ssekms_key_id(kms_key_id);
            }
        }

        // Set metadata
        for (key, value) in &options.metadata {
            request = request.metadata(key.clone(), value.clone());
        }

        let result = request.send().await.map_err(|e| match e {
            SdkError::ServiceError(ref service_error) => match service_error.err() {
                CreateMultipartUploadError::NoSuchBucket(_) => StorageError::Configuration {
                    message: format!("S3 bucket not found: {}", self.config.bucket),
                },
                _ => Self::convert_s3_error(service_error.err()),
            },
            _ => StorageError::Network {
                message: e.to_string(),
            },
        })?;

        let upload_id = result.upload_id().ok_or_else(|| StorageError::Internal {
            message: "S3 did not return upload ID".to_string(),
        })?;

        let multipart_upload = MultipartUpload {
            upload_id: upload_id.to_string(),
            key: key.clone(),
            metadata: options.metadata,
        };

        info!("Started multipart upload for: {} (ID: {})", path, upload_id);
        Ok(multipart_upload)
    }

    async fn upload_part(
        &self,
        upload: &MultipartUpload,
        part_number: u32,
        data: Bytes,
    ) -> StorageResult<UploadPart> {
        debug!("Uploading part {} for multipart upload: {}", part_number, upload.upload_id);

        let body = ByteStream::from(data.clone());

        let result = self
            .client
            .upload_part()
            .bucket(&self.config.bucket)
            .key(&upload.key)
            .upload_id(&upload.upload_id)
            .part_number(part_number as i32)
            .body(body)
            .send()
            .await
            .map_err(|e| match e {
                SdkError::ServiceError(ref service_error) => match service_error.err() {
                    UploadPartError::NoSuchUpload(_) => StorageError::Internal {
                        message: "Multipart upload not found".to_string(),
                    },
                    _ => Self::convert_s3_error(service_error.err()),
                },
                _ => StorageError::Network {
                    message: e.to_string(),
                },
            })?;

        let etag = result.e_tag().ok_or_else(|| StorageError::Internal {
            message: "S3 did not return ETag for uploaded part".to_string(),
        })?;

        let upload_part = UploadPart {
            part_number,
            etag: etag.to_string(),
            size: data.len() as u64,
        };

        debug!("Successfully uploaded part {} (ETag: {})", part_number, etag);
        Ok(upload_part)
    }

    async fn complete_multipart_upload(
        &self,
        upload: &MultipartUpload,
        parts: Vec<UploadPart>,
    ) -> StorageResult<StorageFileMetadata> {
        debug!("Completing multipart upload: {} ({} parts)", upload.upload_id, parts.len());

        let completed_parts: Vec<CompletedPart> = parts
            .into_iter()
            .map(|part| {
                CompletedPart::builder()
                    .part_number(part.part_number as i32)
                    .e_tag(part.etag)
                    .build()
            })
            .collect();

        let completed_upload = CompletedMultipartUpload::builder()
            .set_parts(Some(completed_parts))
            .build();

        self.client
            .complete_multipart_upload()
            .bucket(&self.config.bucket)
            .key(&upload.key)
            .upload_id(&upload.upload_id)
            .multipart_upload(completed_upload)
            .send()
            .await
            .map_err(|e| match e {
                SdkError::ServiceError(ref service_error) => match service_error.err() {
                    CompleteMultipartUploadError::NoSuchUpload(_) => StorageError::Internal {
                        message: "Multipart upload not found".to_string(),
                    },
                    _ => Self::convert_s3_error(service_error.err()),
                },
                _ => StorageError::Network {
                    message: e.to_string(),
                },
            })?;

        // Get metadata for the completed file
        // Remove prefix to get the original path
        let path = if !self.config.prefix.is_empty() && upload.key.starts_with(&self.config.prefix) {
            &upload.key[self.config.prefix.len()..]
        } else {
            &upload.key
        };

        let metadata = self.get_metadata(path).await?;

        info!("Successfully completed multipart upload: {}", upload.upload_id);
        Ok(metadata)
    }

    async fn abort_multipart_upload(&self, upload: &MultipartUpload) -> StorageResult<()> {
        debug!("Aborting multipart upload: {}", upload.upload_id);

        self.client
            .abort_multipart_upload()
            .bucket(&self.config.bucket)
            .key(&upload.key)
            .upload_id(&upload.upload_id)
            .send()
            .await
            .map_err(|e| {
                warn!("Failed to abort multipart upload: {}", e);
                StorageError::Network {
                    message: e.to_string(),
                }
            })?;

        info!("Successfully aborted multipart upload: {}", upload.upload_id);
        Ok(())
    }

    async fn get_usage_stats(&self) -> StorageResult<StorageUsageStats> {
        debug!("Calculating S3 storage usage statistics");

        // Note: This is a simplified implementation that lists all objects to calculate stats.
        // For production use, you might want to use CloudWatch metrics or other S3 analytics.

        let mut total_size = 0u64;
        let mut file_count = 0u64;
        let mut continuation_token: Option<String> = None;

        loop {
            let mut request = self
                .client
                .list_objects_v2()
                .bucket(&self.config.bucket)
                .prefix(&self.config.prefix);

            if let Some(token) = continuation_token {
                request = request.continuation_token(token);
            }

            let result = request.send().await.map_err(|e| {
                error!("Failed to list S3 objects for usage stats: {}", e);
                StorageError::Network {
                    message: e.to_string(),
                }
            })?;

            if let Some(objects) = result.contents() {
                for object in objects {
                    file_count += 1;
                    total_size += object.size().unwrap_or(0) as u64;
                }
            }

            if result.is_truncated() == Some(true) {
                continuation_token = result.next_continuation_token().map(|s| s.to_string());
            } else {
                break;
            }
        }

        Ok(StorageUsageStats {
            file_count,
            total_size,
            available_size: None, // S3 doesn't have a fixed quota
            quota: None,
        })
    }

    async fn health_check(&self) -> StorageResult<StorageHealthStatus> {
        let start = std::time::Instant::now();

        let health_result = async {
            // Test bucket access
            self.client
                .head_bucket()
                .bucket(&self.config.bucket)
                .send()
                .await
                .map_err(|e| format!("Bucket access test failed: {}", e))?;

            // Test object operations with a small test file
            let test_key = format!("{}health_check_{}", self.config.prefix, uuid::Uuid::new_v4());
            let test_data = Bytes::from("health_check");

            // Upload test object
            self.client
                .put_object()
                .bucket(&self.config.bucket)
                .key(&test_key)
                .body(ByteStream::from(test_data.clone()))
                .send()
                .await
                .map_err(|e| format!("Upload test failed: {}", e))?;

            // Download test object
            let downloaded = self
                .client
                .get_object()
                .bucket(&self.config.bucket)
                .key(&test_key)
                .send()
                .await
                .map_err(|e| format!("Download test failed: {}", e))?;

            let body_bytes = downloaded.body.collect().await
                .map_err(|e| format!("Failed to read downloaded data: {}", e))?;

            if body_bytes.into_bytes() != test_data {
                return Err("Downloaded data doesn't match uploaded data".to_string());
            }

            // Delete test object
            self.client
                .delete_object()
                .bucket(&self.config.bucket)
                .key(&test_key)
                .send()
                .await
                .map_err(|e| format!("Delete test failed: {}", e))?;

            Ok(())
        }
        .await;

        let response_time_ms = start.elapsed().as_millis() as u64;

        let (is_healthy, message) = match health_result {
            Ok(_) => (true, "S3 storage is healthy".to_string()),
            Err(error) => (false, format!("S3 storage health check failed: {}", error)),
        };

        let mut metrics = HashMap::new();
        metrics.insert("bucket".to_string(), self.config.bucket.clone());
        metrics.insert("region".to_string(), self.config.region.clone());
        metrics.insert("prefix".to_string(), self.config.prefix.clone());
        metrics.insert("response_time_ms".to_string(), response_time_ms.to_string());

        Ok(StorageHealthStatus {
            is_healthy,
            message,
            response_time_ms,
            metrics,
        })
    }
}

impl S3Storage {
    /// Upload large bytes using multipart upload
    async fn upload_large_bytes(
        &self,
        path: &str,
        data: Bytes,
        options: UploadOptions,
    ) -> StorageResult<StorageFileMetadata> {
        debug!("Uploading large file using multipart upload: {} ({} bytes)", path, data.len());

        // Start multipart upload
        let upload = self.start_multipart_upload(path, options).await?;

        // Calculate parts
        let parts = self.calculate_parts(data.len());
        let mut completed_parts = Vec::with_capacity(parts.len());

        // Upload parts
        for (i, (offset, size)) in parts.into_iter().enumerate() {
            let part_number = (i + 1) as u32;
            let part_data = data.slice(offset..offset + size);

            match self.upload_part(&upload, part_number, part_data).await {
                Ok(part) => completed_parts.push(part),
                Err(e) => {
                    // Abort upload on error
                    warn!("Part upload failed, aborting multipart upload: {}", e);
                    let _ = self.abort_multipart_upload(&upload).await;
                    return Err(e);
                }
            }
        }

        // Complete multipart upload
        let metadata = self.complete_multipart_upload(&upload, completed_parts).await?;

        info!("Successfully uploaded large file using multipart upload: {}", path);
        Ok(metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a real S3 bucket or LocalStack for integration testing
    // For unit tests, we would need to mock the S3 client

    #[tokio::test]
    #[ignore] // Requires S3 setup
    async fn test_s3_upload_and_download() {
        // This test requires proper S3 credentials and bucket setup
        // It's marked as ignore to prevent it from running in CI without setup
    }

    #[test]
    fn test_calculate_parts() {
        let config = S3Config {
            bucket: "test".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: None,
            secret_access_key: None,
            endpoint_url: None,
            prefix: "".to_string(),
            encryption: S3EncryptionConfig::default(),
            multipart: S3MultipartConfig {
                part_size: 5 * 1024 * 1024, // 5MB
                max_concurrent_parts: 4,
                threshold: 100 * 1024 * 1024,
            },
        };

        let storage = S3Storage {
            client: S3Client::new(&aws_config::SdkConfig::builder().build()),
            config,
        };

        // Test file smaller than part size
        let parts = storage.calculate_parts(1024 * 1024); // 1MB
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0], (0, 1024 * 1024));

        // Test file exactly one part size
        let parts = storage.calculate_parts(5 * 1024 * 1024); // 5MB
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0], (0, 5 * 1024 * 1024));

        // Test file requiring multiple parts
        let parts = storage.calculate_parts(12 * 1024 * 1024); // 12MB
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], (0, 5 * 1024 * 1024));
        assert_eq!(parts[1], (5 * 1024 * 1024, 5 * 1024 * 1024));
        assert_eq!(parts[2], (10 * 1024 * 1024, 2 * 1024 * 1024));
    }

    #[test]
    fn test_get_s3_key() {
        let config = S3Config {
            bucket: "test".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: None,
            secret_access_key: None,
            endpoint_url: None,
            prefix: "files/".to_string(),
            encryption: S3EncryptionConfig::default(),
            multipart: S3MultipartConfig::default(),
        };

        let storage = S3Storage {
            client: S3Client::new(&aws_config::SdkConfig::builder().build()),
            config,
        };

        assert_eq!(storage.get_s3_key("test.txt"), "files/test.txt");
        assert_eq!(storage.get_s3_key("folder/test.txt"), "files/folder/test.txt");
    }
}
