/**
 * ADX CORE API Client
 * Enterprise-grade type-safe API client for multi-tenant applications
 */

// HTTP Client utilities
export {
  createHttpClient,
  initializeHttpClient,
  httpClient,
  apiRequest,
  ApiError,
  type HttpClientConfig,
  type AuthTokens,
  type TenantContext,
  type ApiResponse,
  type ApiErrorResponse,
} from './utils/http'

// API Clients
export { AuthApiClient, authApi } from './clients/auth'

// Type definitions
export {
  type User,
  type UserProfile,
  type LoginRequest,
  type LoginResponse,
  type RegisterRequest,
  type RegisterResponse,
  type RefreshTokenRequest,
  type RefreshTokenResponse,
  type ResetPasswordRequest,
  type ResetPasswordResponse,
  type VerifyEmailRequest,
  type VerifyEmailResponse,
  type UpdateProfileRequest,
  type Permission,
  type Role,
  type AuthError,
  type AuthErrorCode,
  type Session,
  type TwoFactorSetup,
  type TwoFactorVerification,
  type OAuthProvider,
  type OAuthAuthorizationRequest,
  type OAuthCallbackRequest,
  type Invitation,
  type InvitationAcceptance,
  AUTH_ERROR_CODES,
} from './types/auth'

// Common types
export interface PaginationParams {
  page?: number
  limit?: number
  sort?: string
  order?: 'asc' | 'desc'
}

export interface PaginationMeta {
  page: number
  limit: number
  total: number
  totalPages: number
  hasNext: boolean
  hasPrev: boolean
}

export interface ApiListResponse<T> {
  data: T[]
  meta: {
    pagination: PaginationMeta
    requestId: string
    timestamp: string
  }
}

// Error handling utilities
export function isApiError(error: unknown): error is ApiError {
  return error instanceof ApiError
}

export function getErrorMessage(error: unknown): string {
  if (isApiError(error)) {
    return error.message
  }
  if (error instanceof Error) {
    return error.message
  }
  return 'An unknown error occurred'
}

export function getErrorCode(error: unknown): string | undefined {
  if (isApiError(error)) {
    return error.code
  }
  return undefined
}
