/**
 * ADX CORE - Workflow List Component
 * Displays a list of workflows with search, filtering, and actions
 */

import React, { useState, useMemo } from 'react'
import {
  Search,
  Plus,
  Play,
  Pause,
  Archive,
  MoreHorizontal,
  Filter,
  SortAsc,
  SortDesc,
  Eye,
  Edit,
  Copy,
  Trash2,
  Tag,
  Clock,
  CheckCircle2,
  XCircle,
  AlertCircle
} from 'lucide-react'
import { Button, Input, Card, Table } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import * as Select from '@radix-ui/react-select'
import * as Tabs from '@radix-ui/react-tabs'
import { formatDistanceToNow } from 'date-fns'
import {
  useWorkflows,
  useUpdateWorkflow,
  useDeleteWorkflow,
  useDuplicateWorkflow,
  useWorkflowStatusFilter,
  useStartWorkflow
} from '../../hooks/useWorkflows'
import {
  Workflow,
  WorkflowStatus,
  WorkflowSearchParams,
  WorkflowSortField,
  SortOrder
} from '../../types/workflow'

interface WorkflowListProps {
  onWorkflowSelect?: (workflow: Workflow) => void
  onCreateWorkflow?: () => void
  selectedWorkflowId?: string
  showActions?: boolean
  compact?: boolean
}

const statusIcons = {
  [WorkflowStatus.DRAFT]: <Edit className="h-4 w-4 text-gray-500" />,
  [WorkflowStatus.ACTIVE]: <CheckCircle2 className="h-4 w-4 text-green-500" />,
  [WorkflowStatus.PAUSED]: <Pause className="h-4 w-4 text-yellow-500" />,
  [WorkflowStatus.ARCHIVED]: <Archive className="h-4 w-4 text-gray-400" />,
  [WorkflowStatus.DEPRECATED]: <XCircle className="h-4 w-4 text-red-500" />
}

const statusColors = {
  [WorkflowStatus.DRAFT]: 'bg-gray-100 text-gray-800',
  [WorkflowStatus.ACTIVE]: 'bg-green-100 text-green-800',
  [WorkflowStatus.PAUSED]: 'bg-yellow-100 text-yellow-800',
  [WorkflowStatus.ARCHIVED]: 'bg-gray-100 text-gray-600',
  [WorkflowStatus.DEPRECATED]: 'bg-red-100 text-red-800'
}

export function WorkflowList({
  onWorkflowSelect,
  onCreateWorkflow,
  selectedWorkflowId,
  showActions = true,
  compact = false
}: WorkflowListProps) {
  const [searchParams, setSearchParams] = useState<WorkflowSearchParams>({
    page: 1,
    limit: 20,
    sortBy: WorkflowSortField.UPDATED_AT,
    sortOrder: SortOrder.DESC
  })
  const [searchQuery, setSearchQuery] = useState('')
  const [showFilters, setShowFilters] = useState(false)

  const { selectedStatuses, toggleStatus, clearStatuses } = useWorkflowStatusFilter()

  // Update search params when filters change
  const effectiveSearchParams = useMemo(() => ({
    ...searchParams,
    query: searchQuery || undefined,
    status: selectedStatuses.length > 0 ? selectedStatuses : undefined
  }), [searchParams, searchQuery, selectedStatuses])

  const { data, isLoading, error, refetch } = useWorkflows(effectiveSearchParams)
  const updateWorkflow = useUpdateWorkflow()
  const deleteWorkflow = useDeleteWorkflow()
  const duplicateWorkflow = useDuplicateWorkflow()
  const startWorkflow = useStartWorkflow()

  const workflows = data?.workflows || []
  const totalCount = data?.total || 0
  const hasMore = data?.hasMore || false

  const handleSort = (field: WorkflowSortField) => {
    setSearchParams(prev => ({
      ...prev,
      sortBy: field,
      sortOrder: prev.sortBy === field && prev.sortOrder === SortOrder.ASC
        ? SortOrder.DESC
        : SortOrder.ASC,
      page: 1
    }))
  }

  const handleStatusUpdate = async (workflowId: string, status: WorkflowStatus) => {
    try {
      await updateWorkflow.mutateAsync({ id: workflowId, data: { status } })
    } catch (error) {
      console.error('Failed to update workflow status:', error)
    }
  }

  const handleDelete = async (workflowId: string) => {
    if (window.confirm('Are you sure you want to delete this workflow? This action cannot be undone.')) {
      try {
        await deleteWorkflow.mutateAsync(workflowId)
      } catch (error) {
        console.error('Failed to delete workflow:', error)
      }
    }
  }

  const handleDuplicate = async (workflow: Workflow) => {
    try {
      await duplicateWorkflow.mutateAsync({
        id: workflow.id,
        name: `${workflow.name} (Copy)`
      })
    } catch (error) {
      console.error('Failed to duplicate workflow:', error)
    }
  }

  const handleStartWorkflow = async (workflow: Workflow) => {
    try {
      await startWorkflow.mutateAsync({
        workflowId: workflow.id,
        input: {}
      })
    } catch (error) {
      console.error('Failed to start workflow:', error)
    }
  }

  const renderStatusBadge = (status: WorkflowStatus) => (
    <span className={cn(
      'inline-flex items-center gap-1 px-2 py-1 rounded-full text-xs font-medium',
      statusColors[status]
    )}>
      {statusIcons[status]}
      {status}
    </span>
  )

  const renderWorkflowActions = (workflow: Workflow) => (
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
            onClick={() => onWorkflowSelect?.(workflow)}
          >
            <Eye className="h-4 w-4" />
            View Details
          </DropdownMenu.Item>

          {workflow.status === WorkflowStatus.ACTIVE && (
            <DropdownMenu.Item
              className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
              onClick={() => handleStartWorkflow(workflow)}
            >
              <Play className="h-4 w-4" />
              Start Execution
            </DropdownMenu.Item>
          )}

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => handleDuplicate(workflow)}
          >
            <Copy className="h-4 w-4" />
            Duplicate
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="h-px bg-gray-200 my-1" />

          {workflow.status !== WorkflowStatus.ACTIVE && (
            <DropdownMenu.Item
              className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
              onClick={() => handleStatusUpdate(workflow.id, WorkflowStatus.ACTIVE)}
            >
              <Play className="h-4 w-4" />
              Activate
            </DropdownMenu.Item>
          )}

          {workflow.status === WorkflowStatus.ACTIVE && (
            <DropdownMenu.Item
              className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
              onClick={() => handleStatusUpdate(workflow.id, WorkflowStatus.PAUSED)}
            >
              <Pause className="h-4 w-4" />
              Pause
            </DropdownMenu.Item>
          )}

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-gray-50 rounded"
            onClick={() => handleStatusUpdate(workflow.id, WorkflowStatus.ARCHIVED)}
          >
            <Archive className="h-4 w-4" />
            Archive
          </DropdownMenu.Item>

          <DropdownMenu.Separator className="h-px bg-gray-200 my-1" />

          <DropdownMenu.Item
            className="flex items-center gap-2 px-2 py-1.5 text-sm cursor-pointer hover:bg-red-50 text-red-600 rounded"
            onClick={() => handleDelete(workflow.id)}
          >
            <Trash2 className="h-4 w-4" />
            Delete
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  )

  if (compact) {
    return (
      <div className="space-y-2">
        {workflows.map(workflow => (
          <Card
            key={workflow.id}
            className={cn(
              'p-3 cursor-pointer hover:border-blue-300 transition-colors',
              selectedWorkflowId === workflow.id && 'border-blue-500 bg-blue-50'
            )}
            onClick={() => onWorkflowSelect?.(workflow)}
          >
            <div className="flex items-center justify-between">
              <div className="flex-1 min-w-0">
                <h4 className="text-sm font-medium truncate">{workflow.name}</h4>
                <p className="text-xs text-gray-500 truncate">{workflow.description}</p>
              </div>
              <div className="flex items-center gap-2">
                {renderStatusBadge(workflow.status)}
                {showActions && renderWorkflowActions(workflow)}
              </div>
            </div>
          </Card>
        ))}
      </div>
    )
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <h2 className="text-xl font-semibold">Workflows</h2>
          <span className="text-sm text-gray-500">
            {totalCount} workflow{totalCount !== 1 ? 's' : ''}
          </span>
        </div>
        {onCreateWorkflow && (
          <Button onClick={onCreateWorkflow}>
            <Plus className="h-4 w-4 mr-2" />
            Create Workflow
          </Button>
        )}
      </div>

      {/* Search and Filters */}
      <div className="flex items-center gap-4">
        <div className="flex-1 relative">
          <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-gray-400" />
          <Input
            placeholder="Search workflows..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="pl-10"
          />
        </div>
        <Button
          variant="outline"
          onClick={() => setShowFilters(!showFilters)}
          className={cn(showFilters && 'bg-gray-100')}
        >
          <Filter className="h-4 w-4 mr-2" />
          Filters
        </Button>
      </div>

      {/* Status Filters */}
      {showFilters && (
        <Card className="p-4">
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-medium">Filter by Status</h3>
              {selectedStatuses.length > 0 && (
                <Button variant="ghost" size="sm" onClick={clearStatuses}>
                  Clear
                </Button>
              )}
            </div>
            <div className="flex flex-wrap gap-2">
              {Object.values(WorkflowStatus).map(status => (
                <Button
                  key={status}
                  variant={selectedStatuses.includes(status) ? 'default' : 'outline'}
                  size="sm"
                  onClick={() => toggleStatus(status)}
                  className="text-xs"
                >
                  {statusIcons[status]}
                  <span className="ml-1">{status}</span>
                </Button>
              ))}
            </div>
          </div>
        </Card>
      )}

      {/* Workflow Table */}
      <Card>
        <Table>
          <Table.Header>
            <Table.Row>
              <Table.Head
                className="cursor-pointer hover:bg-gray-50"
                onClick={() => handleSort(WorkflowSortField.NAME)}
              >
                <div className="flex items-center gap-2">
                  Name
                  {searchParams.sortBy === WorkflowSortField.NAME && (
                    searchParams.sortOrder === SortOrder.ASC
                      ? <SortAsc className="h-4 w-4" />
                      : <SortDesc className="h-4 w-4" />
                  )}
                </div>
              </Table.Head>
              <Table.Head>Status</Table.Head>
              <Table.Head>Tags</Table.Head>
              <Table.Head>Executions</Table.Head>
              <Table.Head
                className="cursor-pointer hover:bg-gray-50"
                onClick={() => handleSort(WorkflowSortField.UPDATED_AT)}
              >
                <div className="flex items-center gap-2">
                  Last Updated
                  {searchParams.sortBy === WorkflowSortField.UPDATED_AT && (
                    searchParams.sortOrder === SortOrder.ASC
                      ? <SortAsc className="h-4 w-4" />
                      : <SortDesc className="h-4 w-4" />
                  )}
                </div>
              </Table.Head>
              {showActions && <Table.Head className="w-16">Actions</Table.Head>}
            </Table.Row>
          </Table.Header>
          <Table.Body>
            {isLoading ? (
              <Table.Row>
                <Table.Cell colSpan={showActions ? 6 : 5} className="text-center py-8">
                  <div className="flex items-center justify-center">
                    <div className="animate-spin rounded-full h-6 w-6 border-b-2 border-blue-500"></div>
                    <span className="ml-2">Loading workflows...</span>
                  </div>
                </Table.Cell>
              </Table.Row>
            ) : workflows.length === 0 ? (
              <Table.Row>
                <Table.Cell colSpan={showActions ? 6 : 5} className="text-center py-8">
                  <div className="text-gray-500">
                    {searchQuery || selectedStatuses.length > 0
                      ? 'No workflows match your filters'
                      : 'No workflows found'
                    }
                  </div>
                </Table.Cell>
              </Table.Row>
            ) : (
              workflows.map(workflow => (
                <Table.Row
                  key={workflow.id}
                  className={cn(
                    'cursor-pointer hover:bg-gray-50',
                    selectedWorkflowId === workflow.id && 'bg-blue-50'
                  )}
                  onClick={() => onWorkflowSelect?.(workflow)}
                >
                  <Table.Cell>
                    <div>
                      <div className="font-medium">{workflow.name}</div>
                      {workflow.description && (
                        <div className="text-sm text-gray-500 truncate max-w-xs">
                          {workflow.description}
                        </div>
                      )}
                    </div>
                  </Table.Cell>
                  <Table.Cell>
                    {renderStatusBadge(workflow.status)}
                  </Table.Cell>
                  <Table.Cell>
                    <div className="flex flex-wrap gap-1">
                      {workflow.tags.slice(0, 3).map(tag => (
                        <span
                          key={tag}
                          className="inline-flex items-center px-2 py-1 rounded-full text-xs bg-gray-100 text-gray-700"
                        >
                          <Tag className="h-3 w-3 mr-1" />
                          {tag}
                        </span>
                      ))}
                      {workflow.tags.length > 3 && (
                        <span className="text-xs text-gray-500">
                          +{workflow.tags.length - 3} more
                        </span>
                      )}
                    </div>
                  </Table.Cell>
                  <Table.Cell>
                    <div className="text-sm">
                      <div>{workflow.statistics.totalExecutions} total</div>
                      <div className="text-gray-500">
                        {workflow.statistics.successfulExecutions} successful
                      </div>
                    </div>
                  </Table.Cell>
                  <Table.Cell>
                    <div className="flex items-center gap-1 text-sm text-gray-500">
                      <Clock className="h-4 w-4" />
                      {formatDistanceToNow(new Date(workflow.updatedAt), { addSuffix: true })}
                    </div>
                  </Table.Cell>
                  {showActions && (
                    <Table.Cell onClick={(e) => e.stopPropagation()}>
                      {renderWorkflowActions(workflow)}
                    </Table.Cell>
                  )}
                </Table.Row>
              ))
            )}
          </Table.Body>
        </Table>

        {/* Pagination */}
        {workflows.length > 0 && (
          <div className="flex items-center justify-between px-4 py-3 border-t">
            <div className="text-sm text-gray-500">
              Showing {workflows.length} of {totalCount} workflows
            </div>
            <div className="flex items-center gap-2">
              <Button
                variant="outline"
                size="sm"
                disabled={searchParams.page === 1}
                onClick={() => setSearchParams(prev => ({ ...prev, page: Math.max(1, (prev.page || 1) - 1) }))}
              >
                Previous
              </Button>
              <span className="text-sm text-gray-500">
                Page {searchParams.page}
              </span>
              <Button
                variant="outline"
                size="sm"
                disabled={!hasMore}
                onClick={() => setSearchParams(prev => ({ ...prev, page: (prev.page || 1) + 1 }))}
              >
                Next
              </Button>
            </div>
          </div>
        )}
      </Card>
    </div>
  )
}

export default WorkflowList
