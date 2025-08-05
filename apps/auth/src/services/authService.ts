import axios from 'axios'

const BFF_BASE_URL = process.env.NODE_ENV === 'development'
  ? 'http://localhost:4001' // Auth BFF port
  : '/api/auth'

const api = axios.create({
  baseURL: BFF_BASE_URL,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
})

// Add request interceptor for auth token
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('auth_token')
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

// Add response interceptor for error handling
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      // Token expired or invalid
      localStorage.removeItem('auth_token')
      window.dispatchEvent(new CustomEvent('auth:logout:global'))
    }
    return Promise.reject(error)
  }
)

export interface LoginCredentials {
  email: string
  password: string
}

export interface RegisterData {
  email: string
  password: string
  confirmPassword: string
  firstName: string
  lastName: string
}

export interface User {
  id: string
  email: string
  firstName: string
  lastName: string
  tenantId: string
  roles: string[]
  createdAt: string
  updatedAt: string
}

export interface AuthResponse {
  user: User
  token: string
  refreshToken: string
  expiresIn: number
}

export interface ForgotPasswordRequest {
  email: string
}

export interface ResetPasswordRequest {
  token: string
  password: string
  confirmPassword: string
}

export const authService = {
  /**
   * Login with email and password
   */
  async login(credentials: LoginCredentials): Promise<AuthResponse> {
    try {
      const response = await api.post('/login', credentials)
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Login failed'
      )
    }
  },

  /**
   * Register new user
   */
  async register(data: RegisterData): Promise<AuthResponse> {
    try {
      const response = await api.post('/register', data)
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Registration failed'
      )
    }
  },

  /**
   * Get current authenticated user
   */
  async getCurrentUser(): Promise<User> {
    try {
      const response = await api.get('/me')
      return response.data.user
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to get user information'
      )
    }
  },

  /**
   * Logout current user
   */
  async logout(): Promise<void> {
    try {
      await api.post('/logout')
    } catch (error: any) {
      // Even if logout fails on server, we still clear local data
      console.warn('Logout request failed:', error)
    }
  },

  /**
   * Send forgot password email
   */
  async forgotPassword(data: ForgotPasswordRequest): Promise<{ message: string }> {
    try {
      const response = await api.post('/forgot-password', data)
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to send password reset email'
      )
    }
  },

  /**
   * Reset password with token
   */
  async resetPassword(data: ResetPasswordRequest): Promise<{ message: string }> {
    try {
      const response = await api.post('/reset-password', data)
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to reset password'
      )
    }
  },

  /**
   * Refresh authentication token
   */
  async refreshToken(): Promise<{ token: string; expiresIn: number }> {
    try {
      const response = await api.post('/refresh-token')
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to refresh token'
      )
    }
  },

  /**
   * Verify email with token
   */
  async verifyEmail(token: string): Promise<{ message: string }> {
    try {
      const response = await api.post('/verify-email', { token })
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to verify email'
      )
    }
  },

  /**
   * Resend email verification
   */
  async resendVerification(): Promise<{ message: string }> {
    try {
      const response = await api.post('/resend-verification')
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to resend verification email'
      )
    }
  },

  /**
   * Change password for authenticated user
   */
  async changePassword(data: {
    currentPassword: string
    newPassword: string
    confirmPassword: string
  }): Promise<{ message: string }> {
    try {
      const response = await api.post('/change-password', data)
      return response.data
    } catch (error: any) {
      throw new Error(
        error.response?.data?.message ||
        error.response?.data?.error ||
        'Failed to change password'
      )
    }
  },

  /**
   * Health check for auth service
   */
  async getHealth(): Promise<{ status: string; timestamp: string }> {
    try {
      const response = await api.get('/health')
      return response.data
    } catch (error: any) {
      throw new Error('Auth service is not available')
    }
  },
}
