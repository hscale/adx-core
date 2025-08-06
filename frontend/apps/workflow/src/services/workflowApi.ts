/**
 * ADX CORE - Workflow API Service
 * API client for workflow management operations
 */

import { httpClient, ApiResponse, ApiListResponse, PaginationParams } from '@adx-core/api-client'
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
  WorkflowListResponse,
  ExecutionListResponse,
  TemplateListResponse,
  WorkflowEvent,
  WorkflowEventType,
  ExecutionStatus,
  WorkflowStatus
} from '../types/workflow'

export class WorkflowApiService {
  private baseUrl = '/api/v1/workflows'

  // Workflow CRUD operations
  async getWorkflows(params: WorkflowSearchParams = {}): Promise<WorkflowListResponse> {
    const searchParams = new URLSearchParams()

    if (params.query) searchParams.append('query', params.query)
    if (params.status?.length) {
      params.status.forEach(status => searchParams.append('status', status))
    }
    if (params.tags?.length) {
      params.tags.forEach(tag => searchParams.append('tags', tag))
    }
    if (params.createdBy?.length) {
      params.createdBy.forEach(user => searchParams.append('createdBy', user))
    }
    if (params.dateRange) {
      searchParams.append('startDate', params.dateRange.start)
      searchParams.append('endDate', params.dateRange.end)
    }
    if (params.sortBy) searchParams.append('sortBy', params.sortBy)
    if (params.sortOrder) searchParams.append('sortOrder', params.sortOrder)
    if (params.page) searchParams.append('page', params.page.toString())
    if (params.limit) searchParams.append('limit', params.limit.toString())

    const response = await httpClient.get<WorkflowListResponse>(
      `${this.baseUrl}?${searchParams.toString()}`
    )
    return response.data
  }

  async getWorkflow(id: string): Promise<Workflow> {
    const response = await httpClient.get<Workflow>(`${this.baseUrl}/${id}`)
    return response.data
  }

  async createWorkflow(data: CreateWorkflowRequest): Promise<Workflow> {
    const response = await httpClient.post<Workflow>(this.baseUrl, data)
    return response.data
  }

  async updateWorkflow(id: string, data: UpdateWorkflowRequest): Promise<Workflow> {
    const response = await httpClient.patch<Workflow>(`${this.baseUrl}/${id}`, data)
    return response.data
  }

  async deleteWorkflow(id: string): Promise<void> {
    await httpClient.delete(`${this.baseUrl}/${id}`)
  }

  async duplicateWorkflow(id: string, name: string): Promise<Workflow> {
    const response = await httpClient.post<Workflow>(`${this.baseUrl}/${id}/duplicate`, { name })
    return response.data
  }

  async validateWorkflow(id: string): Promise<{ isValid: boolean; errors: string[] }> {
    const response = await httpClient.post<{ isValid: boolean; errors: string[] }>(
      `${this.baseUrl}/${id}/validate`
    )
    return response.data
  }

  // Workflow execution operations
  async getExecutions(params: ExecutionSearchParams = {}): Promise<ExecutionListResponse> {
    const searchParams = new URLSearchParams()

    if (params.workflowId) searchParams.append('workflowId', params.workflowId)
    if (params.status?.length) {
      params.status.forEach(status => searchParams.append('status', status))
    }
    if (params.dateRange) {
      searchParams.append('startDate', params.dateRange.start)
      searchParams.append('endDate', params.dateRange.end)
    }
    if (params.sortBy) searchParams.append('sortBy', params.sortBy)
    if (params.sortOrder) searchParams.append('sortOrder', params.sortOrder)
    if (params.page) searchParams.append('page', params.page.toString())
    if (params.limit) searchParams.append('limit', params.limit.toString())

    const response = await httpClient.get<ExecutionListResponse>(
      `${this.baseUrl}/executions?${searchParams.toString()}`
    )
    return response.data
  }

  async getExecution(workflowId: string, runId: string): Promise<WorkflowExecution> {
    const response = await httpClient.get<WorkflowExecution>(
      `${this.baseUrl}/${workflowId}/executions/${runId}`
    )
    return response.data
  }

  async startWorkflow(data: StartWorkflowRequest): Promise<WorkflowExecution> {
    const response = await httpClient.post<WorkflowExecution>(
      `${this.baseUrl}/${data.workflowId}/start`,
      data
    )
    return response.data
  }

  async terminateExecution(workflowId: string, runId: string, reason?: string): Promise<void> {
    await httpClient.post(`${this.baseUrl}/${workflowId}/executions/${runId}/terminate`, {
      reason
    })
  }

  async cancelExecution(workflowId: string, runId: string, reason?: string): Promise<void> {
    await httpClient.post(`${this.baseUrl}/${workflowId}/executions/${runId}/cancel`, {
      reason
    })
  }

  async signalExecution(
    workflowId: string,
    runId: string,
    signalName: string,
    input: any
  ): Promise<void> {
    await httpClient.post(`${this.baseUrl}/${workflowId}/executions/${runId}/signal`, {
      signalName,
      input
    })
  }

  async queryExecution(
    workflowId: string,
    runId: string,
    queryType: string
  ): Promise<any> {
    const response = await httpClient.post(
      `${this.baseUrl}/${workflowId}/executions/${runId}/query`,
      { queryType }
    )
    return response.data
  }

  async getExecutionHistory(
    workflowId: string,
    runId: string,
    maxEventId?: number
  ): Promise<any[]> {
    const params = maxEventId ? `?maxEventId=${maxEventId}` : ''
    const response = await httpClient.get<any[]>(
      `${this.baseUrl}/${workflowId}/executions/${runId}/history${params}`
    )
    return response.data
  }

  // Workflow template operations
  async getTemplates(params: PaginationParams = {}): Promise<TemplateListResponse> {
    const searchParams = new URLSearchParams()

    if (params.page) searchParams.append('page', params.page.toString())
    if (params.limit) searchParams.append('limit', params.limit.toString())
    if (params.sort) searchParams.append('sort', params.sort)
    if (params.order) searchParams.append('order', params.order)

    const response = await httpClient.get<TemplateListResponse>(
      `${this.baseUrl}/templates?${searchParams.toString()}`
    )
    return response.data
  }

  async getTemplate(id: string): Promise<WorkflowTemplate> {
    const response = await httpClient.get<WorkflowTemplate>(`${this.baseUrl}/templates/${id}`)
    return response.data
  }

  async createTemplate(data: Partial<WorkflowTemplate>): Promise<WorkflowTemplate> {
    const response = await httpClient.post<WorkflowTemplate>(`${this.baseUrl}/templates`, data)
    return response.data
  }

  async updateTemplate(id: string, data: Partial<WorkflowTemplate>): Promise<WorkflowTemplate> {
    const response = await httpClient.patch<WorkflowTemplate>(`${this.baseUrl}/templates/${id}`, data)
    return response.data
  }

  async deleteTemplate(id: string): Promise<void> {
    await httpClient.delete(`${this.baseUrl}/templates/${id}`)
  }

  async createWorkflowFromTemplate(templateId: string, data: CreateWorkflowRequest): Promise<Workflow> {
    const response = await httpClient.post<Workflow>(
      `${this.baseUrl}/templates/${templateId}/create-workflow`,
      data
    )
    return response.data
  }

  // Activity monitoring
  async getActivityMetrics(workflowId: string, dateRange?: { start: string; end: string }): Promise<ActivityMetrics[]> {
    const params = dateRange
      ? `?startDate=${dateRange.start}&endDate=${dateRange.end}`
      : ''

    const response = await httpClient.get<ActivityMetrics[]>(
      `${this.baseUrl}/${workflowId}/metrics/activities${params}`
    )
    return response.data
  }

  async getWorkflowMetrics(
    workflowId: string,
    dateRange?: { start: string; end: string }
  ): Promise<{
    totalExecutions: number
    successRate: number
    averageDuration: number
    throughput: number
    trends: Array<{ timestamp: string; value: number; metric: string }>
  }> {
    const params = dateRange
      ? `?startDate=${dateRange.start}&endDate=${dateRange.end}`
      : ''

    const response = await httpClient.get(
      `${this.baseUrl}/${workflowId}/metrics${params}`
    )
    return response.data
  }

  // Real-time subscriptions
  async subscribeToWorkflowEvents(
    workflowId: string,
    callback: (event: WorkflowEvent) => void
  ): Promise<() => void> {
    // Create WebSocket connection for real-time events
    const wsUrl = `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}/api/v1/workflows/${workflowId}/events`
    const ws = new WebSocket(wsUrl)

    ws.onmessage = (event) => {
      try {
        const workflowEvent: WorkflowEvent = JSON.parse(event.data)
        callback(workflowEvent)
      } catch (error) {
        console.error('Failed to parse workflow event:', error)
      }
    }

    ws.onerror = (error) => {
      console.error('WebSocket error:', error)
    }

    // Return cleanup function
    return () => {
      ws.close()
    }
  }

  async subscribeToExecutionEvents(
    workflowId: string,
    runId: string,
    callback: (event: WorkflowEvent) => void
  ): Promise<() => void> {
    const wsUrl = `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}/api/v1/workflows/${workflowId}/executions/${runId}/events`
    const ws = new WebSocket(wsUrl)

    ws.onmessage = (event) => {
      try {
        const workflowEvent: WorkflowEvent = JSON.parse(event.data)
        callback(workflowEvent)
      } catch (error) {
        console.error('Failed to parse execution event:', error)
      }
    }

    ws.onerror = (error) => {
      console.error('WebSocket error:', error)
    }

    return () => {
      ws.close()
    }
  }

  // Bulk operations
  async bulkUpdateWorkflows(
    workflowIds: string[],
    updates: Partial<UpdateWorkflowRequest>
  ): Promise<Workflow[]> {
    const response = await httpClient.patch<Workflow[]>(`${this.baseUrl}/bulk`, {
      workflowIds,
      updates
    })
    return response.data
  }

  async bulkDeleteWorkflows(workflowIds: string[]): Promise<void> {
    await httpClient.delete(`${this.baseUrl}/bulk`, {
      data: { workflowIds }
    })
  }

  async exportWorkflows(workflowIds: string[]): Promise<Blob> {
    const response = await httpClient.post(`${this.baseUrl}/export`,
      { workflowIds },
      { responseType: 'blob' }
    )
    return response.data
  }

  async importWorkflows(file: File): Promise<Workflow[]> {
    const formData = new FormData()
    formData.append('file', file)

    const response = await httpClient.post<Workflow[]>(`${this.baseUrl}/import`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data'
      }
    })
    return response.data
  }

  // Search and discovery
  async searchWorkflows(query: string, filters?: {
    tags?: string[]
    status?: WorkflowStatus[]
    dateRange?: { start: string; end: string }
  }): Promise<Workflow[]> {
    const params = new URLSearchParams({ query })

    if (filters?.tags?.length) {
      filters.tags.forEach(tag => params.append('tags', tag))
    }
    if (filters?.status?.length) {
      filters.status.forEach(status => params.append('status', status))
    }
    if (filters?.dateRange) {
      params.append('startDate', filters.dateRange.start)
      params.append('endDate', filters.dateRange.end)
    }

    const response = await httpClient.get<Workflow[]>(
      `${this.baseUrl}/search?${params.toString()}`
    )
    return response.data
  }

  async getWorkflowTags(): Promise<string[]> {
    const response = await httpClient.get<string[]>(`${this.baseUrl}/tags`)
    return response.data
  }

  async getWorkflowCategories(): Promise<string[]> {
    const response = await httpClient.get<string[]>(`${this.baseUrl}/categories`)
    return response.data
  }
}

// Export singleton instance
export const workflowApi = new WorkflowApiService()
