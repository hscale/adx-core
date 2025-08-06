/**
 * ADX CORE - Files Page
 * Main page for file management and browsing
 */

import React, { useState } from 'react'
import { Upload, FolderPlus, Download, Share2, Trash2 } from 'lucide-react'
import { Button, Card } from '@adx-core/ui-components'
import FileBrowser from '../components/FileBrowser/FileBrowser'
import {
  FileItem,
  FileType,
  ViewMode,
  FileSortField,
  SortOrder,
  BreadcrumbItem
} from '../types/file'

export function FilesPage() {
  const [selectedFiles, setSelectedFiles] = useState<string[]>([])
  const [viewMode, setViewMode] = useState<ViewMode>(ViewMode.GRID)
  const [sortBy, setSortBy] = useState<FileSortField>(FileSortField.NAME)
  const [sortOrder, setSortOrder] = useState<SortOrder>(SortOrder.ASC)
  const [currentPath, setCurrentPath] = useState('/')

  // Mock data - in real app this would come from API
  const mockFiles: FileItem[] = [
    {
      id: '1',
      name: 'Document.pdf',
      path: '/Document.pdf',
      type: FileType.FILE,
      size: 1024000,
      mimeType: 'application/pdf',
      extension: '.pdf',
      tenantId: 'tenant1',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
      createdBy: 'user1',
      modifiedBy: 'user1',
      tags: ['document', 'important'],
      metadata: {},
      permissions: {
        canRead: true,
        canWrite: true,
        canDelete: true,
        canShare: true,
        canDownload: true,
        owner: 'user1',
        sharedWith: [],
        isPublic: false
      },
      versions: [],
      checksum: 'abc123',
      isDeleted: false
    }
  ]

  const mockFolders: FileItem[] = [
    {
      id: '2',
      name: 'Documents',
      path: '/Documents',
      type: FileType.FOLDER,
      size: 0,
      mimeType: 'application/folder',
      extension: '',
      tenantId: 'tenant1',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
      createdBy: 'user1',
      modifiedBy: 'user1',
      tags: [],
      metadata: {},
      permissions: {
        canRead: true,
        canWrite: true,
        canDelete: true,
        canShare: true,
        canDownload: false,
        owner: 'user1',
        sharedWith: [],
        isPublic: false
      },
      versions: [],
      checksum: '',
      isDeleted: false
    }
  ]

  const mockBreadcrumbs: BreadcrumbItem[] = [
    { id: 'root', name: 'Home', path: '/' }
  ]

  const handleFileSelect = (fileId: string, isMultiple = false) => {
    if (isMultiple) {
      setSelectedFiles(prev =>
        prev.includes(fileId)
          ? prev.filter(id => id !== fileId)
          : [...prev, fileId]
      )
    } else {
      setSelectedFiles([fileId])
    }
  }

  const handleFolderOpen = (folderId: string) => {
    // Navigate to folder
    console.log('Opening folder:', folderId)
  }

  const handleNavigate = (path: string) => {
    setCurrentPath(path)
  }

  const handleUpload = (files: FileList, targetPath: string) => {
    console.log('Uploading files:', files, 'to path:', targetPath)
  }

  const handleCreateFolder = (name: string, parentPath: string) => {
    console.log('Creating folder:', name, 'in path:', parentPath)
  }

  const handleFileAction = (action: string, fileIds: string[]) => {
    console.log('File action:', action, 'on files:', fileIds)
  }

  const handleSort = (field: FileSortField, order: SortOrder) => {
    setSortBy(field)
    setSortOrder(order)
  }

  return (
    <div className="space-y-6">
      {/* Page Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Files</h1>
          <p className="text-gray-600">Manage your files and folders</p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline">
            <Download className="h-4 w-4 mr-2" />
            Download
          </Button>
          <Button variant="outline">
            <Share2 className="h-4 w-4 mr-2" />
            Share
          </Button>
        </div>
      </div>

      {/* Storage Stats */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Total Files</p>
              <p className="text-2xl font-semibold">1,234</p>
            </div>
            <Upload className="h-8 w-8 text-blue-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Storage Used</p>
              <p className="text-2xl font-semibold">2.3 GB</p>
            </div>
            <FolderPlus className="h-8 w-8 text-green-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Shared Files</p>
              <p className="text-2xl font-semibold">45</p>
            </div>
            <Share2 className="h-8 w-8 text-purple-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Recent Uploads</p>
              <p className="text-2xl font-semibold">12</p>
            </div>
            <Trash2 className="h-8 w-8 text-red-500" />
          </div>
        </Card>
      </div>

      {/* File Browser */}
      <FileBrowser
        files={mockFiles}
        folders={mockFolders}
        currentPath={currentPath}
        breadcrumbs={mockBreadcrumbs}
        selectedFiles={selectedFiles}
        viewMode={viewMode}
        loading={false}
        onFileSelect={handleFileSelect}
        onFolderOpen={handleFolderOpen}
        onNavigate={handleNavigate}
        onUpload={handleUpload}
        onCreateFolder={handleCreateFolder}
        onFileAction={handleFileAction}
        onViewModeChange={setViewMode}
        onSort={handleSort}
        sortBy={sortBy}
        sortOrder={sortOrder}
      />
    </div>
  )
}

export default FilesPage
