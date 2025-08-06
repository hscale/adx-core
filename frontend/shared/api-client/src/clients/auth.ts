import { apiRequest, ApiResponse } from '../utils/http'
import {
  LoginRequest,
  LoginResponse,
  RegisterRequest,
  RegisterResponse,
  RefreshTokenRequest,
  RefreshTokenResponse,
  ResetPasswordRequest,
  ResetPasswordResponse,
  VerifyEmailRequest,
  VerifyEmailResponse,
  User,
  UserProfile,
  UpdateProfileRequest
} from '../types/auth'

/**
 * Authentication API Client
 *
 * Provides type-safe methods for all authentication-related API calls
 * including login, registration, password management, and user profile operations
 */
export class AuthApiClient {
  /**
   * Authenticate user with email and password
   */
  async login(credentials: LoginRequest): Promise<LoginResponse> {
    const response = await apiRequest<LoginResponse>(
      'POST',
      '/auth/login',
      credentials
    )
    return response.data
  }

  /**
   * Register a new user account
   */
  async register(userData: RegisterRequest): Promise<RegisterResponse> {
    const response = await apiRequest<RegisterResponse>(
      'POST',
      '/auth/register',
      userData
    )
    return response.data
  }

  /**
   * Refresh authentication tokens
   */
  async refreshToken(request: RefreshTokenRequest): Promise<RefreshTokenResponse> {
    const response = await apiRequest<RefreshTokenResponse>(
      'POST',
      '/auth/refresh',
      request
    )
    return response.data
  }

  /**
   * Initiate password reset process
   */
  async requestPasswordReset(email: string): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'POST',
      '/auth/password-reset/request',
      { email }
    )
    return response.data
  }

  /**
   * Reset password with token
   */
  async resetPassword(request: ResetPasswordRequest): Promise<ResetPasswordResponse> {
    const response = await apiRequest<ResetPasswordResponse>(
      'POST',
      '/auth/password-reset/confirm',
      request
    )
    return response.data
  }

  /**
   * Verify email address
   */
  async verifyEmail(request: VerifyEmailRequest): Promise<VerifyEmailResponse> {
    const response = await apiRequest<VerifyEmailResponse>(
      'POST',
      '/auth/verify-email',
      request
    )
    return response.data
  }

  /**
   * Resend email verification
   */
  async resendEmailVerification(email: string): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'POST',
      '/auth/verify-email/resend',
      { email }
    )
    return response.data
  }

  /**
   * Logout user (invalidate tokens)
   */
  async logout(): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'POST',
      '/auth/logout'
    )
    return response.data
  }

  /**
   * Get current user profile
   */
  async getProfile(): Promise<UserProfile> {
    const response = await apiRequest<UserProfile>(
      'GET',
      '/auth/profile'
    )
    return response.data
  }

  /**
   * Update user profile
   */
  async updateProfile(profileData: UpdateProfileRequest): Promise<UserProfile> {
    const response = await apiRequest<UserProfile>(
      'PUT',
      '/auth/profile',
      profileData
    )
    return response.data
  }

  /**
   * Change user password
   */
  async changePassword(currentPassword: string, newPassword: string): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'PUT',
      '/auth/password',
      { currentPassword, newPassword }
    )
    return response.data
  }

  /**
   * Enable two-factor authentication
   */
  async enableTwoFactor(): Promise<{ qrCode: string; secret: string; backupCodes: string[] }> {
    const response = await apiRequest<{ qrCode: string; secret: string; backupCodes: string[] }>(
      'POST',
      '/auth/2fa/enable'
    )
    return response.data
  }

  /**
   * Confirm two-factor authentication setup
   */
  async confirmTwoFactor(code: string): Promise<{ backupCodes: string[] }> {
    const response = await apiRequest<{ backupCodes: string[] }>(
      'POST',
      '/auth/2fa/confirm',
      { code }
    )
    return response.data
  }

  /**
   * Disable two-factor authentication
   */
  async disableTwoFactor(password: string): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'POST',
      '/auth/2fa/disable',
      { password }
    )
    return response.data
  }

  /**
   * Verify two-factor authentication code during login
   */
  async verifyTwoFactor(sessionToken: string, code: string): Promise<LoginResponse> {
    const response = await apiRequest<LoginResponse>(
      'POST',
      '/auth/2fa/verify',
      { sessionToken, code }
    )
    return response.data
  }

  /**
   * Get user's active sessions
   */
  async getSessions(): Promise<Array<{
    id: string
    deviceName: string
    ipAddress: string
    userAgent: string
    lastActiveAt: string
    isCurrent: boolean
  }>> {
    const response = await apiRequest<Array<{
      id: string
      deviceName: string
      ipAddress: string
      userAgent: string
      lastActiveAt: string
      isCurrent: boolean
    }>>(
      'GET',
      '/auth/sessions'
    )
    return response.data
  }

  /**
   * Revoke a specific session
   */
  async revokeSession(sessionId: string): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'DELETE',
      `/auth/sessions/${sessionId}`
    )
    return response.data
  }

  /**
   * Revoke all sessions except current
   */
  async revokeAllSessions(): Promise<{ message: string }> {
    const response = await apiRequest<{ message: string }>(
      'DELETE',
      '/auth/sessions'
    )
    return response.data
  }

  /**
   * Check if user has specific permission
   */
  async checkPermission(permission: string, resource?: string): Promise<{ hasPermission: boolean }> {
    const params = new URLSearchParams({ permission })
    if (resource) {
      params.append('resource', resource)
    }

    const response = await apiRequest<{ hasPermission: boolean }>(
      'GET',
      `/auth/permissions/check?${params.toString()}`
    )
    return response.data
  }

  /**
   * Get user's roles and permissions
   */
  async getRolesAndPermissions(): Promise<{
    roles: Array<{
      id: string
      name: string
      description: string
      permissions: string[]
    }>
    permissions: string[]
  }> {
    const response = await apiRequest<{
      roles: Array<{
        id: string
        name: string
        description: string
        permissions: string[]
      }>
      permissions: string[]
    }>(
      'GET',
      '/auth/roles-permissions'
    )
    return response.data
  }
}

// Export singleton instance
export const authApi = new AuthApiClient()
