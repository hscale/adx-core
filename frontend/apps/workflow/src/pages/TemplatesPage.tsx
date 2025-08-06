/**
 * ADX CORE - Templates Page
 * Page for managing workflow templates and creating workflows from templates
 */

import React, { useState } from 'react'
import { Plus, Download, Upload, Search, Filter, Star, Globe, Lock } from 'lucide-react'
import { Button, Card } from '@adx-core/ui-components'
import TemplateManager from '../components/TemplateManager'
import { WorkflowTemplate, CreateWorkflowRequest } from '../types/workflow'
import { useCreateWorkflow } from '../hooks/useWorkflows'

export function TemplatesPage() {
  const [selectedTemplate, setSelectedTemplate] = useState<WorkflowTemplate | null>(null)
  const [showCreateDialog, setShowCreateDialog] = useState(false)
  const [showTemplateDetails, setShowTemplateDetails] = useState(false)

  const createWorkflow = useCreateWorkflow()

  const handleTemplateSelect = (template: WorkflowTemplate) => {
    setSelectedTemplate(template)
    setShowTemplateDetails(true)
  }

  const handleCreateFromTemplate = async (templateId: string, data: CreateWorkflowRequest) => {
    try {
      await createWorkflow.mutateAsync(data)
      // Could navigate to workflows page or show success message
    } catch (error) {
      console.error('Failed to create workflow from template:', error)
    }
  }

  const handleCreateTemplate = () => {
    setShowCreateDialog(true)
  }

  const handleCloseDetails = () => {
    setShowTemplateDetails(false)
    setSelectedTemplate(null)
  }

  if (showTemplateDetails && selectedTemplate) {
    return (
      <div className="space-y-6">
        {/* Page Header */}
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-gray-900">Template Details</h1>
            <p className="text-gray-600">View and use workflow template</p>
          </div>
          <Button variant="outline" onClick={handleCloseDetails}>
            Back to Templates
          </Button>
        </div>

        {/* Template Details */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* Main Content */}
          <div className="lg:col-span-2 space-y-6">
            <Card className="p-6">
              <div className="flex items-start justify-between mb-4">
                <div className="flex-1">
                  <div className="flex items-center gap-3 mb-2">
                    <h2 className="text-xl font-semibold">{selectedTemplate.name}</h2>
                    {selectedTemplate.isPublic ? (
                      <Globe className="h-5 w-5 text-green-500" title="Public template" />
                    ) : (
                      <Lock className="h-5 w-5 text-gray-400" title="Private template" />
                    )}
                  </div>
                  <p className="text-gray-600 mb-4">{selectedTemplate.description}</p>

                  {/* Rating */}
                  <div className="flex items-center gap-2 mb-4">
                    <div className="flex items-center gap-1">
                      {[1, 2, 3, 4, 5].map(star => (
                        <Star
                          key={star}
                          className={`h-4 w-4 ${
                            star <= selectedTemplate.rating
                              ? 'fill-yellow-400 text-yellow-400'
                              : 'text-gray-300'
                          }`}
                        />
                      ))}
                    </div>
                    <span className="text-sm text-gray-500">
                      ({selectedTemplate.reviewCount} reviews)
                    </span>
                  </div>

                  {/* Tags */}
                  {selectedTemplate.tags.length > 0 && (
                    <div className="flex flex-wrap gap-2 mb-4">
                      {selectedTemplate.tags.map(tag => (
                        <span
                          key={tag}
                          className="inline-block px-2 py-1 bg-gray-100 text-gray-700 text-xs rounded-full"
                        >
                          {tag}
                        </span>
                      ))}
                    </div>
                  )}
                </div>
              </div>

              {/* Template Definition */}
              <div className="space-y-4">
                <h3 className="text-lg font-medium">Template Definition</h3>
                <div className="bg-gray-50 p-4 rounded-lg">
                  <pre className="text-sm overflow-auto max-h-96">
                    {JSON.stringify(selectedTemplate.definition, null, 2)}
                  </pre>
                </div>
              </div>

              {/* Parameters */}
              {selectedTemplate.parameters.length > 0 && (
                <div className="space-y-4 mt-6">
                  <h3 className="text-lg font-medium">Parameters</h3>
                  <div className="space-y-3">
                    {selectedTemplate.parameters.map(param => (
                      <div key={param.name} className="border rounded-lg p-3">
                        <div className="flex items-center justify-between mb-2">
                          <span className="font-medium">{param.name}</span>
                          <span className="text-xs bg-gray-100 px-2 py-1 rounded">
                            {param.type}
                          </span>
                        </div>
                        <p className="text-sm text-gray-600 mb-2">{param.description}</p>
                        <div className="flex items-center gap-4 text-xs text-gray-500">
                          <span>Required: {param.required ? 'Yes' : 'No'}</span>
                          {param.defaultValue && (
                            <span>Default: {JSON.stringify(param.defaultValue)}</span>
                          )}
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </Card>
          </div>

          {/* Sidebar */}
          <div className="space-y-6">
            {/* Template Info */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Template Info</h3>
              <div className="space-y-3">
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Category</span>
                  <span className="text-sm font-medium">{selectedTemplate.category}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Version</span>
                  <span className="text-sm font-medium">{selectedTemplate.version}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Created</span>
                  <span className="text-sm font-medium">
                    {new Date(selectedTemplate.createdAt).toLocaleDateString()}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Updated</span>
                  <span className="text-sm font-medium">
                    {new Date(selectedTemplate.updatedAt).toLocaleDateString()}
                  </span>
                </div>
              </div>
            </Card>

            {/* Usage Stats */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Usage Statistics</h3>
              <div className="space-y-3">
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Total Instances</span>
                  <span className="text-sm font-medium">
                    {selectedTemplate.usage.totalInstances}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Active Instances</span>
                  <span className="text-sm font-medium">
                    {selectedTemplate.usage.activeInstances}
                  </span>
                </div>
                {selectedTemplate.usage.lastUsed && (
                  <div className="flex justify-between">
                    <span className="text-sm text-gray-600">Last Used</span>
                    <span className="text-sm font-medium">
                      {new Date(selectedTemplate.usage.lastUsed).toLocaleDateString()}
                    </span>
                  </div>
                )}
              </div>
            </Card>

            {/* Actions */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Actions</h3>
              <div className="space-y-2">
                <Button
                  className="w-full"
                  onClick={() => {
                    // This would typically open a dialog or navigate to workflow creation
                    console.log('Create workflow from template:', selectedTemplate.id)
                  }}
                >
                  <Plus className="h-4 w-4 mr-2" />
                  Create Workflow
                </Button>
                <Button variant="outline" className="w-full">
                  <Download className="h-4 w-4 mr-2" />
                  Export Template
                </Button>
                <Button variant="outline" className="w-full">
                  <Star className="h-4 w-4 mr-2" />
                  Add to Favorites
                </Button>
              </div>
            </Card>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Page Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Workflow Templates</h1>
          <p className="text-gray-600">Browse and manage reusable workflow templates</p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline">
            <Upload className="h-4 w-4 mr-2" />
            Import Template
          </Button>
          <Button onClick={handleCreateTemplate}>
            <Plus className="h-4 w-4 mr-2" />
            Create Template
          </Button>
        </div>
      </div>

      {/* Template Manager */}
      <TemplateManager
        onTemplateSelect={handleTemplateSelect}
        onCreateFromTemplate={handleCreateFromTemplate}
        onCreateTemplate={handleCreateTemplate}
        selectedTemplateId={selectedTemplate?.id}
        showActions={true}
      />

      {/* Featured Templates Section */}
      <Card className="p-6">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-semibold">Featured Templates</h2>
          <Button variant="outline" size="sm">
            View All
          </Button>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          {/* Featured template cards would go here */}
          <div className="p-4 border rounded-lg">
            <div className="flex items-center gap-2 mb-2">
              <h3 className="font-medium">User Onboarding</h3>
              <Globe className="h-4 w-4 text-green-500" />
            </div>
            <p className="text-sm text-gray-600 mb-3">
              Complete user registration and onboarding workflow
            </p>
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-1">
                {[1, 2, 3, 4, 5].map(star => (
                  <Star key={star} className="h-3 w-3 fill-yellow-400 text-yellow-400" />
                ))}
                <span className="text-xs text-gray-500 ml-1">(24)</span>
              </div>
              <Button size="sm" variant="outline">Use</Button>
            </div>
          </div>

          <div className="p-4 border rounded-lg">
            <div className="flex items-center gap-2 mb-2">
              <h3 className="font-medium">Data Processing</h3>
              <Globe className="h-4 w-4 text-green-500" />
            </div>
            <p className="text-sm text-gray-600 mb-3">
              ETL pipeline for data transformation and validation
            </p>
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-1">
                {[1, 2, 3, 4].map(star => (
                  <Star key={star} className="h-3 w-3 fill-yellow-400 text-yellow-400" />
                ))}
                <Star className="h-3 w-3 text-gray-300" />
                <span className="text-xs text-gray-500 ml-1">(18)</span>
              </div>
              <Button size="sm" variant="outline">Use</Button>
            </div>
          </div>

          <div className="p-4 border rounded-lg">
            <div className="flex items-center gap-2 mb-2">
              <h3 className="font-medium">Notification System</h3>
              <Globe className="h-4 w-4 text-green-500" />
            </div>
            <p className="text-sm text-gray-600 mb-3">
              Multi-channel notification delivery workflow
            </p>
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-1">
                {[1, 2, 3, 4, 5].map(star => (
                  <Star key={star} className="h-3 w-3 fill-yellow-400 text-yellow-400" />
                ))}
                <span className="text-xs text-gray-500 ml-1">(31)</span>
              </div>
              <Button size="sm" variant="outline">Use</Button>
            </div>
          </div>
        </div>
      </Card>
    </div>
  )
}

export default TemplatesPage
