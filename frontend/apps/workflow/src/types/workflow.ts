/**
 * ADX CORE - Workflow Types
 * Type definitions for workflow management system
 */

// Base workflow types
export interface Workflow {
  id: string
  name: string
  description?: string
  version: string
  status: WorkflowStatus
  templateId?: string
  createdAt: string
  updatedAt: string
  createdBy: string
  tenantId: string
  tags: string[]
  metadata: Record<string, any>
  definition: WorkflowDefinition
  statistics: WorkflowStatistics
}

export enum WorkflowStatus {
  DRAFT = 'DRAFT',
  ACTIVE = 'ACTIVE',
  PAUSED = 'PAUSED',
  ARCHIVED = 'ARCHIVED',
  DEPRECATED = 'DEPRECATED'
}

export interface WorkflowDefinition {
  activities: Activity[]
  transitions: Transition[]
  startActivity: string
  endActivities: string[]
  timeouts?: WorkflowTimeouts
  retryPolicy?: RetryPolicy
  signals?: Signal[]
  queries?: Query[]
}

export interface Activity {
  id: string
  name: string
  type: ActivityType
  description?: string
  inputs: ActivityInput[]
  outputs: ActivityOutput[]
  configuration: Record<string, any>
  timeouts?: ActivityTimeouts
  retryPolicy?: RetryPolicy
  position: Position
}

export enum ActivityType {
  TASK = 'TASK',
  DECISION = 'DECISION',
  TIMER = 'TIMER',
  SIGNAL = 'SIGNAL',
  CHILD_WORKFLOW = 'CHILD_WORKFLOW',
  HUMAN_TASK = 'HUMAN_TASK',
  API_CALL = 'API_CALL',
  DATA_TRANSFORM = 'DATA_TRANSFORM'
}

export interface ActivityInput {
  name: string
  type: DataType
  required: boolean
  defaultValue?: any
  description?: string
}

export interface ActivityOutput {
  name: string
  type: DataType
  description?: string
}

export enum DataType {
  STRING = 'STRING',
  NUMBER = 'NUMBER',
  BOOLEAN = 'BOOLEAN',
  OBJECT = 'OBJECT',
  ARRAY = 'ARRAY',
  DATE = 'DATE',
  FILE = 'FILE'
}

export interface Transition {
  id: string
  from: string
  to: string
  condition?: string
  label?: string
}

export interface Position {
  x: number
  y: number
}

export interface WorkflowTimeouts {
  workflowExecutionTimeout?: string
  workflowRunTimeout?: string
  workflowTaskTimeout?: string
}

export interface ActivityTimeouts {
  scheduleToCloseTimeout?: string
  scheduleToStartTimeout?: string
  startToCloseTimeout?: string
  heartbeatTimeout?: string
}

export interface RetryPolicy {
  initialInterval: string
  backoffCoefficient: number
  maximumInterval: string
  maximumAttempts: number
  nonRetryableErrorTypes?: string[]
}

export interface Signal {
  name: string
  type: DataType
  description?: string
}

export interface Query {
  name: string
  returnType: DataType
  description?: string
}

export interface WorkflowStatistics {
  totalExecutions: number
  successfulExecutions: number
  failedExecutions: number
  averageExecutionTime: number
  lastExecutionTime?: string
}

// Workflow execution types
export interface WorkflowExecution {
  workflowId: string
  runId: string
  executionId: string
  status: ExecutionStatus
  startTime: string
  endTime?: string
  closeTime?: string
  duration?: number
  input: Record<string, any>
  result?: Record<string, any>
  error?: ExecutionError
  history: HistoryEvent[]
  activities: ActivityExecution[]
  parentExecution?: ParentExecution
  searchAttributes: Record<string, any>
  memo: Record<string, any>
}

export enum ExecutionStatus {
  RUNNING = 'RUNNING',
  COMPLETED = 'COMPLETED',
  FAILED = 'FAILED',
  CANCELED = 'CANCELED',
  TERMINATED = 'TERMINATED',
  CONTINUED_AS_NEW = 'CONTINUED_AS_NEW',
  TIMED_OUT = 'TIMED_OUT'
}

export interface ExecutionError {
  message: string
  type: string
  stackTrace?: string
  cause?: ExecutionError
  source: string
  activityId?: string
}

export interface HistoryEvent {
  eventId: number
  timestamp: string
  eventType: string
  taskId?: number
  attributes: Record<string, any>
}

export interface ActivityExecution {
  activityId: string
  activityType: string
  status: ActivityExecutionStatus
  startTime: string
  endTime?: string
  duration?: number
  input: Record<string, any>
  result?: Record<string, any>
  error?: ExecutionError
  attempt: number
  maxAttempts: number
  retryState: RetryState
}

export enum ActivityExecutionStatus {
  SCHEDULED = 'SCHEDULED',
  STARTED = 'STARTED',
  COMPLETED = 'COMPLETED',
  FAILED = 'FAILED',
  TIMED_OUT = 'TIMED_OUT',
  CANCELED = 'CANCELED'
}

export interface RetryState {
  attempt: number
  lastFailure?: ExecutionError
  nextRetryTime?: string
  backoffCoefficient: number
}

export interface ParentExecution {
  workflowId: string
  runId: string
  namespace: string
}

// Workflow template types
export interface WorkflowTemplate {
  id: string
  name: string
  description: string
  category: string
  version: string
  isPublic: boolean
  createdAt: string
  updatedAt: string
  createdBy: string
  tenantId: string
  tags: string[]
  definition: WorkflowDefinition
  parameters: TemplateParameter[]
  usage: TemplateUsage
  rating: number
  reviewCount: number
}

export interface TemplateParameter {
  name: string
  type: DataType
  required: boolean
  defaultValue?: any
  description: string
  validation?: ParameterValidation
}

export interface ParameterValidation {
  min?: number
  max?: number
  pattern?: string
  options?: string[]
}

export interface TemplateUsage {
  totalInstances: number
  activeInstances: number
  lastUsed?: string
}

// Activity monitoring types
export interface ActivityMetrics {
  activityId: string
  activityName: string
  totalExecutions: number
  successfulExecutions: number
  failedExecutions: number
  averageExecutionTime: number
  errorRate: number
  throughput: number
  lastExecution?: string
  trends: MetricTrend[]
}

export interface MetricTrend {
  timestamp: string
  value: number
  metric: string
}

// Search and filter types
export interface WorkflowSearchParams {
  query?: string
  status?: WorkflowStatus[]
  tags?: string[]
  createdBy?: string[]
  dateRange?: DateRange
  sortBy?: WorkflowSortField
  sortOrder?: SortOrder
  page?: number
  limit?: number
}

export interface ExecutionSearchParams {
  workflowId?: string
  status?: ExecutionStatus[]
  dateRange?: DateRange
  sortBy?: ExecutionSortField
  sortOrder?: SortOrder
  page?: number
  limit?: number
}

export interface DateRange {
  start: string
  end: string
}

export enum WorkflowSortField {
  NAME = 'name',
  CREATED_AT = 'createdAt',
  UPDATED_AT = 'updatedAt',
  STATUS = 'status',
  EXECUTIONS = 'executions'
}

export enum ExecutionSortField {
  START_TIME = 'startTime',
  END_TIME = 'endTime',
  DURATION = 'duration',
  STATUS = 'status'
}

export enum SortOrder {
  ASC = 'asc',
  DESC = 'desc'
}

// API response types
export interface WorkflowListResponse {
  workflows: Workflow[]
  total: number
  page: number
  limit: number
  hasMore: boolean
}

export interface ExecutionListResponse {
  executions: WorkflowExecution[]
  total: number
  page: number
  limit: number
  hasMore: boolean
}

export interface TemplateListResponse {
  templates: WorkflowTemplate[]
  total: number
  page: number
  limit: number
  hasMore: boolean
}

// Workflow builder types
export interface WorkflowBuilderState {
  workflow: Workflow
  selectedActivity?: string
  isDirty: boolean
  validationErrors: ValidationError[]
}

export interface ValidationError {
  type: 'error' | 'warning'
  message: string
  activityId?: string
  field?: string
}

// Form types
export interface CreateWorkflowRequest {
  name: string
  description?: string
  templateId?: string
  definition?: Partial<WorkflowDefinition>
  tags?: string[]
  metadata?: Record<string, any>
}

export interface UpdateWorkflowRequest {
  name?: string
  description?: string
  status?: WorkflowStatus
  definition?: Partial<WorkflowDefinition>
  tags?: string[]
  metadata?: Record<string, any>
}

export interface StartWorkflowRequest {
  workflowId: string
  input: Record<string, any>
  taskQueue?: string
  workflowIdReusePolicy?: WorkflowIdReusePolicy
  workflowExecutionTimeout?: string
  workflowRunTimeout?: string
  workflowTaskTimeout?: string
  memo?: Record<string, any>
  searchAttributes?: Record<string, any>
}

export enum WorkflowIdReusePolicy {
  ALLOW_DUPLICATE = 'ALLOW_DUPLICATE',
  ALLOW_DUPLICATE_FAILED_ONLY = 'ALLOW_DUPLICATE_FAILED_ONLY',
  REJECT_DUPLICATE = 'REJECT_DUPLICATE',
  TERMINATE_IF_RUNNING = 'TERMINATE_IF_RUNNING'
}

// Event types for real-time updates
export interface WorkflowEvent {
  type: WorkflowEventType
  workflowId: string
  timestamp: string
  data: any
}

export enum WorkflowEventType {
  WORKFLOW_STARTED = 'WORKFLOW_STARTED',
  WORKFLOW_COMPLETED = 'WORKFLOW_COMPLETED',
  WORKFLOW_FAILED = 'WORKFLOW_FAILED',
  WORKFLOW_TERMINATED = 'WORKFLOW_TERMINATED',
  ACTIVITY_STARTED = 'ACTIVITY_STARTED',
  ACTIVITY_COMPLETED = 'ACTIVITY_COMPLETED',
  ACTIVITY_FAILED = 'ACTIVITY_FAILED',
  SIGNAL_RECEIVED = 'SIGNAL_RECEIVED'
}
