/**
 * ADX CORE - Execution Viewer Component
 * Real-time workflow execution monitoring and control
 */

import React, { useState, useMemo } from 'react'
import {
  Play,
  Pause,
  Square,
  RefreshCw,
  Clock,
  CheckCircle2,
  XCircle,
  AlertTriangle,
  Activity,
  Eye,
  Download,
  Send,
  MessageSquare,
  ChevronDown,
  ChevronRight,
  Filter,
  Calendar,
  User,
  Tag,
  Zap
} from 'lucide-react'
import { Button, Input, Card, Table } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as Tabs from '@radix-ui/react-tabs'
import * as Collapsible from '@radix-ui/react-collapsible'
import * as Dialog from '@radix-ui/react-dialog'
import * as Select from '@radix-ui/react-select'
import { formatDistanceToNow, format } from 'date-fns'
import {
  useExecution,
  useExecutionHistory,
  useExecutionEvents,
  useTerminateExecution,
  useCancelExecution,
  useSignalExecution,
  useQueryExecution
} from '../../hooks/useExecutions'
import {
  WorkflowExecution,
  ExecutionStatus,
  ActivityExecution,
  ActivityExecutionStatus,
  HistoryEvent,
  WorkflowEvent
} from '../../types/workflow'

interface ExecutionViewerProps {
  workflowId: string
  runId: string
  onClose?: () => void
  showActions?: boolean
}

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

const activityStatusIcons = {
  [ActivityExecutionStatus.SCHEDULED]: <Clock className="h-3 w-3 text-gray-500" />,
  [ActivityExecutionStatus.STARTED]: <Play className="h-3 w-3 text-blue-500" />,
  [ActivityExecutionStatus.COMPLETED]: <CheckCircle2 className="h-3 w-3 text-green-500" />,
  [ActivityExecutionStatus.FAILED]: <XCircle className="h-3 w-3 text-red-500" />,
  [ActivityExecutionStatus.TIMED_OUT]: <Clock className="h-3 w-3 text-orange-500" />,
  [ActivityExecutionStatus.CANCELED]: <Square className="h-3 w-3 text-gray-500" />
}

export function ExecutionViewer({
  workflowId,
  runId,
  onClose,
  showActions = true
}: ExecutionViewerProps) {
  const [activeTab, setActiveTab] = useState('overview')
  const [showSignalDialog, setShowSignalDialog] = useState(false)
  const [showQueryDialog, setShowQueryDialog] = useState(false)
  const [signalName, setSignalName] = useState('')
  const [signalInput, setSignalInput] = useState('')
  const [queryType, setQueryType] = useState('')

  const { data: execution, isLoading, error } = useExecution(workflowId, runId)
  const { data: history } = useExecutionHistory(workflowId, runId)
  const { events, isConnected, clearEvents } = useExecutionEvents(workflowId, runId)

  const terminateExecution = useTerminateExecution()
  const cancelExecution = useCancelExecution()
  const signalExecution = useSignalExecution()
  const queryExecution = useQueryExecution()

  const executionProgress = useMemo(() => {
    if (!execution) return null

    const startTime = new Date(execution.startTime).getTime()
    const now = execution.endTime ? new Date(execution.endTime).getTime() : Date.now()
    const elapsed = now - startTime

    const totalActivities = execution.activities?.length || 0
    const completedActivities = execution.activities?.filter(
      activity => activity.status === ActivityExecutionStatus.COMPLETED
    ).length || 0

    const progressPercentage = totalActivities > 0
      ? (completedActivities / totalActivities) * 100
      : 0

    return {
      elapsed,
      progressPercentage,
      totalActivities,
      completedActivities,
      isRunning: execution.status === ExecutionStatus.RUNNING
    }
  }, [execution])

  const handleTerminate = async () => {
    if (window.confirm('Are you sure you want to terminate this execution? This action cannot be undone.')) {
      try {
        await terminateExecution.mutateAsync({
          workflowId,
          runId,
          reason: 'Manual termination'
        })
      } catch (error) {
        console.error('Failed to terminate execution:', error)
      }
    }
  }

  const handleCancel = async () => {
    if (window.confirm('Are you sure you want to cancel this execution?')) {
      try {
        await cancelExecution.mutateAsync({
          workflowId,
          runId,
          reason: 'Manual cancellation'
        })
      } catch (error) {
        console.error('Failed to cancel execution:', error)
      }
    }
  }

  const handleSendSignal = async () => {
    if (!signalName.trim()) return

    try {
      const input = signalInput ? JSON.parse(signalInput) : {}
      await signalExecution.mutateAsync({
        workflowId,
        runId,
        signalName,
        input
      })
      setShowSignalDialog(false)
      setSignalName('')
      setSignalInput('')
    } catch (error) {
      console.error('Failed to send signal:', error)
    }
  }

  const handleSendQuery = async () => {
    if (!queryType.trim()) return

    try {
      const result = await queryExecution.mutateAsync({
        workflowId,
        runId,
        queryType
      })
      console.log('Query result:', result)
      setShowQueryDialog(false)
      setQueryType('')
    } catch (error) {
      console.error('Failed to send query:', error)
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

  const renderActivityStatus = (status: ActivityExecutionStatus) => (
    <span className="inline-flex items-center gap-1 text-xs">
      {activityStatusIcons[status]}
      {status}
    </span>
  )

  const formatDuration = (ms: number) => {
    const seconds = Math.floor(ms / 1000)
    const minutes = Math.floor(seconds / 60)
    const hours = Math.floor(minutes / 60)

    if (hours > 0) {
      return `${hours}h ${minutes % 60}m ${seconds % 60}s`
    } else if (minutes > 0) {
      return `${minutes}m ${seconds % 60}s`
    } else {
      return `${seconds}s`
    }
  }

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500"></div>
        <span className="ml-3">Loading execution details...</span>
      </div>
    )
  }

  if (error || !execution) {
    return (
      <div className="text-center py-8">
        <XCircle className="h-12 w-12 text-red-500 mx-auto mb-4" />
        <h3 className="text-lg font-medium text-gray-900 mb-2">Execution Not Found</h3>
        <p className="text-gray-500">
          {error ? 'Failed to load execution details' : 'The requested execution could not be found'}
        </p>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="space-y-1">
          <div className="flex items-center gap-3">
            <h2 className="text-xl font-semibold">Execution Details</h2>
            {renderStatusBadge(execution.status)}
            {isConnected && (
              <div className="flex items-center gap-1 text-xs text-green-600">
                <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
                Live
              </div>
            )}
          </div>
          <div className="text-sm text-gray-500">
            <span>Run ID: {runId}</span>
            <span className="mx-2">•</span>
            <span>Workflow ID: {workflowId}</span>
          </div>
        </div>

        {onClose && (
          <Button variant="outline" onClick={onClose}>
            Close
          </Button>
        )}
      </div>

      {/* Progress Bar */}
      {executionProgress && (
        <Card className="p-4">
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-4">
                <div className="text-sm">
                  <span className="font-medium">Progress:</span>
                  <span className="ml-2">
                    {executionProgress.completedActivities} / {executionProgress.totalActivities} activities
                  </span>
                </div>
                <div className="text-sm text-gray-500">
                  Duration: {formatDuration(executionProgress.elapsed)}
                </div>
              </div>
              {executionProgress.isRunning && (
                <div className="flex items-center gap-1 text-xs text-blue-600">
                  <Activity className="h-3 w-3 animate-pulse" />
                  Running
                </div>
              )}
            </div>

            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className={cn(
                  'h-2 rounded-full transition-all duration-300',
                  executionProgress.isRunning ? 'bg-blue-500' : 'bg-green-500'
                )}
                style={{ width: `${executionProgress.progressPercentage}%` }}
              />
            </div>
          </div>
        </Card>
      )}

      {/* Action Buttons */}
      {showActions && execution.status === ExecutionStatus.RUNNING && (
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowSignalDialog(true)}
          >
            <Send className="h-4 w-4 mr-2" />
            Send Signal
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowQueryDialog(true)}
          >
            <MessageSquare className="h-4 w-4 mr-2" />
            Send Query
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={handleCancel}
          >
            <Pause className="h-4 w-4 mr-2" />
            Cancel
          </Button>
          <Button
            variant="destructive"
            size="sm"
            onClick={handleTerminate}
          >
            <Square className="h-4 w-4 mr-2" />
            Terminate
          </Button>
        </div>
      )}

      {/* Tabs */}
      <Tabs.Root value={activeTab} onValueChange={setActiveTab}>
        <Tabs.List className="flex border-b">
          <Tabs.Trigger
            value="overview"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Overview
          </Tabs.Trigger>
          <Tabs.Trigger
            value="activities"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Activities
          </Tabs.Trigger>
          <Tabs.Trigger
            value="history"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            History
          </Tabs.Trigger>
          <Tabs.Trigger
            value="events"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Live Events ({events.length})
          </Tabs.Trigger>
        </Tabs.List>

        {/* Overview Tab */}
        <Tabs.Content value="overview" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Execution Info */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Execution Information</h3>
              <div className="space-y-3">
                <div className="flex justify-between">
                  <span className="text-gray-600">Status:</span>
                  {renderStatusBadge(execution.status)}
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-600">Started:</span>
                  <span>{format(new Date(execution.startTime), 'PPp')}</span>
                </div>
                {execution.endTime && (
                  <div className="flex justify-between">
                    <span className="text-gray-600">Ended:</span>
                    <span>{format(new Date(execution.endTime), 'PPp')}</span>
                  </div>
                )}
                {execution.duration && (
                  <div className="flex justify-between">
                    <span className="text-gray-600">Duration:</span>
                    <span>{formatDuration(execution.duration)}</span>
                  </div>
                )}
              </div>
            </Card>

            {/* Input/Output */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Input & Output</h3>
              <div className="space-y-4">
                <div>
                  <h4 className="text-sm font-medium text-gray-700 mb-2">Input:</h4>
                  <pre className="text-xs bg-gray-50 p-2 rounded overflow-auto max-h-32">
                    {JSON.stringify(execution.input, null, 2)}
                  </pre>
                </div>
                {execution.result && (
                  <div>
                    <h4 className="text-sm font-medium text-gray-700 mb-2">Result:</h4>
                    <pre className="text-xs bg-gray-50 p-2 rounded overflow-auto max-h-32">
                      {JSON.stringify(execution.result, null, 2)}
                    </pre>
                  </div>
                )}
                {execution.error && (
                  <div>
                    <h4 className="text-sm font-medium text-red-700 mb-2">Error:</h4>
                    <div className="text-xs bg-red-50 p-2 rounded">
                      <div className="font-medium">{execution.error.type}</div>
                      <div className="text-red-600">{execution.error.message}</div>
                      {execution.error.stackTrace && (
                        <pre className="mt-2 text-xs overflow-auto max-h-32">
                          {execution.error.stackTrace}
                        </pre>
                      )}
                    </div>
                  </div>
                )}
              </div>
            </Card>
          </div>
        </Tabs.Content>

        {/* Activities Tab */}
        <Tabs.Content value="activities" className="mt-6">
          <Card>
            <div className="p-4 border-b">
              <h3 className="text-lg font-medium">Activity Executions</h3>
            </div>
            <Table>
              <Table.Header>
                <Table.Row>
                  <Table.Head>Activity</Table.Head>
                  <Table.Head>Status</Table.Head>
                  <Table.Head>Duration</Table.Head>
                  <Table.Head>Attempt</Table.Head>
                  <Table.Head>Actions</Table.Head>
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {execution.activities?.map((activity, index) => (
                  <Table.Row key={index}>
                    <Table.Cell>
                      <div>
                        <div className="font-medium">{activity.activityId}</div>
                        <div className="text-sm text-gray-500">{activity.activityType}</div>
                      </div>
                    </Table.Cell>
                    <Table.Cell>
                      {renderActivityStatus(activity.status)}
                    </Table.Cell>
                    <Table.Cell>
                      {activity.duration ? formatDuration(activity.duration) : '-'}
                    </Table.Cell>
                    <Table.Cell>
                      <span className="text-sm">
                        {activity.attempt} / {activity.maxAttempts}
                      </span>
                    </Table.Cell>
                    <Table.Cell>
                      <Button variant="ghost" size="sm">
                        <Eye className="h-4 w-4" />
                      </Button>
                    </Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table>
          </Card>
        </Tabs.Content>

        {/* History Tab */}
        <Tabs.Content value="history" className="mt-6">
          <Card>
            <div className="p-4 border-b">
              <h3 className="text-lg font-medium">Execution History</h3>
            </div>
            <div className="max-h-96 overflow-auto">
              {history?.map((event, index) => (
                <div key={index} className="p-4 border-b last:border-b-0">
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <div className="flex items-center gap-2">
                        <span className="font-medium text-sm">{event.eventType}</span>
                        <span className="text-xs text-gray-500">#{event.eventId}</span>
                      </div>
                      <div className="text-xs text-gray-500 mt-1">
                        {format(new Date(event.timestamp), 'PPp')}
                      </div>
                      {Object.keys(event.attributes).length > 0 && (
                        <Collapsible.Root className="mt-2">
                          <Collapsible.Trigger className="flex items-center gap-1 text-xs text-blue-600 hover:text-blue-800">
                            <ChevronRight className="h-3 w-3" />
                            View Details
                          </Collapsible.Trigger>
                          <Collapsible.Content className="mt-2">
                            <pre className="text-xs bg-gray-50 p-2 rounded overflow-auto max-h-32">
                              {JSON.stringify(event.attributes, null, 2)}
                            </pre>
                          </Collapsible.Content>
                        </Collapsible.Root>
                      )}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </Card>
        </Tabs.Content>

        {/* Events Tab */}
        <Tabs.Content value="events" className="mt-6">
          <Card>
            <div className="p-4 border-b flex items-center justify-between">
              <h3 className="text-lg font-medium">Live Events</h3>
              <Button variant="outline" size="sm" onClick={clearEvents}>
                Clear Events
              </Button>
            </div>
            <div className="max-h-96 overflow-auto">
              {events.length === 0 ? (
                <div className="p-8 text-center text-gray-500">
                  No events received yet
                </div>
              ) : (
                events.map((event, index) => (
                  <div key={index} className="p-4 border-b last:border-b-0">
                    <div className="flex items-center justify-between">
                      <div className="flex items-center gap-2">
                        <Zap className="h-4 w-4 text-yellow-500" />
                        <span className="font-medium text-sm">{event.type}</span>
                      </div>
                      <span className="text-xs text-gray-500">
                        {format(new Date(event.timestamp), 'HH:mm:ss')}
                      </span>
                    </div>
                    {event.data && (
                      <pre className="text-xs bg-gray-50 p-2 rounded mt-2 overflow-auto max-h-24">
                        {JSON.stringify(event.data, null, 2)}
                      </pre>
                    )}
                  </div>
                ))
              )}
            </div>
          </Card>
        </Tabs.Content>
      </Tabs.Root>

      {/* Signal Dialog */}
      <Dialog.Root open={showSignalDialog} onOpenChange={setShowSignalDialog}>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 bg-black/50 z-50" />
          <Dialog.Content className="fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-white rounded-lg shadow-lg p-6 w-96 z-50">
            <Dialog.Title className="text-lg font-medium mb-4">Send Signal</Dialog.Title>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Signal Name
                </label>
                <Input
                  value={signalName}
                  onChange={(e) => setSignalName(e.target.value)}
                  placeholder="Enter signal name"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Input (JSON)
                </label>
                <textarea
                  className="w-full p-2 border rounded-md text-sm"
                  rows={4}
                  value={signalInput}
                  onChange={(e) => setSignalInput(e.target.value)}
                  placeholder='{"key": "value"}'
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 mt-6">
              <Button
                variant="outline"
                onClick={() => setShowSignalDialog(false)}
              >
                Cancel
              </Button>
              <Button onClick={handleSendSignal} disabled={!signalName.trim()}>
                Send Signal
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>

      {/* Query Dialog */}
      <Dialog.Root open={showQueryDialog} onOpenChange={setShowQueryDialog}>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 bg-black/50 z-50" />
          <Dialog.Content className="fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-white rounded-lg shadow-lg p-6 w-96 z-50">
            <Dialog.Title className="text-lg font-medium mb-4">Send Query</Dialog.Title>
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Query Type
                </label>
                <Input
                  value={queryType}
                  onChange={(e) => setQueryType(e.target.value)}
                  placeholder="Enter query type"
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 mt-6">
              <Button
                variant="outline"
                onClick={() => setShowQueryDialog(false)}
              >
                Cancel
              </Button>
              <Button onClick={handleSendQuery} disabled={!queryType.trim()}>
                Send Query
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </div>
  )
}

export default ExecutionViewer
