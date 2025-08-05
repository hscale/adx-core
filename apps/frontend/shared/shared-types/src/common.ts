export interface ApiResponse<T = any> {
  data?: T
  error?: string
  message?: string
  timestamp: string
  requestId?: string
}

export interface PaginatedResponse<T> {
  items: T[]
  pagination: {
    page: number
    limit: number
    total: number
    totalPages: number
  }
}

export interface Notification {
  id: string
  type: 'info' | 'success' | 'warning' | 'error'
  title: string
  message: string
  read: boolean
  createdAt: string
  expiresAt?: string
}

export interface FeatureFlags {
  USE_AUTH_MICRO_FRONTEND: boolean
  USE_TENANT_MICRO_FRONTEND: boolean
  USE_FILE_MICRO_FRONTEND: boolean
  USE_USER_MICRO_FRONTEND: boolean
  USE_WORKFLOW_MICRO_FRONTEND: boolean
  USE_DASHBOARD_MICRO_FRONTEND: boolean
  USE_SETTINGS_MICRO_FRONTEND: boolean
  GRADUAL_ROLLOUT_PERCENTAGE: number
  PERFORMANCE_MONITORING: boolean
  ANALYTICS_ENABLED: boolean
}
