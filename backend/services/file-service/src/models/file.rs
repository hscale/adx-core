//! ADX CORE - File Entity Model
//!
//! This module contains the file entity model and related implementations
//! for database operations and type conversions.

use super::{DbFileStatus, DbFileVisibility, DbStorageProvider, Json};
use adx_shared_types::file::{FileMetadata, FileStatus, FileVisibility, StorageProvider};
use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// File entity for database storage
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "files")]
pub struct Model {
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
    pub storage_provider: DbStorageProvider,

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
    pub status: DbFileStatus,

    /// File access visibility
    pub visibility: DbFileVisibility,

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
pub enum Relation {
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
        Relation::FileShares.def()
    }
}

impl Related<super::file_thumbnail::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FileThumbnails.def()
    }
}

impl Related<super::file_audit_log::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FileAuditLogs.def()
    }
}

impl Related<super::file_chunk::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FileChunks.def()
    }
}

impl Related<super::file_version::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::FileVersions.def()
    }
}

impl ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::new_v4()),
            created_at: Set(Utc::now()),
            updated_at: Set(Utc::now()),
            version: Set(1),
            status: Set(DbFileStatus::Pending),
            visibility: Set(DbFileVisibility::Private),
            storage_provider: Set(DbStorageProvider::Local),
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

/// Conversion from database model to domain type
impl From<Model> for FileMetadata {
    fn from(model: Model) -> Self {
        let metadata: HashMap<String, serde_json::Value> = model
            .metadata
            .as_object()
            .map(|obj| obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();

        let tags: Vec<String> = model
            .tags
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        Self {
            id: model.id,
            tenant_id: model.tenant_id,
            uploaded_by: model.uploaded_by,
            original_name: model.original_name,
            storage_name: model.storage_name,
            storage_path: model.storage_path,
            storage_provider: StorageProvider::from(model.storage_provider),
            size: model.size,
            mime_type: model.mime_type,
            extension: model.extension,
            content_hash: model.content_hash,
            status: FileStatus::from(model.status),
            visibility: FileVisibility::from(model.visibility),
            metadata,
            tags,
            created_at: model.created_at,
            updated_at: model.updated_at,
            expires_at: model.expires_at,
            version: model.version,
        }
    }
}

/// Conversion from domain type to database model
impl From<FileMetadata> for ActiveModel {
    fn from(metadata: FileMetadata) -> Self {
        Self {
            id: Set(metadata.id),
            tenant_id: Set(metadata.tenant_id),
            uploaded_by: Set(metadata.uploaded_by),
            original_name: Set(metadata.original_name),
            storage_name: Set(metadata.storage_name),
            storage_path: Set(metadata.storage_path),
            storage_provider: Set(DbStorageProvider::from(metadata.storage_provider)),
            size: Set(metadata.size),
            mime_type: Set(metadata.mime_type),
            extension: Set(metadata.extension),
            content_hash: Set(metadata.content_hash),
            status: Set(DbFileStatus::from(metadata.status)),
            visibility: Set(DbFileVisibility::from(metadata.visibility)),
            metadata: Set(Json::from(metadata.metadata)),
            tags: Set(Json::from(metadata.tags)),
            version: Set(metadata.version),
            created_at: Set(metadata.created_at),
            updated_at: Set(metadata.updated_at),
            expires_at: Set(metadata.expires_at),
            deleted_at: NotSet,
        }
    }
}

/// Helper methods for file entity
impl Model {
    /// Check if file is active (not soft deleted)
    pub fn is_active(&self) -> bool {
        self.deleted_at.is_none()
    }

    /// Check if file is expired
    pub fn is_expired(&self) -> bool {
        self.expires_at
            .map(|expires| expires < Utc::now())
            .unwrap_or(false)
    }

    /// Check if file is ready for download
    pub fn is_ready(&self) -> bool {
        matches!(self.status, DbFileStatus::Ready) && self.is_active() && !self.is_expired()
    }

    /// Get file size in human-readable format
    pub fn human_readable_size(&self) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = self.size as f64;
        let mut unit_index = 0;

        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }

        format!("{:.2} {}", size, UNITS[unit_index])
    }

    /// Get file age in human-readable format
    pub fn age(&self) -> String {
        let now = Utc::now();
        let duration = now.signed_duration_since(self.created_at);

        if duration.num_days() > 0 {
            format!("{} days ago", duration.num_days())
        } else if duration.num_hours() > 0 {
            format!("{} hours ago", duration.num_hours())
        } else if duration.num_minutes() > 0 {
            format!("{} minutes ago", duration.num_minutes())
        } else {
            "Just now".to_string()
        }
    }

    /// Extract file extension from original name
    pub fn extract_extension(filename: &str) -> Option<String> {
        std::path::Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
    }

    /// Check if file is an image based on MIME type
    pub fn is_image(&self) -> bool {
        self.mime_type.starts_with("image/")
    }

    /// Check if file is a video based on MIME type
    pub fn is_video(&self) -> bool {
        self.mime_type.starts_with("video/")
    }

    /// Check if file is an audio file based on MIME type
    pub fn is_audio(&self) -> bool {
        self.mime_type.starts_with("audio/")
    }

    /// Check if file is a document based on MIME type
    pub fn is_document(&self) -> bool {
        matches!(
            self.mime_type.as_str(),
            "application/pdf"
                | "application/msword"
                | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                | "application/vnd.ms-excel"
                | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                | "application/vnd.ms-powerpoint"
                | "application/vnd.openxmlformats-officedocument.presentationml.presentation"
                | "text/plain"
                | "text/csv"
                | "application/rtf"
        )
    }

    /// Check if file supports thumbnail generation
    pub fn supports_thumbnails(&self) -> bool {
        self.is_image() || self.is_video() || self.mime_type == "application/pdf"
    }

    /// Get file category based on MIME type
    pub fn category(&self) -> &'static str {
        if self.is_image() {
            "image"
        } else if self.is_video() {
            "video"
        } else if self.is_audio() {
            "audio"
        } else if self.is_document() {
            "document"
        } else if self.mime_type.starts_with("application/") {
            "application"
        } else if self.mime_type.starts_with("text/") {
            "text"
        } else {
            "other"
        }
    }

    /// Update metadata field
    pub fn with_metadata_field(mut self, key: String, value: serde_json::Value) -> Self {
        if let Some(obj) = self.metadata.as_object_mut() {
            obj.insert(key, value);
        }
        self
    }

    /// Add tag to file
    pub fn with_tag(mut self, tag: String) -> Self {
        if let Some(arr) = self.tags.as_array_mut() {
            if !arr.iter().any(|v| v.as_str() == Some(&tag)) {
                arr.push(serde_json::Value::String(tag));
            }
        }
        self
    }

    /// Remove tag from file
    pub fn without_tag(mut self, tag: &str) -> Self {
        if let Some(arr) = self.tags.as_array_mut() {
            arr.retain(|v| v.as_str() != Some(tag));
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_metadata_conversion() {
        let metadata = FileMetadata {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            uploaded_by: Uuid::new_v4(),
            original_name: "test.jpg".to_string(),
            storage_name: "test_123.jpg".to_string(),
            storage_path: "/files/test_123.jpg".to_string(),
            storage_provider: StorageProvider::Local,
            size: 1024,
            mime_type: "image/jpeg".to_string(),
            extension: Some("jpg".to_string()),
            content_hash: "abc123".to_string(),
            status: FileStatus::Ready,
            visibility: FileVisibility::Private,
            metadata: HashMap::new(),
            tags: vec!["test".to_string()],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: None,
            version: 1,
        };

        let active_model = ActiveModel::from(metadata.clone());
        assert_eq!(active_model.id.unwrap(), metadata.id);
        assert_eq!(active_model.original_name.unwrap(), metadata.original_name);
    }

    #[test]
    fn test_extract_extension() {
        assert_eq!(
            Model::extract_extension("test.jpg"),
            Some("jpg".to_string())
        );
        assert_eq!(
            Model::extract_extension("test.PDF"),
            Some("pdf".to_string())
        );
        assert_eq!(Model::extract_extension("test"), None);
        assert_eq!(Model::extract_extension("test."), None);
    }

    #[test]
    fn test_file_type_detection() {
        let file = Model {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            uploaded_by: Uuid::new_v4(),
            original_name: "test.jpg".to_string(),
            storage_name: "test.jpg".to_string(),
            storage_path: "/test.jpg".to_string(),
            storage_provider: DbStorageProvider::Local,
            size: 1024,
            mime_type: "image/jpeg".to_string(),
            extension: Some("jpg".to_string()),
            content_hash: "abc123".to_string(),
            status: DbFileStatus::Ready,
            visibility: DbFileVisibility::Private,
            metadata: Json::from(HashMap::<String, serde_json::Value>::new()),
            tags: Json::from(Vec::<String>::new()),
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: None,
            deleted_at: None,
        };

        assert!(file.is_image());
        assert!(!file.is_video());
        assert!(!file.is_audio());
        assert!(!file.is_document());
        assert!(file.supports_thumbnails());
        assert_eq!(file.category(), "image");
    }

    #[test]
    fn test_human_readable_size() {
        let mut file = Model {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            uploaded_by: Uuid::new_v4(),
            original_name: "test.jpg".to_string(),
            storage_name: "test.jpg".to_string(),
            storage_path: "/test.jpg".to_string(),
            storage_provider: DbStorageProvider::Local,
            size: 1024,
            mime_type: "image/jpeg".to_string(),
            extension: Some("jpg".to_string()),
            content_hash: "abc123".to_string(),
            status: DbFileStatus::Ready,
            visibility: DbFileVisibility::Private,
            metadata: Json::from(HashMap::<String, serde_json::Value>::new()),
            tags: Json::from(Vec::<String>::new()),
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: None,
            deleted_at: None,
        };

        // Test 1 KB
        file.size = 1024;
        assert_eq!(file.human_readable_size(), "1.00 KB");

        // Test 1 MB
        file.size = 1024 * 1024;
        assert_eq!(file.human_readable_size(), "1.00 MB");

        // Test 1.5 GB
        file.size = (1024 * 1024 * 1024) + (512 * 1024 * 1024);
        assert_eq!(file.human_readable_size(), "1.50 GB");
    }
}
