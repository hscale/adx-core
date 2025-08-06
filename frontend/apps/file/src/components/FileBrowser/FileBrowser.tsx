/**
 * ADX CORE - File Browser Component
 * Main file browser interface with grid/list views, search, and file operations
 */

import React, { useState, useMemo, useCallback } from 'react'
import {
  Upload,
  Download,
  Share2,
  Trash2,
  Copy,
  Move,
  FolderPlus,
  Search,
  Filter,
  Grid3X3,
  List,
  SortAsc,
  SortDesc,
  Eye,
  Edit,
  MoreHorizontal,
  Folder,
  File,
  Image,
  Video,
  Music,
  FileText,
  Archive,
  Code,
  ChevronRight
} from 'lucide-react'
import { Button, Input, Card } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import * as ContextMenu from '@radix-ui/react-context-menu'
import * as Dialog from '@radix-ui/react-dialog'
import { formatDistanceToNow } from 'date-fns'
import {
  FileItem,
  FileType,
  ViewMode,
  FileSortField,
  SortOrder,
  FileSearchParams,
  BreadcrumbItem
} from '../../types/file'

interface FileBrowserProps {
  files: FileItem[]
  folders: FileItem[]
  currentPath: string
  breadcrumbs: BreadcrumbItem[]
  selectedFiles: string[]
  viewMode: ViewMode
  loading?: boolean
  onFileSelect: (fileId: string, isMultiple?: boolean) => void
  onFolderOpen: (folderId: string) => void
  onNavigate: (path: string) => void
  onUpload: (files: FileList, targetPath: string) => void
  onCreateFolder: (name: string, parentPath: string) => void
  onFileAction: (action: string, fileIds: string[]) => void
  onViewModeChange: (mode: ViewMode) => void
  onSort: (field: FileSortField, order: SortOrder) => void
  sortBy: FileSortField
  sortOrder: SortOrder
}

const fileTypeIcons = {
  [FileType.FOLDER]: Folder,
  image: Image,
  video: Video,
  audio: Music,
  document: FileText,
  archive: Archive,
  code: Code,
  default: File
}

const getFileTypeFromMimeType = (mimeType: string): string => {
  if (mimeType.startsWith('image/')) return 'image'
  if (mimeType.startsWith('video/')) return 'video'
  if (mimeType.startsWith('audio/')) return 'audio'
  if (mimeType.includes('pdf') || mimeType.includes('document')) return 'document'
  if (mimeType.includes('zip') || mimeType.includes('compressed')) return 'archive'
  if (mimeType.includes('javascript') || mimeType.includes('json')) return 'code'
  return 'default'
}

const formatFileSize = (bytes: number): string => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(2))} ${sizes[i]}`
}

export function FileBrowser({
  files,
  folders,
  currentPath,
  breadcrumbs,
  selectedFiles,
  viewMode,
  loading = false,
  onFileSelect,
  onFolderOpen,
  onNavigate,
  onUpload,
  onCreateFolder,
  onFileAction,
  onViewModeChange,
  onSort,
  sortBy,
  sortOrder
}: FileBrowserProps) {
  const [searchQuery, setSearchQuery] = useState('')
  const [showCreateFolder, setShowCreateFolder] = useState(false)
  const [newFolderName, setNewFolderName] = useState('')
  const [dragOver, setDragOver] = useState(false)

  // Combine and filter items
  const allItems = useMemo(() => {
    const items = [...folders, ...files]
    if (!searchQuery.trim()) return items

    return items.filter(item =>
      item.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      item.tags.some(tag => tag.toLowerCase().includes(searchQuery.toLowerCase()))
    )
  }, [folders, files, searchQuery])

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setDragOver(true)
  }, [])

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setDragOver(false)
  }, [])

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault()
    setDragOver(false)

    const files = e.dataTransfer.files
    if (files.length > 0) {
      onUpload(files, currentPath)
    }
  }, [onUpload, currentPath])

  const handleCreateFolder = () => {
    if (newFolderName.trim()) {
      onCreateFolder(newFolderName.trim(), currentPath)
      setNewFolderName('')
      setShowCreateFolder(false)
    }
  }

  const renderFileIcon = (item: FileItem) => {
    const IconComponent = item.type === FileType.FOLDER
      ? fileTypeIcons[FileType.FOLDER]
      : fileTypeIcons[getFileTypeFromMimeType(item.mimeType)] || fileTypeIcons.default

    return <IconComponent className="h-5 w-5" />
  }

  const renderFileActions = (item: FileItem) => (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger asChild>
        <Button variant="ghost" size="sm">
          <MoreHorizontal className="h-4 w-4" />
        </Button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content className="min-w-[160px] bg-white rounded-md border shadow-lg p-1">
          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('preview', [item.id])}
          >
            <Eye className="h-4 w-4" />
            Preview
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('download', [item.id])}
          >
            <Download className="h-4 w-4" />
            Download
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('share', [item.id])}
          >
            <Share2 className="h-4 w-4" />
            Share
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="h-px bg-gray-200 my-1" />

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('rename', [item.id])}
          >
            <Edit className="h-4 w-4" />
            Rename
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('copy', [item.id])}
          >
            <Copy className="h-4 w-4" />
            Copy
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => onFileAction('move', [item.id])}
          >
            <Move className="h-4 w-4" />
            Move
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="h-px bg-gray-200 my-1" />

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-red-50 text-red-600 rounded"
            onClick={() => onFileAction('delete', [item.id])}
          >
            <Trash2 className="h-4 w-4" />
            Delete
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  )

  const renderBreadcrumbs = () => (
    <nav className="flex items-center space-x-1 text-sm text-gray-500 mb-4">
      {breadcrumbs.map((crumb, index) => (
        <React.Fragment key={crumb.id}>
          <button
            onClick={() => onNavigate(crumb.path)}
            className="hover:text-gray-700 hover:underline"
          >
            {crumb.name}
          </button>
          {index < breadcrumbs.length - 1 && (
            <ChevronRight className="h-4 w-4" />
          )}
        </React.Fragment>
      ))}
    </nav>
  )

  const renderGridView = () => (
    <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 gap-4">
      {allItems.map(item => (
        <ContextMenu.Root key={item.id}>
          <ContextMenu.Trigger asChild>
            <Card
              className={cn(
                'p-4 cursor-pointer hover:border-blue-300 transition-colors',
                selectedFiles.includes(item.id) && 'border-blue-500 bg-blue-50'
              )}
              onClick={(e) => {
                e.preventDefault()
                if (item.type === FileType.FOLDER) {
                  onFolderOpen(item.id)
                } else {
                  onFileSelect(item.id, e.ctrlKey || e.metaKey)
                }
              }}
            >
              <div className="flex flex-col items-center text-center space-y-2">
                <div className="text-gray-600">
                  {renderFileIcon(item)}
                </div>
                <div className="w-full">
                  <h4 className="text-sm font-medium truncate" title={item.name}>
                    {item.name}
                  </h4>
                  {item.type !== FileType.FOLDER && (
                    <p className="text-xs text-gray-500">
                      {formatFileSize(item.size)}
                    </p>
                  )}
                </div>
              </div>
            </Card>
          </ContextMenu.Trigger>
          <ContextMenu.Portal>
            <ContextMenu.Content className="min-w-[160px] bg-white rounded-md border shadow-lg p-1">
              {/* Context menu items similar to dropdown menu */}
            </ContextMenu.Content>
          </ContextMenu.Portal>
        </ContextMenu.Root>
      ))}
    </div>
  )

  const renderListView = () => (
    <div className="bg-white rounded-lg border">
      <div className="grid grid-cols-12 gap-4 p-3 border-b bg-gray-50 text-sm font-medium text-gray-700">
        <div className="col-span-5 flex items-center gap-2">
          <button
            onClick={() => onSort(FileSortField.NAME, sortOrder === SortOrder.ASC ? SortOrder.DESC : SortOrder.ASC)}
            className="flex items-center gap-1 hover:text-gray-900"
          >
            Name
            {sortBy === FileSortField.NAME && (
              sortOrder === SortOrder.ASC ? <SortAsc className="h-3 w-3" /> : <SortDesc className="h-3 w-3" />
            )}
          </button>
        </div>
        <div className="col-span-2 text-center">Size</div>
        <div className="col-span-2 text-center">Type</div>
        <div className="col-span-2 text-center">Modified</div>
        <div className="col-span-1 text-center">Actions</div>
      </div>

      <div className="divide-y">
        {allItems.map(item => (
          <div
            key={item.id}
            className={cn(
              'grid grid-cols-12 gap-4 p-3 hover:bg-gray-50 cursor-pointer',
              selectedFiles.includes(item.id) && 'bg-blue-50'
            )}
            onClick={(e) => {
              if (item.type === FileType.FOLDER) {
                onFolderOpen(item.id)
              } else {
                onFileSelect(item.id, e.ctrlKey || e.metaKey)
              }
            }}
          >
            <div className="col-span-5 flex items-center gap-3">
              {renderFileIcon(item)}
              <span className="truncate font-medium">{item.name}</span>
            </div>
            <div className="col-span-2 text-center text-sm text-gray-600">
              {item.type === FileType.FOLDER ? '-' : formatFileSize(item.size)}
            </div>
            <div className="col-span-2 text-center text-sm text-gray-600">
              {item.type === FileType.FOLDER ? 'Folder' : item.extension.toUpperCase()}
            </div>
            <div className="col-span-2 text-center text-sm text-gray-600">
              {formatDistanceToNow(new Date(item.updatedAt), { addSuffix: true })}
            </div>
            <div className="col-span-1 flex justify-center" onClick={(e) => e.stopPropagation()}>
              {renderFileActions(item)}
            </div>
          </div>
        ))}
      </div>
    </div>
  )

  return (
    <div
      className={cn(
        'space-y-4',
        dragOver && 'ring-2 ring-blue-500 ring-opacity-50'
      )}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      {/* Toolbar */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              onClick={() => setShowCreateFolder(true)}
            >
              <FolderPlus className="h-4 w-4 mr-2" />
              New Folder
            </Button>

            <Button
              variant="outline"
              size="sm"
              onClick={() => document.getElementById('file-upload')?.click()}
            >
              <Upload className="h-4 w-4 mr-2" />
              Upload
            </Button>

            <input
              id="file-upload"
              type="file"
              multiple
              hidden
              onChange={(e) => {
                if (e.target.files) {
                  onUpload(e.target.files, currentPath)
                  e.target.value = ''
                }
              }}
            />
          </div>

          {/* Selected files actions */}
          {selectedFiles.length > 0 && (
            <div className="flex items-center gap-2 pl-4 border-l">
              <span className="text-sm text-gray-600">
                {selectedFiles.length} selected
              </span>
              <Button variant="outline" size="sm" onClick={() => onFileAction('download', selectedFiles)}>
                <Download className="h-4 w-4" />
              </Button>
              <Button variant="outline" size="sm" onClick={() => onFileAction('delete', selectedFiles)}>
                <Trash2 className="h-4 w-4" />
              </Button>
            </div>
          )}
        </div>

        <div className="flex items-center gap-4">
          {/* Search */}
          <div className="relative">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-gray-400" />
            <Input
              placeholder="Search files..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="pl-10 w-64"
            />
          </div>

          {/* View mode toggle */}
          <div className="flex items-center border rounded">
            <Button
              variant={viewMode === ViewMode.GRID ? 'default' : 'ghost'}
              size="sm"
              onClick={() => onViewModeChange(ViewMode.GRID)}
            >
              <Grid3X3 className="h-4 w-4" />
            </Button>
            <Button
              variant={viewMode === ViewMode.LIST ? 'default' : 'ghost'}
              size="sm"
              onClick={() => onViewModeChange(ViewMode.LIST)}
            >
              <List className="h-4 w-4" />
            </Button>
          </div>
        </div>
      </div>

      {/* Breadcrumbs */}
      {renderBreadcrumbs()}

      {/* File listing */}
      {loading ? (
        <div className="flex items-center justify-center h-64">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500"></div>
          <span className="ml-3">Loading files...</span>
        </div>
      ) : allItems.length === 0 ? (
        <div className="text-center py-12">
          <Folder className="h-12 w-12 text-gray-400 mx-auto mb-4" />
          <h3 className="text-lg font-medium text-gray-900 mb-2">No files</h3>
          <p className="text-gray-500">
            {searchQuery ? 'No files match your search' : 'This folder is empty'}
          </p>
        </div>
      ) : viewMode === ViewMode.GRID ? (
        renderGridView()
      ) : (
        renderListView()
      )}

      {/* Create Folder Dialog */}
      <Dialog.Root open={showCreateFolder} onOpenChange={setShowCreateFolder}>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 bg-black/50 z-50" />
          <Dialog.Content className="fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-white rounded-lg shadow-lg p-6 w-96 z-50">
            <Dialog.Title className="text-lg font-medium mb-4">Create New Folder</Dialog.Title>
            <div className="space-y-4">
              <Input
                placeholder="Folder name"
                value={newFolderName}
                onChange={(e) => setNewFolderName(e.target.value)}
                onKeyPress={(e) => e.key === 'Enter' && handleCreateFolder()}
                autoFocus
              />
            </div>
            <div className="flex justify-end gap-2 mt-6">
              <Button variant="outline" onClick={() => setShowCreateFolder(false)}>
                Cancel
              </Button>
              <Button onClick={handleCreateFolder} disabled={!newFolderName.trim()}>
                Create
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>

      {/* Drag overlay */}
      {dragOver && (
        <div className="fixed inset-0 bg-blue-500 bg-opacity-20 flex items-center justify-center z-40">
          <div className="bg-white p-8 rounded-lg shadow-lg">
            <Upload className="h-12 w-12 mx-auto text-blue-500 mb-4" />
            <p className="text-lg font-medium text-center">Drop files to upload</p>
          </div>
        </div>
      )}
    </div>
  )
}

export default FileBrowser
