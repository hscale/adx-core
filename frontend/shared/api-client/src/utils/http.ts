import axios, { AxiosInstance, AxiosRequestConfig, AxiosResponse, AxiosError } from 'axios'

/**
 * API Error class for structured error handling
 */
export class ApiError extends Error {
  public readonly status: number
  public readonly code?: string
  public readonly details?: unknown

  constructor(message: string, status: number, code?: string, details?: unknown) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.code = code
    this.details = details
  }
}

/**
 * Authentication tokens interface
 */
export interface AuthTokens {
  accessToken: string
  refreshToken: string
  expiresAt: number
}

/**
 * Tenant context interface
 */
export interface TenantContext {
  id: string
  slug: string
  name: string
}

/**
 * HTTP client configuration
 */
export interface HttpClientConfig {
  baseURL: string
  timeout?: number
  onAuthRequired?: () => void
  onTenantRequired?: () => void
  onUnauthorized?: () => void
  getAuthTokens?: () => AuthTokens | null
  getTenantContext?: () => TenantContext | null
  setAuthTokens?: (tokens: AuthTokens | null) => void
}

/**
 * Create HTTP client with enterprise-grade features
 */
export function createHttpClient(config: HttpClientConfig): AxiosInstance {
  const {
    baseURL,
    timeout = 30000,
    onAuthRequired,
    onTenantRequired,
    onUnauthorized,
    getAuthTokens,
    getTenantContext,
    setAuthTokens,
  } = config

  const client = axios.create({
    baseURL,
    timeout,
    headers: {
      'Content-Type': 'application/json',
    },
  })

  // Request interceptor for auth and tenant context
  client.interceptors.request.use(
    (config) => {
      // Add authentication header
      const tokens = getAuthTokens?.()
      if (tokens?.accessToken) {
        config.headers.Authorization = `Bearer ${tokens.accessToken}`
      }

      // Add tenant context header
      const tenant = getTenantContext?.()
      if (tenant?.id) {
        config.headers['X-Tenant-ID'] = tenant.id
      }

      // Add request timestamp for audit logging
      config.headers['X-Request-ID'] = generateRequestId()
      config.headers['X-Request-Time'] = new Date().toISOString()

      return config
    },
    (error) => {
      return Promise.reject(error)
    }
  )

  // Response interceptor for error handling and token refresh
  client.interceptors.response.use(
    (response: AxiosResponse) => {
      return response
    },
    async (error: AxiosError) => {
      const originalRequest = error.config as AxiosRequestConfig & { _retry?: boolean }

      // Handle 401 Unauthorized
      if (error.response?.status === 401) {
        // If this is not a retry and we have refresh tokens
        if (!originalRequest._retry) {
          originalRequest._retry = true

          const tokens = getAuthTokens?.()
          if (tokens?.refreshToken) {
            try {
              // Attempt to refresh the token
              const response = await refreshAuthToken(tokens.refreshToken, baseURL)
              const newTokens: AuthTokens = {
                accessToken: response.data.accessToken,
                refreshToken: response.data.refreshToken,
                expiresAt: Date.now() + (response.data.expiresIn * 1000),
              }

              setAuthTokens?.(newTokens)

              // Retry the original request with new token
              if (originalRequest.headers) {
                originalRequest.headers.Authorization = `Bearer ${newTokens.accessToken}`
              }

              return client(originalRequest)
            } catch (refreshError) {
              // Refresh failed, clear tokens and redirect to login
              setAuthTokens?.(null)
              onUnauthorized?.()
              return Promise.reject(createApiError(error))
            }
          } else {
            // No refresh token available
            onAuthRequired?.()
            return Promise.reject(createApiError(error))
          }
        } else {
          // Retry already attempted, clear auth and redirect
          setAuthTokens?.(null)
          onUnauthorized?.()
          return Promise.reject(createApiError(error))
        }
      }

      // Handle 403 Forbidden (tenant access issues)
      if (error.response?.status === 403) {
        const errorData = error.response.data as any
        if (errorData?.code === 'TENANT_ACCESS_DENIED') {
          onTenantRequired?.()
        }
        return Promise.reject(createApiError(error))
      }

      // Handle other errors
      return Promise.reject(createApiError(error))
    }
  )

  return client
}

/**
 * Refresh authentication token
 */
async function refreshAuthToken(refreshToken: string, baseURL: string) {
  const refreshClient = axios.create({ baseURL })
  return refreshClient.post('/auth/refresh', { refreshToken })
}

/**
 * Create structured API error from Axios error
 */
function createApiError(error: AxiosError): ApiError {
  const response = error.response
  const data = response?.data as any

  const message = data?.message || error.message || 'An unknown error occurred'
  const status = response?.status || 500
  const code = data?.code || 'UNKNOWN_ERROR'
  const details = data?.details

  return new ApiError(message, status, code, details)
}

/**
 * Generate unique request ID for tracing
 */
function generateRequestId(): string {
  return `req_${Date.now()}_${Math.random().toString(36).substring(2, 15)}`
}

/**
 * Default HTTP client instance
 */
export let httpClient: AxiosInstance

/**
 * Initialize the default HTTP client
 */
export function initializeHttpClient(config: HttpClientConfig): void {
  httpClient = createHttpClient(config)
}

/**
 * Request/Response type helpers
 */
export interface ApiResponse<T = any> {
  data: T
  message?: string
  meta?: {
    pagination?: {
      page: number
      limit: number
      total: number
      totalPages: number
    }
    requestId: string
    timestamp: string
  }
}

export interface ApiErrorResponse {
  error: {
    message: string
    code: string
    details?: unknown
  }
  meta: {
    requestId: string
    timestamp: string
  }
}

/**
 * Generic API request wrapper with proper typing
 */
export async function apiRequest<T>(
  method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE',
  url: string,
  data?: unknown,
  config?: AxiosRequestConfig
): Promise<ApiResponse<T>> {
  if (!httpClient) {
    throw new Error('HTTP client not initialized. Call initializeHttpClient() first.')
  }

  const response = await httpClient.request<ApiResponse<T>>({
    method,
    url,
    data,
    ...config,
  })

  return response.data
}
