// Auth Micro-Frontend Types

export interface AuthState {
  isLoading: boolean
  error: string | null
}

export interface AuthConfig {
  apiUrl: string
  features: {
    registration: boolean
    passwordReset: boolean
    emailVerification: boolean
    socialLogin: boolean
  }
}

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
  isEmailVerified: boolean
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

export interface ChangePasswordRequest {
  currentPassword: string
  newPassword: string
  confirmPassword: string
}

export interface EmailVerificationRequest {
  token: string
}

// Event types for micro-frontend communication
export interface AuthEvent {
  type: 'login' | 'logout' | 'register' | 'tokenRefresh'
  payload?: {
    user?: User
    token?: string
    redirect?: string
  }
}

// API Response types
export interface ApiResponse<T = any> {
  success: boolean
  data: T
  message?: string
  error?: string
}

export interface ApiError {
  message: string
  code?: string
  field?: string
  details?: Record<string, any>
}

// Form validation types
export interface ValidationError {
  field: string
  message: string
}

// Auth context types
export interface AuthContextType {
  user: User | null
  token: string | null
  isAuthenticated: boolean
  isLoading: boolean
  login: (credentials: LoginCredentials) => Promise<void>
  register: (data: RegisterData) => Promise<void>
  logout: () => Promise<void>
  forgotPassword: (data: ForgotPasswordRequest) => Promise<void>
  resetPassword: (data: ResetPasswordRequest) => Promise<void>
  changePassword: (data: ChangePasswordRequest) => Promise<void>
  verifyEmail: (data: EmailVerificationRequest) => Promise<void>
  resendVerification: () => Promise<void>
  refreshToken: () => Promise<void>
}

// Component prop types
export interface AuthFormProps {
  onSubmit: (data: any) => Promise<void>
  isLoading: boolean
  error?: string | null
}

export interface AuthLayoutProps {
  children: React.ReactNode
  title: string
  subtitle?: string
  showBackButton?: boolean
  backButtonText?: string
  backButtonHref?: string
}

// Hook return types
export interface UseAuthReturn extends AuthContextType {
  // Mutation states
  isLoginLoading: boolean
  isRegisterLoading: boolean
  isLogoutLoading: boolean
  isForgotPasswordLoading: boolean
  isResetPasswordLoading: boolean
  isChangePasswordLoading: boolean
  isEmailVerificationLoading: boolean

  // Error states
  loginError: Error | null
  registerError: Error | null
  logoutError: Error | null
  forgotPasswordError: Error | null
  resetPasswordError: Error | null
  changePasswordError: Error | null
  emailVerificationError: Error | null
}

// Service types
export interface AuthServiceConfig {
  baseURL: string
  timeout: number
  retries: number
}

export interface TokenPayload {
  sub: string
  email: string
  tenantId: string
  roles: string[]
  exp: number
  iat: number
}

// Storage types
export interface AuthStorage {
  getToken: () => string | null
  setToken: (token: string) => void
  removeToken: () => void
  getRefreshToken: () => string | null
  setRefreshToken: (token: string) => void
  removeRefreshToken: () => void
}

// Security types
export interface SecurityConfig {
  tokenExpiry: number
  refreshThreshold: number
  maxRetries: number
  lockoutDuration: number
}

// Feature flags for auth
export interface AuthFeatureFlags {
  enableRegistration: boolean
  enablePasswordReset: boolean
  enableEmailVerification: boolean
  enableSocialLogin: boolean
  enableTwoFactor: boolean
  enableRememberMe: boolean
}
