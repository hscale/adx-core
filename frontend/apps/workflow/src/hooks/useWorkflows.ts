/**
 * ADX CORE - Workflow Hooks
 * React hooks for workflow management operations
 */

import { useQuery, useMutation, useQueryClient, useInfiniteQuery } from '@tanstack/react-query'
import { useCallback, useEffect, useState } from 'react'
import { workflowApi } from '../services/workflowApi'
import {
  Workflow,
  WorkflowExecution,
  WorkflowTemplate,
  ActivityMetrics,
  WorkflowSearchParams,
  ExecutionSearchParams,
  CreateWorkflowRequest,
  UpdateWorkflowRequest,
  StartWorkflowRequest,
  WorkflowEvent,
  WorkflowStatus,
  ExecutionStatus
} from '../types/workflow'

// Query keys
export const WORKFLOW_QUERY_KEYS = {
  all: ['workflows'] as const,
  lists: () => [...WORKFLOW_QUERY_KEYS.all, 'list'] as const,
  list: (params: WorkflowSearchParams) => [...WORKFLOW_QUERY_KEYS.lists(), params] as const,
  details: () => [...WORKFLOW_QUERY_KEYS.all, 'detail'] as const,
  detail: (id: string) => [...WORKFLOW_QUERY_KEYS.details(), id] as const,
  executions: () => [...WORKFLOW_QUERY_KEYS.all, 'executions'] as const,
  execution: (workflowId: string, runId: string) => [...WORKFLOW_QUERY_KEYS.executions(), workflowId, runId] as const,
  templates: () => ['workflow-templates'] as const,
  template: (id: string) => [...WORKFLOW_QUERY_KEYS.templates(), id] as const,
  metrics: (workflowId: string) => [...WORKFLOW_QUERY_KEYS.all, 'metrics', workflowId] as const,
  tags: () => [...WORKFLOW_QUERY_KEYS.all, 'tags'] as const,
  categories: () => [...WORKFLOW_QUERY_KEYS.all, 'categories'] as const
}

// Workflow list hook
export function useWorkflows(params: WorkflowSearchParams = {}) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.list(params),
    queryFn: () => workflowApi.getWorkflows(params),
    staleTime: 5 * 60 * 1000, // 5 minutes
    refetchOnWindowFocus: false
  })
}

// Infinite workflow list hook
export function useInfiniteWorkflows(params: WorkflowSearchParams = {}) {
  return useInfiniteQuery({
    queryKey: WORKFLOW_QUERY_KEYS.list(params),
    queryFn: ({ pageParam = 1 }) =>
      workflowApi.getWorkflows({ ...params, page: pageParam }),
    initialPageParam: 1,
    getNextPageParam: (lastPage) => {
      return lastPage.hasMore ? (lastPage.page + 1) : undefined
    },
    staleTime: 5 * 60 * 1000
  })
}

// Single workflow hook
export function useWorkflow(id: string) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.detail(id),
    queryFn: () => workflowApi.getWorkflow(id),
    enabled: !!id,
    staleTime: 2 * 60 * 1000 // 2 minutes
  })
}

// Workflow executions hook
export function useExecutions(params: ExecutionSearchParams = {}) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.executions(),
    queryFn: () => workflowApi.getExecutions(params),
    staleTime: 30 * 1000, // 30 seconds
    refetchInterval: 30 * 1000 // Auto-refresh every 30 seconds
  })
}

// Single execution hook
export function useExecution(workflowId: string, runId: string) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.execution(workflowId, runId),
    queryFn: () => workflowApi.getExecution(workflowId, runId),
    enabled: !!(workflowId && runId),
    staleTime: 10 * 1000, // 10 seconds
    refetchInterval: 10 * 1000 // Auto-refresh every 10 seconds
  })
}

// Workflow templates hook
export function useWorkflowTemplates() {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.templates(),
    queryFn: () => workflowApi.getTemplates(),
    staleTime: 10 * 60 * 1000 // 10 minutes
  })
}

// Single template hook
export function useWorkflowTemplate(id: string) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.template(id),
    queryFn: () => workflowApi.getTemplate(id),
    enabled: !!id,
    staleTime: 5 * 60 * 1000
  })
}

// Activity metrics hook
export function useActivityMetrics(
  workflowId: string,
  dateRange?: { start: string; end: string }
) {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.metrics(workflowId),
    queryFn: () => workflowApi.getActivityMetrics(workflowId, dateRange),
    enabled: !!workflowId,
    staleTime: 2 * 60 * 1000
  })
}

// Workflow tags hook
export function useWorkflowTags() {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.tags(),
    queryFn: () => workflowApi.getWorkflowTags(),
    staleTime: 15 * 60 * 1000 // 15 minutes
  })
}

// Workflow categories hook
export function useWorkflowCategories() {
  return useQuery({
    queryKey: WORKFLOW_QUERY_KEYS.categories(),
    queryFn: () => workflowApi.getWorkflowCategories(),
    staleTime: 15 * 60 * 1000
  })
}

// Mutation hooks
export function useCreateWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateWorkflowRequest) => workflowApi.createWorkflow(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
    }
  })
}

export function useUpdateWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateWorkflowRequest }) =>
      workflowApi.updateWorkflow(id, data),
    onSuccess: (updatedWorkflow) => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
      queryClient.setQueryData(
        WORKFLOW_QUERY_KEYS.detail(updatedWorkflow.id),
        updatedWorkflow
      )
    }
  })
}

export function useDeleteWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => workflowApi.deleteWorkflow(id),
    onSuccess: (_, deletedId) => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
      queryClient.removeQueries({ queryKey: WORKFLOW_QUERY_KEYS.detail(deletedId) })
    }
  })
}

export function useDuplicateWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, name }: { id: string; name: string }) =>
      workflowApi.duplicateWorkflow(id, name),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
    }
  })
}

export function useStartWorkflow() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: StartWorkflowRequest) => workflowApi.startWorkflow(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.executions() })
    }
  })
}

export function useTerminateExecution() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowId, runId, reason }: {
      workflowId: string
      runId: string
      reason?: string
    }) => workflowApi.terminateExecution(workflowId, runId, reason),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.executions() })
    }
  })
}

export function useCancelExecution() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowId, runId, reason }: {
      workflowId: string
      runId: string
      reason?: string
    }) => workflowApi.cancelExecution(workflowId, runId, reason),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.executions() })
    }
  })
}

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
      queryClient.invalidateQueries({
        queryKey: WORKFLOW_QUERY_KEYS.execution(variables.workflowId, variables.runId)
      })
    }
  })
}

// Bulk operations hooks
export function useBulkUpdateWorkflows() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ workflowIds, updates }: {
      workflowIds: string[]
      updates: Partial<UpdateWorkflowRequest>
    }) => workflowApi.bulkUpdateWorkflows(workflowIds, updates),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
    }
  })
}

export function useBulkDeleteWorkflows() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (workflowIds: string[]) => workflowApi.bulkDeleteWorkflows(workflowIds),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: WORKFLOW_QUERY_KEYS.lists() })
    }
  })
}

// Real-time workflow events hook
export function useWorkflowEvents(workflowId: string) {
  const [events, setEvents] = useState<WorkflowEvent[]>([])
  const [isConnected, setIsConnected] = useState(false)

  useEffect(() => {
    if (!workflowId) return

    let cleanup: (() => void) | undefined

    const connect = async () => {
      try {
        cleanup = await workflowApi.subscribeToWorkflowEvents(
          workflowId,
          (event) => {
            setEvents(prev => [event, ...prev].slice(0, 100)) // Keep last 100 events
          }
        )
        setIsConnected(true)
      } catch (error) {
        console.error('Failed to connect to workflow events:', error)
        setIsConnected(false)
      }
    }

    connect()

    return () => {
      if (cleanup) {
        cleanup()
        setIsConnected(false)
      }
    }
  }, [workflowId])

  const clearEvents = useCallback(() => {
    setEvents([])
  }, [])

  return {
    events,
    isConnected,
    clearEvents
  }
}

// Real-time execution events hook
export function useExecutionEvents(workflowId: string, runId: string) {
  const [events, setEvents] = useState<WorkflowEvent[]>([])
  const [isConnected, setIsConnected] = useState(false)

  useEffect(() => {
    if (!workflowId || !runId) return

    let cleanup: (() => void) | undefined

    const connect = async () => {
      try {
        cleanup = await workflowApi.subscribeToExecutionEvents(
          workflowId,
          runId,
          (event) => {
            setEvents(prev => [event, ...prev].slice(0, 50)) // Keep last 50 events
          }
        )
        setIsConnected(true)
      } catch (error) {
        console.error('Failed to connect to execution events:', error)
        setIsConnected(false)
      }
    }

    connect()

    return () => {
      if (cleanup) {
        cleanup()
        setIsConnected(false)
      }
    }
  }, [workflowId, runId])

  const clearEvents = useCallback(() => {
    setEvents([])
  }, [])

  return {
    events,
    isConnected,
    clearEvents
  }
}

// Workflow search hook with debouncing
export function useWorkflowSearch(initialQuery = '', debounceMs = 300) {
  const [query, setQuery] = useState(initialQuery)
  const [debouncedQuery, setDebouncedQuery] = useState(initialQuery)

  useEffect(() => {
    const timer = setTimeout(() => {
      setDebouncedQuery(query)
    }, debounceMs)

    return () => clearTimeout(timer)
  }, [query, debounceMs])

  const searchResults = useQuery({
    queryKey: ['workflow-search', debouncedQuery],
    queryFn: () => workflowApi.searchWorkflows(debouncedQuery),
    enabled: debouncedQuery.length > 2,
    staleTime: 2 * 60 * 1000
  })

  return {
    query,
    setQuery,
    results: searchResults.data || [],
    isLoading: searchResults.isLoading,
    error: searchResults.error
  }
}

// Workflow validation hook
export function useWorkflowValidation(workflowId: string) {
  return useQuery({
    queryKey: ['workflow-validation', workflowId],
    queryFn: () => workflowApi.validateWorkflow(workflowId),
    enabled: !!workflowId,
    staleTime: 30 * 1000
  })
}

// Workflow metrics hook
export function useWorkflowMetrics(
  workflowId: string,
  dateRange?: { start: string; end: string }
) {
  return useQuery({
    queryKey: ['workflow-metrics', workflowId, dateRange],
    queryFn: () => workflowApi.getWorkflowMetrics(workflowId, dateRange),
    enabled: !!workflowId,
    staleTime: 60 * 1000 // 1 minute
  })
}

// Custom hook for workflow status filtering
export function useWorkflowStatusFilter() {
  const [selectedStatuses, setSelectedStatuses] = useState<WorkflowStatus[]>([])

  const toggleStatus = useCallback((status: WorkflowStatus) => {
    setSelectedStatuses(prev =>
      prev.includes(status)
        ? prev.filter(s => s !== status)
        : [...prev, status]
    )
  }, [])

  const clearStatuses = useCallback(() => {
    setSelectedStatuses([])
  }, [])

  return {
    selectedStatuses,
    toggleStatus,
    clearStatuses,
    setSelectedStatuses
  }
}

// Custom hook for execution status filtering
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

  return {
    selectedStatuses,
    toggleStatus,
    clearStatuses,
    setSelectedStatuses
  }
}
