//! ADX CORE - File Service Repositories
//!
//! This module provides data access layer for file management operations
//! including file metadata, shares, thumbnails, and audit logging.

use adx_shared_types::file::{
    FileError, FileListResponse, FileMetadata, FilePagination, FileResult, FileSearchCriteria,
    FileShare, FileThumbnail, FileAuditLog, FileOperation, FileStatus, FileVisibility,
    ShareAccessLevel, StorageProvider,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{
    entity::prelude::*, query::*, ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr,
    EntityTrait, ModelTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
    TransactionTrait,
};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

pub mod file_repository;
pub mod share_repository;
pub mod thumbnail_repository;
pub mod audit_repository;

pub use file_repository::*;
pub use share_repository::*;
pub use thumbnail_repository::*;
pub use audit_repository::*;

use crate::models::{
    file, file_audit_log, file_share, file_thumbnail, file_version, file_chunk,
    DbFileStatus, DbFileVisibility, DbStorageProvider, DbShareAccessLevel, DbFileOperation,
};

/// File repository for database operations
#[derive(Debug, Clone)]
pub struct FileRepository {
    db: DatabaseConnection,
}

impl FileRepository {
    /// Create a new file repository
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Get database connection
    pub fn db(&self) -> &DatabaseConnection {
        &self.db
    }

    /// Convert database error to file error
    fn convert_db_error(err: DbErr) -> FileError {
        error!("Database error: {}", err);
        match err {
            DbErr::RecordNotFound(_) => FileError::NotFound {
                file_id: Uuid::nil(),
            },
            DbErr::Custom(msg) if msg.contains("duplicate") || msg.contains("unique") => {
                FileError::ValidationError {
                    message: "File with this hash already exists".to_string(),
                }
            }
            _ => FileError::DatabaseError {
                message: err.to_string(),
            },
        }
    }

    /// Create a new file record
    pub async fn create_file(&self, metadata: FileMetadata) -> FileResult<FileMetadata> {
        debug!("Creating file record: {} ({})", metadata.original_name, metadata.id);

        let active_model = file::ActiveModel::from(metadata);

        let model = active_model
            .insert(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        let file_metadata = FileMetadata::from(model);
        info!("Successfully created file record: {}", file_metadata.id);
        Ok(file_metadata)
    }

    /// Get file by ID
    pub async fn get_file_by_id(&self, file_id: Uuid) -> FileResult<FileMetadata> {
        debug!("Getting file by ID: {}", file_id);

        let model = file::Entity::find_by_id(file_id)
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?
            .ok_or_else(|| FileError::NotFound { file_id })?;

        Ok(FileMetadata::from(model))
    }

    /// Get file by ID for a specific tenant
    pub async fn get_file_by_id_for_tenant(
        &self,
        file_id: Uuid,
        tenant_id: Uuid,
    ) -> FileResult<FileMetadata> {
        debug!("Getting file by ID for tenant: {} (tenant: {})", file_id, tenant_id);

        let model = file::Entity::find_by_id(file_id)
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?
            .ok_or_else(|| FileError::NotFound { file_id })?;

        Ok(FileMetadata::from(model))
    }

    /// Get file by content hash
    pub async fn get_file_by_hash(
        &self,
        content_hash: &str,
        tenant_id: Uuid,
    ) -> FileResult<Option<FileMetadata>> {
        debug!("Getting file by hash: {} (tenant: {})", content_hash, tenant_id);

        let model = file::Entity::find()
            .filter(file::Column::ContentHash.eq(content_hash))
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(model.map(FileMetadata::from))
    }

    /// Update file metadata
    pub async fn update_file(&self, metadata: FileMetadata) -> FileResult<FileMetadata> {
        debug!("Updating file: {}", metadata.id);

        // First check if file exists and get current version
        let existing = file::Entity::find_by_id(metadata.id)
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?
            .ok_or_else(|| FileError::NotFound {
                file_id: metadata.id,
            })?;

        // Check optimistic locking
        if existing.version != metadata.version {
            return Err(FileError::ValidationError {
                message: "File has been modified by another process".to_string(),
            });
        }

        let mut active_model: file::ActiveModel = existing.into();

        // Update only changed fields
        active_model.original_name = Set(metadata.original_name);
        active_model.visibility = Set(DbFileVisibility::from(metadata.visibility));
        active_model.metadata = Set(sea_orm::prelude::Json::from(metadata.metadata));
        active_model.tags = Set(sea_orm::prelude::Json::from(metadata.tags));
        active_model.expires_at = Set(metadata.expires_at);
        active_model.version = Set(metadata.version + 1);
        active_model.updated_at = Set(Utc::now());

        let model = active_model
            .update(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        let updated_metadata = FileMetadata::from(model);
        info!("Successfully updated file: {}", updated_metadata.id);
        Ok(updated_metadata)
    }

    /// Update file status
    pub async fn update_file_status(
        &self,
        file_id: Uuid,
        status: FileStatus,
    ) -> FileResult<FileMetadata> {
        debug!("Updating file status: {} -> {:?}", file_id, status);

        let model = file::Entity::find_by_id(file_id)
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?
            .ok_or_else(|| FileError::NotFound { file_id })?;

        let mut active_model: file::ActiveModel = model.into();
        active_model.status = Set(DbFileStatus::from(status));
        active_model.updated_at = Set(Utc::now());

        let updated_model = active_model
            .update(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(FileMetadata::from(updated_model))
    }

    /// Soft delete file
    pub async fn delete_file(&self, file_id: Uuid) -> FileResult<()> {
        debug!("Soft deleting file: {}", file_id);

        let model = file::Entity::find_by_id(file_id)
            .filter(file::Column::DeletedAt.is_null())
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?
            .ok_or_else(|| FileError::NotFound { file_id })?;

        let mut active_model: file::ActiveModel = model.into();
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.status = Set(DbFileStatus::Deleted);

        active_model
            .update(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        info!("Successfully soft deleted file: {}", file_id);
        Ok(())
    }

    /// Hard delete file (permanently remove from database)
    pub async fn hard_delete_file(&self, file_id: Uuid) -> FileResult<()> {
        debug!("Hard deleting file: {}", file_id);

        let result = file::Entity::delete_by_id(file_id)
            .exec(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        if result.rows_affected == 0 {
            return Err(FileError::NotFound { file_id });
        }

        info!("Successfully hard deleted file: {}", file_id);
        Ok(())
    }

    /// List files with pagination and filtering
    pub async fn list_files(
        &self,
        tenant_id: Uuid,
        criteria: FileSearchCriteria,
        pagination: FilePagination,
    ) -> FileResult<FileListResponse> {
        debug!("Listing files for tenant: {} with criteria: {:?}", tenant_id, criteria);

        let mut query = file::Entity::find()
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null());

        // Apply search criteria
        if let Some(filename) = &criteria.filename {
            query = query.filter(file::Column::OriginalName.like(&format!("%{}%", filename)));
        }

        if let Some(mime_type) = &criteria.mime_type {
            query = query.filter(file::Column::MimeType.eq(mime_type));
        }

        if let Some(extension) = &criteria.extension {
            query = query.filter(file::Column::Extension.eq(extension));
        }

        if let Some(status) = criteria.status {
            query = query.filter(file::Column::Status.eq(DbFileStatus::from(status)));
        }

        if let Some(visibility) = criteria.visibility {
            query = query.filter(file::Column::Visibility.eq(DbFileVisibility::from(visibility)));
        }

        if let Some(uploaded_by) = criteria.uploaded_by {
            query = query.filter(file::Column::UploadedBy.eq(uploaded_by));
        }

        if let Some(size_min) = criteria.size_min {
            query = query.filter(file::Column::Size.gte(size_min));
        }

        if let Some(size_max) = criteria.size_max {
            query = query.filter(file::Column::Size.lte(size_max));
        }

        if let Some(created_after) = criteria.created_after {
            query = query.filter(file::Column::CreatedAt.gte(created_after));
        }

        if let Some(created_before) = criteria.created_before {
            query = query.filter(file::Column::CreatedAt.lte(created_before));
        }

        if !criteria.tags.is_empty() {
            // For JSON array contains any of the tags
            for tag in &criteria.tags {
                query = query.filter(
                    Expr::cust_with_values(
                        "JSON_CONTAINS(tags, ?)",
                        [sea_orm::Value::String(Some(Box::new(format!("\"{}\"", tag))))]
                    )
                );
            }
        }

        // Apply sorting
        query = match pagination.sort_by {
            adx_shared_types::file::FileSortField::Name => {
                if matches!(pagination.sort_order, adx_shared_types::file::SortOrder::Asc) {
                    query.order_by_asc(file::Column::OriginalName)
                } else {
                    query.order_by_desc(file::Column::OriginalName)
                }
            }
            adx_shared_types::file::FileSortField::Size => {
                if matches!(pagination.sort_order, adx_shared_types::file::SortOrder::Asc) {
                    query.order_by_asc(file::Column::Size)
                } else {
                    query.order_by_desc(file::Column::Size)
                }
            }
            adx_shared_types::file::FileSortField::CreatedAt => {
                if matches!(pagination.sort_order, adx_shared_types::file::SortOrder::Asc) {
                    query.order_by_asc(file::Column::CreatedAt)
                } else {
                    query.order_by_desc(file::Column::CreatedAt)
                }
            }
            adx_shared_types::file::FileSortField::UpdatedAt => {
                if matches!(pagination.sort_order, adx_shared_types::file::SortOrder::Asc) {
                    query.order_by_asc(file::Column::UpdatedAt)
                } else {
                    query.order_by_desc(file::Column::UpdatedAt)
                }
            }
            adx_shared_types::file::FileSortField::MimeType => {
                if matches!(pagination.sort_order, adx_shared_types::file::SortOrder::Asc) {
                    query.order_by_asc(file::Column::MimeType)
                } else {
                    query.order_by_desc(file::Column::MimeType)
                }
            }
        };

        // Get total count
        let total = query
            .clone()
            .count(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        // Apply pagination
        let files = query
            .paginate(&self.db, pagination.limit as u64)
            .fetch_page(pagination.page as u64)
            .await
            .map_err(Self::convert_db_error)?
            .into_iter()
            .map(FileMetadata::from)
            .collect();

        let total_pages = (total + pagination.limit as u64 - 1) / pagination.limit as u64;
        let has_next = pagination.page < (total_pages as u32).saturating_sub(1);
        let has_prev = pagination.page > 0;

        let response = FileListResponse {
            files,
            total,
            page: pagination.page,
            limit: pagination.limit,
            total_pages: total_pages as u32,
            has_next,
            has_prev,
        };

        debug!("Found {} files out of {} total", response.files.len(), total);
        Ok(response)
    }

    /// Get files by IDs
    pub async fn get_files_by_ids(&self, file_ids: &[Uuid]) -> FileResult<Vec<FileMetadata>> {
        debug!("Getting files by IDs: {:?}", file_ids);

        if file_ids.is_empty() {
            return Ok(Vec::new());
        }

        let models = file::Entity::find()
            .filter(file::Column::Id.is_in(file_ids.iter().cloned()))
            .filter(file::Column::DeletedAt.is_null())
            .all(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(models.into_iter().map(FileMetadata::from).collect())
    }

    /// Get files uploaded by user
    pub async fn get_files_by_user(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        limit: Option<u32>,
    ) -> FileResult<Vec<FileMetadata>> {
        debug!("Getting files by user: {} (tenant: {})", user_id, tenant_id);

        let mut query = file::Entity::find()
            .filter(file::Column::UploadedBy.eq(user_id))
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .order_by_desc(file::Column::CreatedAt);

        if let Some(limit) = limit {
            query = query.limit(limit as u64);
        }

        let models = query
            .all(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(models.into_iter().map(FileMetadata::from).collect())
    }

    /// Get expired files
    pub async fn get_expired_files(&self, limit: Option<u32>) -> FileResult<Vec<FileMetadata>> {
        debug!("Getting expired files");

        let mut query = file::Entity::find()
            .filter(file::Column::ExpiresAt.lt(Utc::now()))
            .filter(file::Column::DeletedAt.is_null())
            .order_by_asc(file::Column::ExpiresAt);

        if let Some(limit) = limit {
            query = query.limit(limit as u64);
        }

        let models = query
            .all(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        debug!("Found {} expired files", models.len());
        Ok(models.into_iter().map(FileMetadata::from).collect())
    }

    /// Get storage usage for tenant
    pub async fn get_tenant_storage_usage(&self, tenant_id: Uuid) -> FileResult<i64> {
        debug!("Getting storage usage for tenant: {}", tenant_id);

        let result = file::Entity::find()
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .select_only()
            .column_as(file::Column::Size.sum(), "total_size")
            .into_tuple::<Option<i64>>()
            .one(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(result.unwrap_or(Some(0)).unwrap_or(0))
    }

    /// Get file count for tenant
    pub async fn get_tenant_file_count(&self, tenant_id: Uuid) -> FileResult<u64> {
        debug!("Getting file count for tenant: {}", tenant_id);

        let count = file::Entity::find()
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .count(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(count)
    }

    /// Cleanup deleted files older than specified days
    pub async fn cleanup_deleted_files(&self, days_old: u32) -> FileResult<u64> {
        debug!("Cleaning up deleted files older than {} days", days_old);

        let cutoff_date = Utc::now() - chrono::Duration::days(days_old as i64);

        let result = file::Entity::delete_many()
            .filter(file::Column::DeletedAt.is_not_null())
            .filter(file::Column::DeletedAt.lt(cutoff_date))
            .exec(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        info!("Cleaned up {} deleted files", result.rows_affected);
        Ok(result.rows_affected)
    }

    /// Check if file exists by hash (for deduplication)
    pub async fn file_exists_by_hash(
        &self,
        content_hash: &str,
        tenant_id: Uuid,
    ) -> FileResult<bool> {
        let count = file::Entity::find()
            .filter(file::Column::ContentHash.eq(content_hash))
            .filter(file::Column::TenantId.eq(tenant_id))
            .filter(file::Column::DeletedAt.is_null())
            .count(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(count > 0)
    }

    /// Batch update file statuses
    pub async fn batch_update_status(
        &self,
        file_ids: &[Uuid],
        status: FileStatus,
    ) -> FileResult<u64> {
        debug!("Batch updating status for {} files to {:?}", file_ids.len(), status);

        if file_ids.is_empty() {
            return Ok(0);
        }

        let result = file::Entity::update_many()
            .col_expr(file::Column::Status, Expr::value(DbFileStatus::from(status)))
            .col_expr(file::Column::UpdatedAt, Expr::value(Utc::now()))
            .filter(file::Column::Id.is_in(file_ids.iter().cloned()))
            .filter(file::Column::DeletedAt.is_null())
            .exec(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        info!("Updated status for {} files", result.rows_affected);
        Ok(result.rows_affected)
    }

    /// Get files by status
    pub async fn get_files_by_status(
        &self,
        status: FileStatus,
        tenant_id: Option<Uuid>,
        limit: Option<u32>,
    ) -> FileResult<Vec<FileMetadata>> {
        debug!("Getting files by status: {:?}", status);

        let mut query = file::Entity::find()
            .filter(file::Column::Status.eq(DbFileStatus::from(status)))
            .filter(file::Column::DeletedAt.is_null());

        if let Some(tenant_id) = tenant_id {
            query = query.filter(file::Column::TenantId.eq(tenant_id));
        }

        if let Some(limit) = limit {
            query = query.limit(limit as u64);
        }

        let models = query
            .all(&self.db)
            .await
            .map_err(Self::convert_db_error)?;

        Ok(models.into_iter().map(FileMetadata::from).collect())
    }

    /// Execute in transaction
    pub async fn execute_in_transaction<F, R>(&self, f: F) -> FileResult<R>
    where
        F: for<'a> FnOnce(
            &'a DatabaseConnection,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = FileResult<R>> + Send + 'a>,
        > + Send,
        R: Send,
    {
        let txn = self
            .db
            .begin()
            .await
            .map_err(Self::convert_db_error)?;

        match f(&txn).await {
            Ok(result) => {
                txn.commit().await.map_err(Self::convert_db_error)?;
                Ok(result)
            }
            Err(err) => {
                txn.rollback().await.map_err(Self::convert_db_error)?;
                Err(err)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use sea_orm::{Database, DatabaseBackend, MockDatabase, MockExecResult};

    #[tokio::test]
    async fn test_create_file() {
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_exec_results([MockExecResult {
                last_insert_id: 1,
                rows_affected: 1,
            }])
            .into_connection();

        let repo = FileRepository::new(db);

        let metadata = FileMetadata {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            uploaded_by: Uuid::new_v4(),
            original_name: "test.txt".to_string(),
            storage_name: "test_123.txt".to_string(),
            storage_path: "/files/test_123.txt".to_string(),
            storage_provider: StorageProvider::Local,
            size: 1024,
            mime_type: "text/plain".to_string(),
            extension: Some("txt".to_string()),
            content_hash: "abc123".to_string(),
            status: FileStatus::Pending,
            visibility: FileVisibility::Private,
            metadata: HashMap::new(),
            tags: Vec::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: None,
            version: 1,
        };

        // This test would need proper mock setup to work fully
        // For now it demonstrates the structure
    }
}
