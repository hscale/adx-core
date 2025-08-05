//! ADX CORE - File Service Database Models
//!
//! This module contains all database entity models for file management,
//! including files, shares, thumbnails, and audit logs.

use adx_shared_types::file::{
    FileOperation, FileStatus, FileVisibility, ShareAccessLevel, StorageProvider,
};
use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub mod file;
pub mod file_audit_log;
pub mod file_chunk;
pub mod file_share;
pub mod file_thumbnail;
pub mod file_version;

pub use file::*;
pub use file_audit_log::*;
pub use file_chunk::*;
pub use file_share::*;
pub use file_thumbnail::*;
pub use file_version::*;

/// File entity for database storage
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "files")]
pub struct FileModel {
    /// Primary key - file UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// Tenant this file belongs to
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// User who uploaded the file
    #[sea_orm(indexed)]
    pub uploaded_by: Uuid,

    /// Original filename as provided by user
    #[sea_orm(column_type = "Text")]
    pub original_name: String,

    /// Sanitized filename used for storage
    #[sea_orm(column_type = "Text")]
    pub storage_name: String,

    /// File storage path/key
    #[sea_orm(column_type = "Text")]
    pub storage_path: String,

    /// Storage provider used
    pub storage_provider: StorageProvider,

    /// File size in bytes
    pub size: i64,

    /// MIME type of the file
    pub mime_type: String,

    /// File extension (without dot)
    pub extension: Option<String>,

    /// SHA-256 hash of file content
    #[sea_orm(column_type = "Text", indexed)]
    pub content_hash: String,

    /// Current processing status
    #[sea_orm(indexed)]
    pub status: FileStatus,

    /// File access visibility
    pub visibility: FileVisibility,

    /// Additional metadata as JSON
    #[sea_orm(column_type = "Json")]
    pub metadata: Json,

    /// File tags for organization
    #[sea_orm(column_type = "Json")]
    pub tags: Json,

    /// File version number
    #[sea_orm(default_value = 1)]
    pub version: i32,

    /// When the file was uploaded
    pub created_at: DateTime<Utc>,

    /// When the metadata was last updated
    pub updated_at: DateTime<Utc>,

    /// When the file expires (optional)
    pub expires_at: Option<DateTime<Utc>>,

    /// Soft delete timestamp
    pub deleted_at: Option<DateTime<Utc>>,
}

/// File entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileRelation {
    #[sea_orm(has_many = "super::file_share::Entity")]
    FileShares,
    #[sea_orm(has_many = "super::file_thumbnail::Entity")]
    FileThumbnails,
    #[sea_orm(has_many = "super::file_audit_log::Entity")]
    FileAuditLogs,
    #[sea_orm(has_many = "super::file_chunk::Entity")]
    FileChunks,
    #[sea_orm(has_many = "super::file_version::Entity")]
    FileVersions,
}

impl Related<super::file_share::Entity> for Entity {
    fn to() -> RelationDef {
        FileRelation::FileShares.def()
    }
}

impl Related<super::file_thumbnail::Entity> for Entity {
    fn to() -> RelationDef {
        FileRelation::FileThumbnails.def()
    }
}

impl Related<super::file_audit_log::Entity> for Entity {
    fn to() -> RelationDef {
        FileRelation::FileAuditLogs.def()
    }
}

impl Related<super::file_chunk::Entity> for Entity {
    fn to() -> RelationDef {
        FileRelation::FileChunks.def()
    }
}

impl Related<super::file_version::Entity> for Entity {
    fn to() -> RelationDef {
        FileRelation::FileVersions.def()
    }
}

impl ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            version: Set(1),
            status: Set(FileStatus::Pending),
            visibility: Set(FileVisibility::Private),
            storage_provider: Set(StorageProvider::Local),
            metadata: Set(Json::from(HashMap::<String, serde_json::Value>::new())),
            tags: Set(Json::from(Vec::<String>::new())),
            ..ActiveModelTrait::default()
        }
    }

    fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert {
            self.updated_at = Set(Utc::now());
        }
        Ok(self)
    }
}

/// File share entity for database storage
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "file_shares")]
pub struct FileShareModel {
    /// Primary key - share UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// File being shared
    #[sea_orm(indexed)]
    pub file_id: Uuid,

    /// Tenant ID for multi-tenancy
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// User who created the share
    #[sea_orm(indexed)]
    pub shared_by: Uuid,

    /// User the file is shared with (optional for public shares)
    #[sea_orm(indexed)]
    pub shared_with: Option<Uuid>,

    /// Share access level
    pub access_level: ShareAccessLevel,

    /// Share expiration time
    pub expires_at: Option<DateTime<Utc>>,

    /// Public share token (for public shares)
    #[sea_orm(indexed)]
    pub share_token: Option<String>,

    /// Whether the share is active
    #[sea_orm(indexed)]
    pub is_active: bool,

    /// When the share was created
    pub created_at: DateTime<Utc>,

    /// When the share was last accessed
    pub last_accessed_at: Option<DateTime<Utc>>,

    /// Number of times the share has been accessed
    #[sea_orm(default_value = 0)]
    pub access_count: u32,

    /// Additional share metadata
    #[sea_orm(column_type = "Json")]
    pub metadata: Json,
}

/// File share entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileShareRelation {
    #[sea_orm(
        belongs_to = "super::file::Entity",
        from = "Column::FileId",
        to = "super::file::Column::Id"
    )]
    File,
}

impl Related<super::file::Entity> for super::file_share::Entity {
    fn to() -> RelationDef {
        FileShareRelation::File.def()
    }
}

impl ActiveModelBehavior for super::file_share::ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            is_active: Set(true),
            access_count: Set(0),
            access_level: Set(ShareAccessLevel::Read),
            metadata: Set(Json::from(HashMap::<String, serde_json::Value>::new())),
            ..ActiveModelTrait::default()
        }
    }
}

/// File thumbnail entity for database storage
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "file_thumbnails")]
pub struct FileThumbnailModel {
    /// Primary key - thumbnail UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// Original file ID
    #[sea_orm(indexed)]
    pub file_id: Uuid,

    /// Tenant ID for multi-tenancy
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// Thumbnail size identifier
    pub size_name: String,

    /// Thumbnail width in pixels
    pub width: u32,

    /// Thumbnail height in pixels
    pub height: u32,

    /// Thumbnail storage path
    #[sea_orm(column_type = "Text")]
    pub storage_path: String,

    /// Thumbnail MIME type
    pub mime_type: String,

    /// Thumbnail file size in bytes
    pub size_bytes: i64,

    /// Storage provider used for thumbnail
    pub storage_provider: StorageProvider,

    /// When the thumbnail was generated
    pub created_at: DateTime<Utc>,

    /// Additional thumbnail metadata
    #[sea_orm(column_type = "Json")]
    pub metadata: Json,
}

/// File thumbnail entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileThumbnailRelation {
    #[sea_orm(
        belongs_to = "super::file::Entity",
        from = "Column::FileId",
        to = "super::file::Column::Id"
    )]
    File,
}

impl Related<super::file::Entity> for super::file_thumbnail::Entity {
    fn to() -> RelationDef {
        FileThumbnailRelation::File.def()
    }
}

impl ActiveModelBehavior for super::file_thumbnail::ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            storage_provider: Set(StorageProvider::Local),
            metadata: Set(Json::from(HashMap::<String, serde_json::Value>::new())),
            ..ActiveModelTrait::default()
        }
    }
}

/// File audit log entity for database storage
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "file_audit_logs")]
pub struct FileAuditLogModel {
    /// Primary key - log entry UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// File ID that was operated on
    #[sea_orm(indexed)]
    pub file_id: Uuid,

    /// Tenant ID for multi-tenancy
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// User who performed the operation
    #[sea_orm(indexed)]
    pub user_id: Uuid,

    /// Operation type
    #[sea_orm(indexed)]
    pub operation: FileOperation,

    /// Operation details/metadata
    #[sea_orm(column_type = "Json")]
    pub details: Json,

    /// Client IP address
    pub client_ip: Option<String>,

    /// User agent string
    #[sea_orm(column_type = "Text")]
    pub user_agent: Option<String>,

    /// When the operation occurred
    #[sea_orm(indexed)]
    pub timestamp: DateTime<Utc>,

    /// Request ID for tracing
    pub request_id: Option<String>,

    /// Session ID
    pub session_id: Option<String>,
}

/// File audit log entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileAuditLogRelation {
    #[sea_orm(
        belongs_to = "super::file::Entity",
        from = "Column::FileId",
        to = "super::file::Column::Id"
    )]
    File,
}

impl Related<super::file::Entity> for super::file_audit_log::Entity {
    fn to() -> RelationDef {
        FileAuditLogRelation::File.def()
    }
}

impl ActiveModelBehavior for super::file_audit_log::ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            timestamp: Set(Utc::now()),
            details: Set(Json::from(HashMap::<String, serde_json::Value>::new())),
            ..ActiveModelTrait::default()
        }
    }
}

/// File chunk entity for multipart upload tracking
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "file_chunks")]
pub struct FileChunkModel {
    /// Primary key - chunk UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// File ID this chunk belongs to
    #[sea_orm(indexed)]
    pub file_id: Uuid,

    /// Tenant ID for multi-tenancy
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// Chunk number in sequence (0-based)
    pub chunk_number: u32,

    /// Chunk size in bytes
    pub chunk_size: i64,

    /// Chunk storage path
    #[sea_orm(column_type = "Text")]
    pub storage_path: String,

    /// SHA-256 hash of chunk content
    pub content_hash: String,

    /// Whether chunk upload is complete
    pub is_complete: bool,

    /// When the chunk was created
    pub created_at: DateTime<Utc>,

    /// When the chunk was completed
    pub completed_at: Option<DateTime<Utc>>,

    /// Upload session ID
    pub upload_session_id: String,

    /// ETag from storage provider (for S3)
    pub etag: Option<String>,
}

/// File chunk entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileChunkRelation {
    #[sea_orm(
        belongs_to = "super::file::Entity",
        from = "Column::FileId",
        to = "super::file::Column::Id"
    )]
    File,
}

impl Related<super::file::Entity> for super::file_chunk::Entity {
    fn to() -> RelationDef {
        FileChunkRelation::File.def()
    }
}

impl ActiveModelBehavior for super::file_chunk::ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            is_complete: Set(false),
            ..ActiveModelTrait::default()
        }
    }
}

/// File version entity for version tracking
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "file_versions")]
pub struct FileVersionModel {
    /// Primary key - version UUID
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    /// Original file ID
    #[sea_orm(indexed)]
    pub file_id: Uuid,

    /// Tenant ID for multi-tenancy
    #[sea_orm(indexed)]
    pub tenant_id: Uuid,

    /// Version number
    pub version_number: i32,

    /// Storage path for this version
    #[sea_orm(column_type = "Text")]
    pub storage_path: String,

    /// File size for this version
    pub size: i64,

    /// Content hash for this version
    pub content_hash: String,

    /// MIME type for this version
    pub mime_type: String,

    /// User who created this version
    #[sea_orm(indexed)]
    pub created_by: Uuid,

    /// When this version was created
    pub created_at: DateTime<Utc>,

    /// Version metadata
    #[sea_orm(column_type = "Json")]
    pub metadata: Json,

    /// Whether this is the current version
    pub is_current: bool,

    /// Soft delete timestamp
    pub deleted_at: Option<DateTime<Utc>>,
}

/// File version entity relations
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum FileVersionRelation {
    #[sea_orm(
        belongs_to = "super::file::Entity",
        from = "Column::FileId",
        to = "super::file::Column::Id"
    )]
    File,
}

impl Related<super::file::Entity> for super::file_version::Entity {
    fn to() -> RelationDef {
        FileVersionRelation::File.def()
    }
}

impl ActiveModelBehavior for super::file_version::ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            is_current: Set(false),
            metadata: Set(Json::from(HashMap::<String, serde_json::Value>::new())),
            ..ActiveModelTrait::default()
        }
    }
}

/// Custom types for JSON serialization
pub type Json = sea_orm::prelude::Json;

/// File status enum for database
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "file_status")]
pub enum DbFileStatus {
    #[sea_orm(string_value = "uploading")]
    Uploading,
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "processing")]
    Processing,
    #[sea_orm(string_value = "ready")]
    Ready,
    #[sea_orm(string_value = "failed")]
    Failed,
    #[sea_orm(string_value = "archived")]
    Archived,
    #[sea_orm(string_value = "deleted")]
    Deleted,
}

impl From<FileStatus> for DbFileStatus {
    fn from(status: FileStatus) -> Self {
        match status {
            FileStatus::Uploading => DbFileStatus::Uploading,
            FileStatus::Pending => DbFileStatus::Pending,
            FileStatus::Processing => DbFileStatus::Processing,
            FileStatus::Ready => DbFileStatus::Ready,
            FileStatus::Failed => DbFileStatus::Failed,
            FileStatus::Archived => DbFileStatus::Archived,
            FileStatus::Deleted => DbFileStatus::Deleted,
        }
    }
}

impl From<DbFileStatus> for FileStatus {
    fn from(status: DbFileStatus) -> Self {
        match status {
            DbFileStatus::Uploading => FileStatus::Uploading,
            DbFileStatus::Pending => FileStatus::Pending,
            DbFileStatus::Processing => FileStatus::Processing,
            DbFileStatus::Ready => FileStatus::Ready,
            DbFileStatus::Failed => FileStatus::Failed,
            DbFileStatus::Archived => FileStatus::Archived,
            DbFileStatus::Deleted => FileStatus::Deleted,
        }
    }
}

/// File visibility enum for database
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "file_visibility")]
pub enum DbFileVisibility {
    #[sea_orm(string_value = "private")]
    Private,
    #[sea_orm(string_value = "tenant")]
    Tenant,
    #[sea_orm(string_value = "public")]
    Public,
    #[sea_orm(string_value = "shared")]
    Shared,
}

impl From<FileVisibility> for DbFileVisibility {
    fn from(visibility: FileVisibility) -> Self {
        match visibility {
            FileVisibility::Private => DbFileVisibility::Private,
            FileVisibility::Tenant => DbFileVisibility::Tenant,
            FileVisibility::Public => DbFileVisibility::Public,
            FileVisibility::Shared => DbFileVisibility::Shared,
        }
    }
}

impl From<DbFileVisibility> for FileVisibility {
    fn from(visibility: DbFileVisibility) -> Self {
        match visibility {
            DbFileVisibility::Private => FileVisibility::Private,
            DbFileVisibility::Tenant => FileVisibility::Tenant,
            DbFileVisibility::Public => FileVisibility::Public,
            DbFileVisibility::Shared => FileVisibility::Shared,
        }
    }
}

/// Storage provider enum for database
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "storage_provider")]
pub enum DbStorageProvider {
    #[sea_orm(string_value = "local")]
    Local,
    #[sea_orm(string_value = "s3")]
    S3,
    #[sea_orm(string_value = "gcs")]
    Gcs,
    #[sea_orm(string_value = "azure")]
    Azure,
}

impl From<StorageProvider> for DbStorageProvider {
    fn from(provider: StorageProvider) -> Self {
        match provider {
            StorageProvider::Local => DbStorageProvider::Local,
            StorageProvider::S3 => DbStorageProvider::S3,
            StorageProvider::Gcs => DbStorageProvider::Gcs,
            StorageProvider::Azure => DbStorageProvider::Azure,
        }
    }
}

impl From<DbStorageProvider> for StorageProvider {
    fn from(provider: DbStorageProvider) -> Self {
        match provider {
            DbStorageProvider::Local => StorageProvider::Local,
            DbStorageProvider::S3 => StorageProvider::S3,
            DbStorageProvider::Gcs => StorageProvider::Gcs,
            DbStorageProvider::Azure => StorageProvider::Azure,
        }
    }
}

/// Share access level enum for database
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "share_access_level")]
pub enum DbShareAccessLevel {
    #[sea_orm(string_value = "read")]
    Read,
    #[sea_orm(string_value = "write")]
    Write,
    #[sea_orm(string_value = "admin")]
    Admin,
}

impl From<ShareAccessLevel> for DbShareAccessLevel {
    fn from(level: ShareAccessLevel) -> Self {
        match level {
            ShareAccessLevel::Read => DbShareAccessLevel::Read,
            ShareAccessLevel::Write => DbShareAccessLevel::Write,
            ShareAccessLevel::Admin => DbShareAccessLevel::Admin,
        }
    }
}

impl From<DbShareAccessLevel> for ShareAccessLevel {
    fn from(level: DbShareAccessLevel) -> Self {
        match level {
            DbShareAccessLevel::Read => ShareAccessLevel::Read,
            DbShareAccessLevel::Write => ShareAccessLevel::Write,
            DbShareAccessLevel::Admin => ShareAccessLevel::Admin,
        }
    }
}

/// File operation enum for database
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "file_operation")]
pub enum DbFileOperation {
    #[sea_orm(string_value = "upload")]
    Upload,
    #[sea_orm(string_value = "download")]
    Download,
    #[sea_orm(string_value = "update")]
    Update,
    #[sea_orm(string_value = "delete")]
    Delete,
    #[sea_orm(string_value = "share")]
    Share,
    #[sea_orm(string_value = "move")]
    Move,
    #[sea_orm(string_value = "copy")]
    Copy,
    #[sea_orm(string_value = "access_granted")]
    AccessGranted,
    #[sea_orm(string_value = "access_revoked")]
    AccessRevoked,
}

impl From<FileOperation> for DbFileOperation {
    fn from(operation: FileOperation) -> Self {
        match operation {
            FileOperation::Upload => DbFileOperation::Upload,
            FileOperation::Download => DbFileOperation::Download,
            FileOperation::Update => DbFileOperation::Update,
            FileOperation::Delete => DbFileOperation::Delete,
            FileOperation::Share => DbFileOperation::Share,
            FileOperation::Move => DbFileOperation::Move,
            FileOperation::Copy => DbFileOperation::Copy,
            FileOperation::AccessGranted => DbFileOperation::AccessGranted,
            FileOperation::AccessRevoked => DbFileOperation::AccessRevoked,
        }
    }
}

impl From<DbFileOperation> for FileOperation {
    fn from(operation: DbFileOperation) -> Self {
        match operation {
            DbFileOperation::Upload => FileOperation::Upload,
            DbFileOperation::Download => FileOperation::Download,
            DbFileOperation::Update => FileOperation::Update,
            DbFileOperation::Delete => FileOperation::Delete,
            DbFileOperation::Share => FileOperation::Share,
            DbFileOperation::Move => FileOperation::Move,
            DbFileOperation::Copy => FileOperation::Copy,
            DbFileOperation::AccessGranted => FileOperation::AccessGranted,
            DbFileOperation::AccessRevoked => FileOperation::AccessRevoked,
        }
    }
}
