/**
 * ADX CORE - File Management Types
 * Type definitions for file management system
 */

// Base file types
export interface FileItem {
  id: string
  name: string
  path: string
  type: FileType
  size: number
  mimeType: string
  extension: string
  parentId?: string
  tenantId: string
  createdAt: string
  updatedAt: string
  createdBy: string
  modifiedBy: string
  tags: string[]
  metadata: FileMetadata
  permissions: FilePermissions
  versions: FileVersion[]
  checksum: string
  isDeleted: boolean
  deletedAt?: string
}

export enum FileType {
  FILE = 'FILE',
  FOLDER = 'FOLDER',
  LINK = 'LINK'
}

export interface FileMetadata {
  width?: number
  height?: number
  duration?: number
  pages?: number
  encoding?: string
  language?: string
  author?: string
  title?: string
  description?: string
  keywords?: string[]
  customFields: Record<string, any>
}

export interface FilePermissions {
  canRead: boolean
  canWrite: boolean
  canDelete: boolean
  canShare: boolean
  canDownload: boolean
  owner: string
  sharedWith: SharedPermission[]
  isPublic: boolean
  publicUrl?: string
  expiresAt?: string
}

export interface SharedPermission {
  userId?: string
  email?: string
  role: string
  permissions: {
    read: boolean
    write: boolean
    delete: boolean
    share: boolean
    download: boolean
  }
  grantedAt: string
  grantedBy: string
  expiresAt?: string
}

export interface FileVersion {
  id: string
  version: number
  size: number
  checksum: string
  createdAt: string
  createdBy: string
  comment?: string
  isActive: boolean
  downloadUrl: string
}

// Upload types
export interface FileUpload {
  id: string
  file: File
  status: UploadStatus
  progress: number
  speed: number
  estimatedTime: number
  error?: string
  uploadedSize: number
  startedAt: string
  completedAt?: string
  targetPath: string
  overwriteExisting: boolean
  chunkSize: number
  totalChunks: number
  uploadedChunks: number
  resumable: boolean
  metadata?: Partial<FileMetadata>
  tags?: string[]
}

export enum UploadStatus {
  PENDING = 'PENDING',
  UPLOADING = 'UPLOADING',
  PAUSED = 'PAUSED',
  COMPLETED = 'COMPLETED',
  FAILED = 'FAILED',
  CANCELED = 'CANCELED'
}

export interface UploadChunk {
  chunkNumber: number
  offset: number
  size: number
  data: Blob
  checksum: string
}

export interface UploadProgress {
  uploadId: string
  totalSize: number
  uploadedSize: number
  progress: number
  speed: number
  estimatedTime: number
  status: UploadStatus
}

// Search and filter types
export interface FileSearchParams {
  query?: string
  path?: string
  type?: FileType[]
  mimeType?: string[]
  tags?: string[]
  sizeMin?: number
  sizeMax?: number
  dateRange?: DateRange
  createdBy?: string[]
  sortBy?: FileSortField
  sortOrder?: SortOrder
  page?: number
  limit?: number
  includeDeleted?: boolean
}

export interface DateRange {
  start: string
  end: string
}

export enum FileSortField {
  NAME = 'name',
  SIZE = 'size',
  CREATED_AT = 'createdAt',
  UPDATED_AT = 'updatedAt',
  TYPE = 'type',
  EXTENSION = 'extension'
}

export enum SortOrder {
  ASC = 'asc',
  DESC = 'desc'
}

// File browser types
export interface FileBrowserState {
  currentPath: string
  selectedFiles: string[]
  viewMode: ViewMode
  sortBy: FileSortField
  sortOrder: SortOrder
  showHidden: boolean
  clipboardItems: ClipboardItem[]
  clipboardOperation?: ClipboardOperation
}

export enum ViewMode {
  LIST = 'LIST',
  GRID = 'GRID',
  TREE = 'TREE'
}

export interface ClipboardItem {
  fileId: string
  name: string
  type: FileType
}

export enum ClipboardOperation {
  CUT = 'CUT',
  COPY = 'COPY'
}

// File operations
export interface FileOperation {
  id: string
  type: FileOperationType
  status: OperationStatus
  progress: number
  sourceFiles: string[]
  targetPath?: string
  newName?: string
  error?: string
  startedAt: string
  completedAt?: string
  totalItems: number
  processedItems: number
}

export enum FileOperationType {
  COPY = 'COPY',
  MOVE = 'MOVE',
  DELETE = 'DELETE',
  RENAME = 'RENAME',
  COMPRESS = 'COMPRESS',
  EXTRACT = 'EXTRACT',
  CONVERT = 'CONVERT'
}

export enum OperationStatus {
  PENDING = 'PENDING',
  RUNNING = 'RUNNING',
  COMPLETED = 'COMPLETED',
  FAILED = 'FAILED',
  CANCELED = 'CANCELED'
}

// Share types
export interface ShareLink {
  id: string
  fileId: string
  fileName: string
  url: string
  token: string
  permissions: SharePermissions
  password?: string
  expiresAt?: string
  downloadLimit?: number
  downloadCount: number
  isActive: boolean
  createdAt: string
  createdBy: string
  lastAccessedAt?: string
  accessLog: ShareAccess[]
}

export interface SharePermissions {
  canView: boolean
  canDownload: boolean
  canUpload: boolean
  canComment: boolean
}

export interface ShareAccess {
  accessedAt: string
  ipAddress: string
  userAgent: string
  userId?: string
  action: ShareAction
}

export enum ShareAction {
  VIEW = 'VIEW',
  DOWNLOAD = 'DOWNLOAD',
  UPLOAD = 'UPLOAD',
  COMMENT = 'COMMENT'
}

// Preview types
export interface FilePreview {
  fileId: string
  previewType: PreviewType
  previewUrl: string
  thumbnailUrl?: string
  duration?: number
  pages?: number
  isReady: boolean
  error?: string
  generatedAt: string
}

export enum PreviewType {
  IMAGE = 'IMAGE',
  VIDEO = 'VIDEO',
  AUDIO = 'AUDIO',
  DOCUMENT = 'DOCUMENT',
  PDF = 'PDF',
  TEXT = 'TEXT',
  CODE = 'CODE',
  ARCHIVE = 'ARCHIVE',
  UNSUPPORTED = 'UNSUPPORTED'
}

// Storage types
export interface StorageQuota {
  tenantId: string
  totalQuota: number
  usedSpace: number
  availableSpace: number
  fileCount: number
  folderCount: number
  lastUpdated: string
  quotaByType: Record<string, number>
  usageByType: Record<string, number>
}

export interface StorageStats {
  totalFiles: number
  totalSize: number
  averageFileSize: number
  largestFile: {
    id: string
    name: string
    size: number
  }
  fileTypeDistribution: Array<{
    type: string
    count: number
    size: number
  }>
  uploadTrends: Array<{
    date: string
    count: number
    size: number
  }>
}

// API response types
export interface FileListResponse {
  files: FileItem[]
  folders: FileItem[]
  total: number
  page: number
  limit: number
  hasMore: boolean
  currentPath: string
  breadcrumbs: BreadcrumbItem[]
}

export interface BreadcrumbItem {
  id: string
  name: string
  path: string
}

export interface UploadResponse {
  uploadId: string
  fileId?: string
  status: UploadStatus
  message?: string
  chunkSize: number
  totalChunks: number
}

// Form types
export interface CreateFolderRequest {
  name: string
  parentId?: string
  path: string
  metadata?: Partial<FileMetadata>
  tags?: string[]
}

export interface RenameFileRequest {
  fileId: string
  newName: string
}

export interface MoveFileRequest {
  fileIds: string[]
  targetPath: string
  overwrite?: boolean
}

export interface CopyFileRequest {
  fileIds: string[]
  targetPath: string
  overwrite?: boolean
}

export interface DeleteFileRequest {
  fileIds: string[]
  permanent?: boolean
}

export interface ShareFileRequest {
  fileId: string
  permissions: SharePermissions
  password?: string
  expiresAt?: string
  downloadLimit?: number
  message?: string
  emails?: string[]
}

export interface UpdateFileRequest {
  metadata?: Partial<FileMetadata>
  tags?: string[]
  permissions?: Partial<FilePermissions>
}

// Validation types
export interface FileValidationRule {
  type: 'size' | 'extension' | 'mimeType' | 'name'
  rule: string
  message: string
}

export interface FileValidationResult {
  isValid: boolean
  errors: string[]
  warnings: string[]
}

// Event types
export interface FileEvent {
  type: FileEventType
  fileId: string
  fileName: string
  timestamp: string
  userId: string
  data: any
}

export enum FileEventType {
  FILE_UPLOADED = 'FILE_UPLOADED',
  FILE_DOWNLOADED = 'FILE_DOWNLOADED',
  FILE_DELETED = 'FILE_DELETED',
  FILE_SHARED = 'FILE_SHARED',
  FILE_RENAMED = 'FILE_RENAMED',
  FILE_MOVED = 'FILE_MOVED',
  FILE_COPIED = 'FILE_COPIED',
  FOLDER_CREATED = 'FOLDER_CREATED',
  PERMISSIONS_CHANGED = 'PERMISSIONS_CHANGED'
}

// Utility types
export type FileSize = 'B' | 'KB' | 'MB' | 'GB' | 'TB'

export interface FileTypeConfig {
  extensions: string[]
  mimeTypes: string[]
  icon: string
  color: string
  category: string
  previewSupported: boolean
  maxSize?: number
}

export const FILE_TYPE_CONFIGS: Record<string, FileTypeConfig> = {
  image: {
    extensions: ['.jpg', '.jpeg', '.png', '.gif', '.bmp', '.webp', '.svg'],
    mimeTypes: ['image/*'],
    icon: 'image',
    color: '#10b981',
    category: 'Images',
    previewSupported: true,
    maxSize: 50 * 1024 * 1024 // 50MB
  },
  video: {
    extensions: ['.mp4', '.avi', '.mov', '.wmv', '.flv', '.webm'],
    mimeTypes: ['video/*'],
    icon: 'video',
    color: '#3b82f6',
    category: 'Videos',
    previewSupported: true,
    maxSize: 500 * 1024 * 1024 // 500MB
  },
  audio: {
    extensions: ['.mp3', '.wav', '.flac', '.aac', '.ogg'],
    mimeTypes: ['audio/*'],
    icon: 'audio',
    color: '#8b5cf6',
    category: 'Audio',
    previewSupported: true
  },
  document: {
    extensions: ['.doc', '.docx', '.pdf', '.txt', '.rtf'],
    mimeTypes: ['application/pdf', 'application/msword', 'text/*'],
    icon: 'file-text',
    color: '#ef4444',
    category: 'Documents',
    previewSupported: true
  },
  spreadsheet: {
    extensions: ['.xls', '.xlsx', '.csv'],
    mimeTypes: ['application/vnd.ms-excel', 'text/csv'],
    icon: 'sheet',
    color: '#10b981',
    category: 'Spreadsheets',
    previewSupported: false
  },
  presentation: {
    extensions: ['.ppt', '.pptx'],
    mimeTypes: ['application/vnd.ms-powerpoint'],
    icon: 'presentation',
    color: '#f59e0b',
    category: 'Presentations',
    previewSupported: false
  },
  archive: {
    extensions: ['.zip', '.rar', '.7z', '.tar', '.gz'],
    mimeTypes: ['application/zip', 'application/x-rar-compressed'],
    icon: 'archive',
    color: '#6b7280',
    category: 'Archives',
    previewSupported: false
  },
  code: {
    extensions: ['.js', '.ts', '.html', '.css', '.py', '.java', '.cpp', '.c'],
    mimeTypes: ['text/javascript', 'text/html', 'text/css'],
    icon: 'code',
    color: '#059669',
    category: 'Code',
    previewSupported: true
  }
}
