/**
 * ADX CORE - Template Manager Component
 * Manages workflow templates with CRUD operations and template usage
 */

import React, { useState, useMemo } from 'react'
import {
  Plus,
  Search,
  Star,
  Download,
  Upload,
  Copy,
  Edit,
  Trash2,
  Eye,
  Play,
  Filter,
  SortAsc,
  SortDesc,
  Tag,
  Users,
  Calendar,
  TrendingUp,
  FileText,
  Globe,
  Lock,
  MoreHorizontal
} from 'lucide-react'
import { Button, Input, Card, Table } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import * as Dialog from '@radix-ui/react-dialog'
import * as Tabs from '@radix-ui/react-tabs'
import * as Select from '@radix-ui/react-select'
import { formatDistanceToNow } from 'date-fns'
import { useWorkflowTemplates, useWorkflowTemplate } from '../../hooks/useWorkflows'
import {
  WorkflowTemplate,
  TemplateParameter,
  DataType,
  CreateWorkflowRequest
} from '../../types/workflow'

interface TemplateManagerProps {
  onTemplateSelect?: (template: WorkflowTemplate) => void
  onCreateFromTemplate?: (templateId: string, data: CreateWorkflowRequest) => void
  onCreateTemplate?: () => void
  selectedTemplateId?: string
  showActions?: boolean
  compact?: boolean
}

interface CreateFromTemplateFormData {
  name: string
  description: string
  parameters: Record<string, any>
}

export function TemplateManager({
  onTemplateSelect,
  onCreateFromTemplate,
  onCreateTemplate,
  selectedTemplateId,
  showActions = true,
  compact = false
}: TemplateManagerProps) {
  const [searchQuery, setSearchQuery] = useState('')
  const [selectedCategory, setSelectedCategory] = useState<string>('')
  const [showCreateDialog, setShowCreateDialog] = useState(false)
  const [selectedTemplate, setSelectedTemplate] = useState<WorkflowTemplate | null>(null)
  const [createFormData, setCreateFormData] = useState<CreateFromTemplateFormData>({
    name: '',
    description: '',
    parameters: {}
  })

  const { data: templatesData, isLoading, error } = useWorkflowTemplates()
  const templates = templatesData?.templates || []

  // Filter templates based on search and category
  const filteredTemplates = useMemo(() => {
    return templates.filter(template => {
      const matchesSearch = !searchQuery ||
        template.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
        template.description.toLowerCase().includes(searchQuery.toLowerCase()) ||
        template.tags.some(tag => tag.toLowerCase().includes(searchQuery.toLowerCase()))

      const matchesCategory = !selectedCategory || template.category === selectedCategory

      return matchesSearch && matchesCategory
    })
  }, [templates, searchQuery, selectedCategory])

  // Get unique categories
  const categories = useMemo(() => {
    const cats = templates.map(t => t.category).filter(Boolean)
    return Array.from(new Set(cats))
  }, [templates])

  const handleCreateFromTemplate = async () => {
    if (!selectedTemplate || !createFormData.name.trim()) return

    try {
      const workflowData: CreateWorkflowRequest = {
        name: createFormData.name,
        description: createFormData.description,
        templateId: selectedTemplate.id,
        metadata: {
          templateParameters: createFormData.parameters
        }
      }

      await onCreateFromTemplate?.(selectedTemplate.id, workflowData)
      setShowCreateDialog(false)
      setSelectedTemplate(null)
      setCreateFormData({ name: '', description: '', parameters: {} })
    } catch (error) {
      console.error('Failed to create workflow from template:', error)
    }
  }

  const openCreateDialog = (template: WorkflowTemplate) => {
    setSelectedTemplate(template)
    setCreateFormData({
      name: `${template.name} Instance`,
      description: '',
      parameters: template.parameters.reduce((acc, param) => {
        acc[param.name] = param.defaultValue || ''
        return acc
      }, {} as Record<string, any>)
    })
    setShowCreateDialog(true)
  }

  const updateParameterValue = (paramName: string, value: any) => {
    setCreateFormData(prev => ({
      ...prev,
      parameters: {
        ...prev.parameters,
        [paramName]: value
      }
    }))
  }

  const renderParameterInput = (param: TemplateParameter) => {
    const value = createFormData.parameters[param.name] || ''

    switch (param.type) {
      case DataType.BOOLEAN:
        return (
          <select
            className="w-full p-2 border rounded-md text-sm"
            value={value.toString()}
            onChange={(e) => updateParameterValue(param.name, e.target.value === 'true')}
          >
            <option value="true">True</option>
            <option value="false">False</option>
          </select>
        )

      case DataType.NUMBER:
        return (
          <input
            type="number"
            className="w-full p-2 border rounded-md text-sm"
            value={value}
            onChange={(e) => updateParameterValue(param.name, Number(e.target.value))}
            min={param.validation?.min}
            max={param.validation?.max}
          />
        )

      case DataType.DATE:
        return (
          <input
            type="datetime-local"
            className="w-full p-2 border rounded-md text-sm"
            value={value}
            onChange={(e) => updateParameterValue(param.name, e.target.value)}
          />
        )

      default:
        if (param.validation?.options) {
          return (
            <select
              className="w-full p-2 border rounded-md text-sm"
              value={value}
              onChange={(e) => updateParameterValue(param.name, e.target.value)}
            >
              {param.validation.options.map(option => (
                <option key={option} value={option}>{option}</option>
              ))}
            </select>
          )
        }

        return (
          <input
            type="text"
            className="w-full p-2 border rounded-md text-sm"
            value={value}
            onChange={(e) => updateParameterValue(param.name, e.target.value)}
            pattern={param.validation?.pattern}
          />
        )
    }
  }

  const renderTemplateActions = (template: WorkflowTemplate) => (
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
            onClick={() => onTemplateSelect?.(template)}
          >
            <Eye className="h-4 w-4" />
            View Details
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => openCreateDialog(template)}
          >
            <Play className="h-4 w-4" />
            Create Workflow
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
          >
            <Copy className="h-4 w-4" />
            Duplicate Template
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
          >
            <Download className="h-4 w-4" />
            Export Template
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="h-px bg-gray-200 my-1" />

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
          >
            <Edit className="h-4 w-4" />
            Edit Template
          </DropdownMenu.Item>

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-red-50 text-red-600 rounded"
          >
            <Trash2 className="h-4 w-4" />
            Delete Template
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  )

  const renderRatingStars = (rating: number, reviewCount: number) => {
    return (
      <div className="flex items-center gap-1">
        {[1, 2, 3, 4, 5].map(star => (
          <Star
            key={star}
            className={cn(
              'h-3 w-3',
              star <= rating ? 'fill-yellow-400 text-yellow-400' : 'text-gray-300'
            )}
          />
        ))}
        <span className="text-xs text-gray-500 ml-1">({reviewCount})</span>
      </div>
    )
  }

  if (compact) {
    return (
      <div className="space-y-2">
        {filteredTemplates.map(template => (
          <Card
            key={template.id}
            className={cn(
              'p-3 cursor-pointer hover:border-blue-300 transition-colors',
              selectedTemplateId === template.id && 'border-blue-500 bg-blue-50'
            )}
            onClick={() => onTemplateSelect?.(template)}
          >
            <div className="flex items-center justify-between">
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2">
                  <h4 className="text-sm font-medium truncate">{template.name}</h4>
                  {template.isPublic ? (
                    <Globe className="h-3 w-3 text-green-500" />
                  ) : (
                    <Lock className="h-3 w-3 text-gray-400" />
                  )}
                </div>
                <p className="text-xs text-gray-500 truncate">{template.description}</p>
                {renderRatingStars(template.rating, template.reviewCount)}
              </div>
              <div className="flex items-center gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  onClick={(e) => {
                    e.stopPropagation()
                    openCreateDialog(template)
                  }}
                >
                  <Play className="h-3 w-3 mr-1" />
                  Use
                </Button>
              </div>
            </div>
          </Card>
        ))}
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <h2 className="text-xl font-semibold">Workflow Templates</h2>
          <span className="text-sm text-gray-500">
            {filteredTemplates.length} template{filteredTemplates.length !== 1 ? 's' : ''}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline">
            <Upload className="h-4 w-4 mr-2" />
            Import
          </Button>
          {onCreateTemplate && (
            <Button onClick={onCreateTemplate}>
              <Plus className="h-4 w-4 mr-2" />
              Create Template
            </Button>
          )}
        </div>
      </div>

      {/* Search and Filters */}
      <div className="flex items-center gap-4">
        <div className="flex-1 relative">
          <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-gray-400" />
          <Input
            placeholder="Search templates..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="pl-10"
          />
        </div>

        <Select.Root value={selectedCategory} onValueChange={setSelectedCategory}>
          <Select.Trigger className="inline-flex items-center justify-center rounded px-4 py-2 text-sm bg-white border border-gray-300 hover:bg-gray-50">
            <Select.Value placeholder="All Categories" />
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="overflow-hidden bg-white rounded-md border shadow-lg">
              <Select.Item value="" className="flex items-center px-3 py-2 text-sm cursor-pointer hover:bg-gray-50">
                <Select.ItemText>All Categories</Select.ItemText>
              </Select.Item>
              {categories.map(category => (
                <Select.Item key={category} value={category} className="flex items-center px-3 py-2 text-sm cursor-pointer hover:bg-gray-50">
                  <Select.ItemText>{category}</Select.ItemText>
                </Select.Item>
              ))}
            </Select.Content>
          </Select.Portal>
        </Select.Root>
      </div>

      {/* Templates Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {isLoading ? (
          Array.from({ length: 6 }).map((_, index) => (
            <Card key={index} className="p-4 animate-pulse">
              <div className="h-4 bg-gray-200 rounded mb-2"></div>
              <div className="h-3 bg-gray-200 rounded mb-4"></div>
              <div className="flex items-center justify-between">
                <div className="h-3 bg-gray-200 rounded w-20"></div>
                <div className="h-8 bg-gray-200 rounded w-16"></div>
              </div>
            </Card>
          ))
        ) : filteredTemplates.length === 0 ? (
          <div className="col-span-full text-center py-12">
            <FileText className="h-12 w-12 text-gray-400 mx-auto mb-4" />
            <h3 className="text-lg font-medium text-gray-900 mb-2">No Templates Found</h3>
            <p className="text-gray-500">
              {searchQuery || selectedCategory
                ? 'No templates match your search criteria'
                : 'Get started by creating your first template'
              }
            </p>
          </div>
        ) : (
          filteredTemplates.map(template => (
            <Card
              key={template.id}
              className={cn(
                'p-4 cursor-pointer hover:border-blue-300 transition-colors',
                selectedTemplateId === template.id && 'border-blue-500 bg-blue-50'
              )}
              onClick={() => onTemplateSelect?.(template)}
            >
              <div className="space-y-4">
                {/* Header */}
                <div className="flex items-start justify-between">
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <h3 className="font-medium truncate">{template.name}</h3>
                      {template.isPublic ? (
                        <Globe className="h-4 w-4 text-green-500" title="Public template" />
                      ) : (
                        <Lock className="h-4 w-4 text-gray-400" title="Private template" />
                      )}
                    </div>
                    <p className="text-sm text-gray-500 line-clamp-2 mt-1">
                      {template.description}
                    </p>
                  </div>
                  <div onClick={(e) => e.stopPropagation()}>
                    {renderTemplateActions(template)}
                  </div>
                </div>

                {/* Category and Tags */}
                <div className="space-y-2">
                  {template.category && (
                    <span className="inline-block px-2 py-1 bg-blue-100 text-blue-800 text-xs rounded-full">
                      {template.category}
                    </span>
                  )}

                  {template.tags.length > 0 && (
                    <div className="flex flex-wrap gap-1">
                      {template.tags.slice(0, 3).map(tag => (
                        <span
                          key={tag}
                          className="inline-flex items-center px-2 py-0.5 rounded text-xs bg-gray-100 text-gray-700"
                        >
                          <Tag className="h-2 w-2 mr-1" />
                          {tag}
                        </span>
                      ))}
                      {template.tags.length > 3 && (
                        <span className="text-xs text-gray-500">
                          +{template.tags.length - 3} more
                        </span>
                      )}
                    </div>
                  )}
                </div>

                {/* Rating and Usage */}
                <div className="flex items-center justify-between">
                  <div className="space-y-1">
                    {renderRatingStars(template.rating, template.reviewCount)}
                    <div className="flex items-center gap-3 text-xs text-gray-500">
                      <span className="flex items-center gap-1">
                        <Users className="h-3 w-3" />
                        {template.usage.totalInstances} uses
                      </span>
                      <span className="flex items-center gap-1">
                        <TrendingUp className="h-3 w-3" />
                        {template.usage.activeInstances} active
                      </span>
                    </div>
                  </div>
                </div>

                {/* Actions */}
                <div className="flex items-center gap-2 pt-2">
                  <Button
                    variant="outline"
                    size="sm"
                    className="flex-1"
                    onClick={(e) => {
                      e.stopPropagation()
                      openCreateDialog(template)
                    }}
                  >
                    <Play className="h-3 w-3 mr-1" />
                    Use Template
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={(e) => {
                      e.stopPropagation()
                      onTemplateSelect?.(template)
                    }}
                  >
                    <Eye className="h-3 w-3" />
                  </Button>
                </div>

                {/* Last updated */}
                <div className="text-xs text-gray-400 pt-2 border-t">
                  Updated {formatDistanceToNow(new Date(template.updatedAt), { addSuffix: true })}
                </div>
              </div>
            </Card>
          ))
        )}
      </div>

      {/* Create from Template Dialog */}
      <Dialog.Root open={showCreateDialog} onOpenChange={setShowCreateDialog}>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 bg-black/50 z-50" />
          <Dialog.Content className="fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-white rounded-lg shadow-lg w-full max-w-md max-h-[80vh] overflow-auto z-50">
            <div className="p-6">
              <Dialog.Title className="text-lg font-medium mb-4">
                Create Workflow from Template
              </Dialog.Title>

              {selectedTemplate && (
                <div className="space-y-4">
                  {/* Template Info */}
                  <div className="p-3 bg-gray-50 rounded-lg">
                    <h4 className="font-medium">{selectedTemplate.name}</h4>
                    <p className="text-sm text-gray-600">{selectedTemplate.description}</p>
                  </div>

                  {/* Workflow Details */}
                  <div className="space-y-3">
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-1">
                        Workflow Name *
                      </label>
                      <Input
                        value={createFormData.name}
                        onChange={(e) => setCreateFormData(prev => ({ ...prev, name: e.target.value }))}
                        placeholder="Enter workflow name"
                      />
                    </div>

                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-1">
                        Description
                      </label>
                      <textarea
                        className="w-full p-2 border rounded-md text-sm"
                        rows={3}
                        value={createFormData.description}
                        onChange={(e) => setCreateFormData(prev => ({ ...prev, description: e.target.value }))}
                        placeholder="Enter workflow description"
                      />
                    </div>
                  </div>

                  {/* Template Parameters */}
                  {selectedTemplate.parameters.length > 0 && (
                    <div className="space-y-3">
                      <h4 className="font-medium">Template Parameters</h4>
                      {selectedTemplate.parameters.map(param => (
                        <div key={param.name}>
                          <label className="block text-sm font-medium text-gray-700 mb-1">
                            {param.name}
                            {param.required && <span className="text-red-500 ml-1">*</span>}
                          </label>
                          {param.description && (
                            <p className="text-xs text-gray-500 mb-2">{param.description}</p>
                          )}
                          {renderParameterInput(param)}
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              )}

              <div className="flex justify-end gap-2 mt-6">
                <Button
                  variant="outline"
                  onClick={() => setShowCreateDialog(false)}
                >
                  Cancel
                </Button>
                <Button
                  onClick={handleCreateFromTemplate}
                  disabled={!createFormData.name.trim()}
                >
                  Create Workflow
                </Button>
              </div>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </div>
  )
}

export default TemplateManager
