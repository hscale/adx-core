/**
 * ADX CORE - Execution Hooks
 * React hooks specifically for workflow execution operations
 */

import { useQuery, useMutation, useQueryClient, useInfiniteQuery } from '@tanstack/react-query'
import { useCallback, useEffect, useState, useMemo } from 'react'
import { workflowApi } from '../services/workflowApi'
import {
  WorkflowExecution,
  ExecutionSearchParams,
  StartWorkflowRequest,
  WorkflowEvent,
  ExecutionStatus,
  HistoryEvent
} from '../types/workflow'

// Query keys specific to executions
export const EXECUTION_QUERY_KEYS = {
  all: ['executions'] as const,
  lists: () => [...EXECUTION_QUERY_KEYS.all, 'list'] as const,
  list: (params: ExecutionSearchParams) => [...EXECUTION_QUERY_KEYS.lists(), params] as const,
  details: () => [...EXECUTION_QUERY_KEYS.all, 'detail'] as const,
  detail: (workflowId: string, runId: string) => [...EXECUTION_QUERY_KEYS.details(), workflowId, runId] as const,
  history: (workflowId: string, runId: string) => [...EXECUTION_QUERY_KEYS.all, 'history', workflowId, runId] as const,
  running: () => [...EXECUTION_QUERY_KEYS.all, 'running'] as const,
  byWorkflow: (workflowId: string) => [...EXECUTION_QUERY_KEYS.all, 'byWorkflow', workflowId] as const
}

// Get all executions with filters
export function useExecutions(params: ExecutionSearchParams = {}) {
  return useQuery({
    queryKey: EXECUTION_QUERY_KEYS.list(params),
    queryFn: () => workflowApi.getExecutions(params),
    staleTime: 30 * 1000, // 30 seconds
    refetchInterval: 30 * 1000 // Auto-refresh every 30 seconds
  })
}

// Infinite scrolling executions
export function useInfiniteExecutions(params: ExecutionSearchParams = {}) {
  return useInfiniteQuery({
    queryKey: EXECUTION_QUERY_KEYS.list(params),
    queryFn: ({ pageParam = 1 }) =>
      workflowApi.getExecutions({ ...params, page: pageParam }),
    initialPageParam: 1,
    getNextPageParam: (lastPage) => {
      return lastPage.hasMore ? (lastPage.page + 1) : undefined
    },
    staleTime: 30 * 1000
  })
}

// Get single execution
export function useExecution(workflowId: string, runId: string) {
  return useQuery({
    queryKey: EXECUTION_QUERY_KEYS.detail(workflowId, runId),
    queryFn: () => workflowApi.getExecution(workflowId, runId),
    enabled: !!(workflowId && runId),
    staleTime: 10 * 1000, // 10 seconds
    refetchInterval: (data) => {
      // Auto-refresh if execution is still running
      if (data?.status === ExecutionStatus.RUNNING) {
        return 5 * 1000 // 5 seconds for running executions
      }
      return false // Don't auto-refresh completed executions
    }
  })
}

// Get execution history
export function useExecutionHistory(workflowId: string, runId: string, maxEventId?: number) {
  return useQuery({
    queryKey: EXECUTION_QUERY_KEYS.history(workflowId, runId),
    queryFn: () => workflowApi.getExecutionHistory(workflowId, runId, maxEventId),
    enabled: !!(workflowId && runId),
    staleTime: 30 * 1000
  })
}

// Get running executions
export function useRunningExecutions() {
  return useQuery({
    queryKey: EXECUTION_QUERY_KEYS.running(),
    queryFn: () => workflowApi.getExecutions({
      status: [ExecutionStatus.RUNNING],
      limit: 50
    }),
    staleTime: 15 * 1000, // 15 seconds
    refetchInterval: 15 * 1000
  })
}

// Get executions for a specific workflow
export function useWorkflowExecutions(workflowId: string, limit = 20) {
  return useQuery({
    queryKey: EXECUTION_QUERY_KEYS.byWorkflow(workflowId),
    queryFn: () => workflowApi.getExecutions({
      workflowId,
      limit,
      sortBy: 'startTime',
      sortOrder: 'desc'
    }),
    enabled: !!workflowId,
    staleTime: 30 * 1000
  })
}

// Start workflow execution
export function useStartWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: StartWorkflowRequest) => workflowApi.startWorkflow(data),
    onSuccess: (execution) => {
      // Invalidate all execution lists
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.lists() })
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.running() })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.byWorkflow(execution.workflowId)
      })

      // Set the new execution data
      queryClient.setQueryData(
        EXECUTION_QUERY_KEYS.detail(execution.workflowId, execution.runId),
        execution
      )
    }
  })
}

// Terminate execution
export function useTerminateExecution() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowId, runId, reason }: {
      workflowId: string
      runId: string
      reason?: string
    }) => workflowApi.terminateExecution(workflowId, runId, reason),
    onSuccess: (_, variables) => {
      // Invalidate execution queries
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.lists() })
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.running() })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.detail(variables.workflowId, variables.runId)
      })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.byWorkflow(variables.workflowId)
      })
    }
  })
}

// Cancel execution
export function useCancelExecution() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowId, runId, reason }: {
      workflowId: string
      runId: string
      reason?: string
    }) => workflowApi.cancelExecution(workflowId, runId, reason),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.lists() })
      queryClient.invalidateQueries({ queryKey: EXECUTION_QUERY_KEYS.running() })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.detail(variables.workflowId, variables.runId)
      })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.byWorkflow(variables.workflowId)
      })
    }
  })
}

// Send signal to execution
export function useSignalExecution() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowId, runId, signalName, input }: {
      workflowId: string
      runId: string
      signalName: string
      input: any
    }) => workflowApi.signalExecution(workflowId, runId, signalName, input),
    onSuccess: (_, variables) => {
      // Refresh the execution details to show signal was sent
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.detail(variables.workflowId, variables.runId)
      })
      queryClient.invalidateQueries({
        queryKey: EXECUTION_QUERY_KEYS.history(variables.workflowId, variables.runId)
      })
    }
  })
}

// Query execution
export function useQueryExecution() {
  return useMutation({
    mutationFn: ({ workflowId, runId, queryType }: {
      workflowId: string
      runId: string
      queryType: string
    }) => workflowApi.queryExecution(workflowId, runId, queryType)
  })
}

// Real-time execution events
export function useExecutionEvents(workflowId: string, runId: string) {
  const [events, setEvents] = useState<WorkflowEvent[]>([])
  const [isConnected, setIsConnected] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!workflowId || !runId) return

    let cleanup: (() => void) | undefined
    let reconnectTimeout: NodeJS.Timeout

    const connect = async () => {
      try {
        setError(null)
        cleanup = await workflowApi.subscribeToExecutionEvents(
          workflowId,
          runId,
          (event) => {
            setEvents(prev => [event, ...prev].slice(0, 100)) // Keep last 100 events
          }
        )
        setIsConnected(true)
      } catch (error) {
        console.error('Failed to connect to execution events:', error)
        setError(error instanceof Error ? error.message : 'Connection failed')
        setIsConnected(false)

        // Attempt to reconnect after 5 seconds
        reconnectTimeout = setTimeout(connect, 5000)
      }
    }

    connect()

    return () => {
      if (cleanup) {
        cleanup()
      }
      if (reconnectTimeout) {
        clearTimeout(reconnectTimeout)
      }
      setIsConnected(false)
    }
  }, [workflowId, runId])

  const clearEvents = useCallback(() => {
    setEvents([])
  }, [])

  return {
    events,
    isConnected,
    error,
    clearEvents
  }
}

// Execution status filter hook
export function useExecutionStatusFilter() {
  const [selectedStatuses, setSelectedStatuses] = useState<ExecutionStatus[]>([])

  const toggleStatus = useCallback((status: ExecutionStatus) => {
    setSelectedStatuses(prev =>
      prev.includes(status)
        ? prev.filter(s => s !== status)
        : [...prev, status]
    )
  }, [])

  const clearStatuses = useCallback(() => {
    setSelectedStatuses([])
  }, [])

  const setRunningOnly = useCallback(() => {
    setSelectedStatuses([ExecutionStatus.RUNNING])
  }, [])

  const setCompletedOnly = useCallback(() => {
    setSelectedStatuses([ExecutionStatus.COMPLETED])
  }, [])

  const setFailedOnly = useCallback(() => {
    setSelectedStatuses([ExecutionStatus.FAILED])
  }, [])

  return {
    selectedStatuses,
    toggleStatus,
    clearStatuses,
    setRunningOnly,
    setCompletedOnly,
    setFailedOnly,
    setSelectedStatuses
  }
}

// Execution search with filters
export function useExecutionSearch() {
  const [searchParams, setSearchParams] = useState<ExecutionSearchParams>({
    page: 1,
    limit: 20,
    sortBy: 'startTime',
    sortOrder: 'desc'
  })

  const updateParams = useCallback((updates: Partial<ExecutionSearchParams>) => {
    setSearchParams(prev => ({ ...prev, ...updates, page: 1 })) // Reset to first page
  }, [])

  const resetParams = useCallback(() => {
    setSearchParams({
      page: 1,
      limit: 20,
      sortBy: 'startTime',
      sortOrder: 'desc'
    })
  }, [])

  const nextPage = useCallback(() => {
    setSearchParams(prev => ({ ...prev, page: (prev.page || 1) + 1 }))
  }, [])

  const prevPage = useCallback(() => {
    setSearchParams(prev => ({ ...prev, page: Math.max((prev.page || 1) - 1, 1) }))
  }, [])

  return {
    searchParams,
    updateParams,
    resetParams,
    nextPage,
    prevPage
  }
}

// Hook to monitor execution progress
export function useExecutionProgress(workflowId: string, runId: string) {
  const { data: execution } = useExecution(workflowId, runId)
  const { events } = useExecutionEvents(workflowId, runId)

  const progress = useMemo(() => {
    if (!execution) return null

    const startTime = new Date(execution.startTime).getTime()
    const now = Date.now()
    const elapsed = now - startTime

    // Calculate progress based on activities
    const totalActivities = execution.activities?.length || 0
    const completedActivities = execution.activities?.filter(
      activity => activity.status === 'COMPLETED'
    ).length || 0

    const progressPercentage = totalActivities > 0
      ? (completedActivities / totalActivities) * 100
      : 0

    return {
      elapsed,
      status: execution.status,
      progressPercentage,
      totalActivities,
      completedActivities,
      isRunning: execution.status === ExecutionStatus.RUNNING,
      isCompleted: [
        ExecutionStatus.COMPLETED,
        ExecutionStatus.FAILED,
        ExecutionStatus.CANCELED,
        ExecutionStatus.TERMINATED,
        ExecutionStatus.TIMED_OUT
      ].includes(execution.status),
      duration: execution.duration || elapsed
    }
  }, [execution, events])

  return progress
}

// Hook to get execution summary statistics
export function useExecutionStats(workflowId?: string, dateRange?: { start: string; end: string }) {
  return useQuery({
    queryKey: ['execution-stats', workflowId, dateRange],
    queryFn: async () => {
      const params: ExecutionSearchParams = { limit: 1000 } // Get a large sample
      if (workflowId) params.workflowId = workflowId
      if (dateRange) params.dateRange = dateRange

      const response = await workflowApi.getExecutions(params)
      const executions = response.executions

      const stats = {
        total: executions.length,
        running: executions.filter(e => e.status === ExecutionStatus.RUNNING).length,
        completed: executions.filter(e => e.status === ExecutionStatus.COMPLETED).length,
        failed: executions.filter(e => e.status === ExecutionStatus.FAILED).length,
        canceled: executions.filter(e => e.status === ExecutionStatus.CANCELED).length,
        terminated: executions.filter(e => e.status === ExecutionStatus.TERMINATED).length,
        timedOut: executions.filter(e => e.status === ExecutionStatus.TIMED_OUT).length,
        successRate: 0,
        averageDuration: 0
      }

      if (stats.total > 0) {
        stats.successRate = (stats.completed / stats.total) * 100

        const completedExecutions = executions.filter(e => e.duration)
        if (completedExecutions.length > 0) {
          stats.averageDuration = completedExecutions.reduce((sum, e) => sum + (e.duration || 0), 0) / completedExecutions.length
        }
      }

      return stats
    },
    staleTime: 60 * 1000 // 1 minute
  })
}
