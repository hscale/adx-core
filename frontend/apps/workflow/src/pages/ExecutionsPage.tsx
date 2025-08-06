/**
 * ADX CORE - Executions Page
 * Page for monitoring and managing workflow executions
 */

import React, { useState, useMemo } from 'react'
import {
  Play,
  Pause,
  Square,
  RefreshCw,
  Filter,
  Search,
  Calendar,
  Eye,
  Download,
  BarChart3,
  Clock,
  CheckCircle2,
  XCircle,
  AlertTriangle,
  Activity
} from 'lucide-react'
import { Button, Input, Card, Table } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as Select from '@radix-ui/react-select'
import * as Tabs from '@radix-ui/react-tabs'
import { formatDistanceToNow, format } from 'date-fns'
import {
  useExecutions,
  useExecutionStatusFilter,
  useExecutionStats,
  useTerminateExecution,
  useCancelExecution
} from '../hooks/useExecutions'
import ExecutionViewer from '../components/ExecutionViewer'
import {
  WorkflowExecution,
  ExecutionStatus,
  ExecutionSearchParams
} from '../types/workflow'

const statusIcons = {
  [ExecutionStatus.RUNNING]: <Play className="h-4 w-4 text-blue-500" />,
  [ExecutionStatus.COMPLETED]: <CheckCircle2 className="h-4 w-4 text-green-500" />,
  [ExecutionStatus.FAILED]: <XCircle className="h-4 w-4 text-red-500" />,
  [ExecutionStatus.CANCELED]: <Square className="h-4 w-4 text-gray-500" />,
  [ExecutionStatus.TERMINATED]: <Square className="h-4 w-4 text-red-600" />,
  [ExecutionStatus.CONTINUED_AS_NEW]: <RefreshCw className="h-4 w-4 text-blue-500" />,
  [ExecutionStatus.TIMED_OUT]: <Clock className="h-4 w-4 text-orange-500" />
}

const statusColors = {
  [ExecutionStatus.RUNNING]: 'bg-blue-100 text-blue-800',
  [ExecutionStatus.COMPLETED]: 'bg-green-100 text-green-800',
  [ExecutionStatus.FAILED]: 'bg-red-100 text-red-800',
  [ExecutionStatus.CANCELED]: 'bg-gray-100 text-gray-800',
  [ExecutionStatus.TERMINATED]: 'bg-red-100 text-red-900',
  [ExecutionStatus.CONTINUED_AS_NEW]: 'bg-blue-100 text-blue-800',
  [ExecutionStatus.TIMED_OUT]: 'bg-orange-100 text-orange-800'
}

export function ExecutionsPage() {
  const [selectedExecution, setSelectedExecution] = useState<WorkflowExecution | null>(null)
  const [searchQuery, setSearchQuery] = useState('')
  const [searchParams, setSearchParams] = useState<ExecutionSearchParams>({
    page: 1,
    limit: 20,
    sortBy: 'startTime',
    sortOrder: 'desc'
  })
  const [showFilters, setShowFilters] = useState(false)

  const { selectedStatuses, toggleStatus, clearStatuses } = useExecutionStatusFilter()

  // Build effective search parameters
  const effectiveSearchParams = useMemo(() => ({
    ...searchParams,
    status: selectedStatuses.length > 0 ? selectedStatuses : undefined
  }), [searchParams, selectedStatuses])

  const { data, isLoading, error, refetch } = useExecutions(effectiveSearchParams)
  const { data: stats } = useExecutionStats()

  const terminateExecution = useTerminateExecution()
  const cancelExecution = useCancelExecution()

  const executions = data?.executions || []
  const totalCount = data?.total || 0
  const hasMore = data?.hasMore || false

  const handleExecutionSelect = (execution: WorkflowExecution) => {
    setSelectedExecution(execution)
  }

  const handleCloseExecutionViewer = () => {
    setSelectedExecution(null)
  }

  const handleTerminate = async (execution: WorkflowExecution) => {
    if (window.confirm('Are you sure you want to terminate this execution?')) {
      try {
        await terminateExecution.mutateAsync({
          workflowId: execution.workflowId,
          runId: execution.runId,
          reason: 'Manual termination from UI'
        })
      } catch (error) {
        console.error('Failed to terminate execution:', error)
      }
    }
  }

  const handleCancel = async (execution: WorkflowExecution) => {
    if (window.confirm('Are you sure you want to cancel this execution?')) {
      try {
        await cancelExecution.mutateAsync({
          workflowId: execution.workflowId,
          runId: execution.runId,
          reason: 'Manual cancellation from UI'
        })
      } catch (error) {
        console.error('Failed to cancel execution:', error)
      }
    }
  }

  const renderStatusBadge = (status: ExecutionStatus) => (
    <span className={cn(
      'inline-flex items-center gap-1 px-2 py-1 rounded-full text-xs font-medium',
      statusColors[status]
    )}>
      {statusIcons[status]}
      {status}
    </span>
  )

  const formatDuration = (ms: number) => {
    const seconds = Math.floor(ms / 1000)
    const minutes = Math.floor(seconds / 60)
    const hours = Math.floor(minutes / 60)

    if (hours > 0) {
      return `${hours}h ${minutes % 60}m`
    } else if (minutes > 0) {
      return `${minutes}m ${seconds % 60}s`
    } else {
      return `${seconds}s`
    }
  }

  if (selectedExecution) {
    return (
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-gray-900">Execution Details</h1>
            <p className="text-gray-600">Monitor workflow execution progress</p>
          </div>
          <Button variant="outline" onClick={handleCloseExecutionViewer}>
            Back to List
          </Button>
        </div>

        <ExecutionViewer
          workflowId={selectedExecution.workflowId}
          runId={selectedExecution.runId}
          onClose={handleCloseExecutionViewer}
        />
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Page Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Workflow Executions</h1>
          <p className="text-gray-600">Monitor and manage workflow execution instances</p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" onClick={() => refetch()}>
            <RefreshCw className="h-4 w-4 mr-2" />
            Refresh
          </Button>
          <Button variant="outline">
            <Download className="h-4 w-4 mr-2" />
            Export
          </Button>
        </div>
      </div>

      {/* Stats Cards */}
      {stats && (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
          <Card className="p-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-gray-600">Total Executions</p>
                <p className="text-2xl font-semibold">{stats.total.toLocaleString()}</p>
              </div>
              <Activity className="h-8 w-8 text-blue-500" />
            </div>
          </Card>

          <Card className="p-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-gray-600">Running</p>
                <p className="text-2xl font-semibold text-blue-600">{stats.running}</p>
              </div>
              <Play className="h-8 w-8 text-blue-500" />
            </div>
          </Card>

          <Card className="p-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-gray-600">Success Rate</p>
                <p className="text-2xl font-semibold text-green-600">
                  {stats.successRate.toFixed(1)}%
                </p>
              </div>
              <CheckCircle2 className="h-8 w-8 text-green-500" />
            </div>
          </Card>

          <Card className="p-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm text-gray-600">Avg Duration</p>
                <p className="text-2xl font-semibold">
                  {formatDuration(stats.averageDuration)}
                </p>
              </div>
              <Clock className="h-8 w-8 text-orange-500" />
            </div>
          </Card>
        </div>
      )}

      {/* Search and Filters */}
      <div className="flex items-center gap-4">
        <div className="flex-1 relative">
          <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-gray-400" />
          <Input
            placeholder="Search executions by workflow ID..."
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
              {Object.values(ExecutionStatus).map(status => (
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

      {/* Executions Table */}
      <Card>
        <div className="p-4 border-b">
          <div className="flex items-center justify-between">
            <h3 className="text-lg font-medium">Executions</h3>
            <span className="text-sm text-gray-500">
              {totalCount} execution{totalCount !== 1 ? 's' : ''}
            </span>
          </div>
        </div>

        <Table>
          <Table.Header>
            <Table.Row>
              <Table.Head>Workflow</Table.Head>
              <Table.Head>Status</Table.Head>
              <Table.Head>Started</Table.Head>
              <Table.Head>Duration</Table.Head>
              <Table.Head>Progress</Table.Head>
              <Table.Head>Actions</Table.Head>
            </Table.Row>
          </Table.Header>
          <Table.Body>
            {isLoading ? (
              <Table.Row>
                <Table.Cell colSpan={6} className="text-center py-8">
                  <div className="flex items-center justify-center">
                    <div className="animate-spin rounded-full h-6 w-6 border-b-2 border-blue-500"></div>
                    <span className="ml-2">Loading executions...</span>
                  </div>
                </Table.Cell>
              </Table.Row>
            ) : executions.length === 0 ? (
              <Table.Row>
                <Table.Cell colSpan={6} className="text-center py-8">
                  <div className="text-gray-500">
                    {searchQuery || selectedStatuses.length > 0
                      ? 'No executions match your filters'
                      : 'No executions found'
                    }
                  </div>
                </Table.Cell>
              </Table.Row>
            ) : (
              executions.map(execution => {
                const progress = execution.activities
                  ? (execution.activities.filter(a => a.status === 'COMPLETED').length / execution.activities.length) * 100
                  : 0

                return (
                  <Table.Row
                    key={execution.executionId}
                    className="cursor-pointer hover:bg-gray-50"
                    onClick={() => handleExecutionSelect(execution)}
                  >
                    <Table.Cell>
                      <div>
                        <div className="font-medium">{execution.workflowId}</div>
                        <div className="text-sm text-gray-500 font-mono">
                          {execution.runId.slice(0, 8)}...
                        </div>
                      </div>
                    </Table.Cell>
                    <Table.Cell>
                      {renderStatusBadge(execution.status)}
                    </Table.Cell>
                    <Table.Cell>
                      <div className="text-sm">
                        <div>{format(new Date(execution.startTime), 'MMM dd, HH:mm')}</div>
                        <div className="text-gray-500">
                          {formatDistanceToNow(new Date(execution.startTime), { addSuffix: true })}
                        </div>
                      </div>
                    </Table.Cell>
                    <Table.Cell>
                      {execution.duration ? (
                        formatDuration(execution.duration)
                      ) : execution.status === ExecutionStatus.RUNNING ? (
                        <span className="text-blue-600">Running...</span>
                      ) : (
                        '-'
                      )}
                    </Table.Cell>
                    <Table.Cell>
                      <div className="flex items-center gap-2">
                        <div className="w-16 bg-gray-200 rounded-full h-2">
                          <div
                            className="bg-blue-500 h-2 rounded-full transition-all"
                            style={{ width: `${progress}%` }}
                          />
                        </div>
                        <span className="text-xs text-gray-500">
                          {progress.toFixed(0)}%
                        </span>
                      </div>
                    </Table.Cell>
                    <Table.Cell onClick={(e) => e.stopPropagation()}>
                      <div className="flex items-center gap-1">
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => handleExecutionSelect(execution)}
                        >
                          <Eye className="h-4 w-4" />
                        </Button>
                        {execution.status === ExecutionStatus.RUNNING && (
                          <>
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => handleCancel(execution)}
                            >
                              <Pause className="h-4 w-4" />
                            </Button>
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => handleTerminate(execution)}
                            >
                              <Square className="h-4 w-4" />
                            </Button>
                          </>
                        )}
                      </div>
                    </Table.Cell>
                  </Table.Row>
                )
              })
            )}
          </Table.Body>
        </Table>

        {/* Pagination */}
        {executions.length > 0 && (
          <div className="flex items-center justify-between px-4 py-3 border-t">
            <div className="text-sm text-gray-500">
              Showing {executions.length} of {totalCount} executions
            </div>
            <div className="flex items-center gap-2">
              <Button
                variant="outline"
                size="sm"
                disabled={searchParams.page === 1}
                onClick={() => setSearchParams(prev => ({
                  ...prev,
                  page: Math.max(1, (prev.page || 1) - 1)
                }))}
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
                onClick={() => setSearchParams(prev => ({
                  ...prev,
                  page: (prev.page || 1) + 1
                }))}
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

export default ExecutionsPage
