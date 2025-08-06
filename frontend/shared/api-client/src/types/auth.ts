/**
 * ADX CORE - Authentication Type Definitions
 *
 * Type-safe interfaces for all authentication-related API operations
 * Supporting multi-tenant enterprise authentication patterns
 */

/**
 * Base user interface
 */
export interface User {
  id: string
  email: string
  emailVerified: boolean
  firstName: string
  lastName: string
  avatar?: string
  status: 'active' | 'inactive' | 'suspended'
  createdAt: string
  updatedAt: string
  lastLoginAt?: string
}

/**
 * Extended user profile with additional fields
 */
export interface UserProfile extends User {
  phone?: string
  timezone: string
  locale: string
  twoFactorEnabled: boolean
  preferences: {
    theme: 'light' | 'dark' | 'system'
    notifications: {
      email: boolean
      push: boolean
      sms: boolean
    }
    dashboard: {
      layout: 'default' | 'compact' | 'expanded'
      widgets: string[]
    }
  }
  tenants: Array<{
    id: string
    name: string
    slug: string
    role: string
    permissions: string[]
    isDefault: boolean
  }>
}

/**
 * Login request payload
 */
export interface LoginRequest {
  email: string
  password: string
  tenantSlug?: string
  rememberMe?: boolean
  deviceName?: string
}

/**
 * Login response with tokens and user data
 */
export interface LoginResponse {
  user: User
  tokens: {
    accessToken: string
    refreshToken: string
    expiresIn: number
    tokenType: 'Bearer'
  }
  tenant?: {
    id: string
    name: string
    slug: string
    role: string
    permissions: string[]
  }
  requiresTwoFactor?: boolean
  sessionToken?: string // Used for 2FA flow
}

/**
 * User registration request
 */
export interface RegisterRequest {
  email: string
  password: string
  firstName: string
  lastName: string
  tenantName?: string
  tenantSlug?: string
  phone?: string
  timezone?: string
  locale?: string
  invitationToken?: string
  acceptTerms: boolean
  acceptPrivacy: boolean
}

/**
 * Registration response
 */
export interface RegisterResponse {
  user: User
  tenant?: {
    id: string
    name: string
    slug: string
    role: string
  }
  requiresEmailVerification: boolean
  tokens?: {
    accessToken: string
    refreshToken: string
    expiresIn: number
    tokenType: 'Bearer'
  }
  message: string
}

/**
 * Token refresh request
 */
export interface RefreshTokenRequest {
  refreshToken: string
}

/**
 * Token refresh response
 */
export interface RefreshTokenResponse {
  accessToken: string
  refreshToken: string
  expiresIn: number
  tokenType: 'Bearer'
}

/**
 * Password reset request
 */
export interface ResetPasswordRequest {
  token: string
  newPassword: string
  confirmPassword: string
}

/**
 * Password reset response
 */
export interface ResetPasswordResponse {
  message: string
  success: boolean
}

/**
 * Email verification request
 */
export interface VerifyEmailRequest {
  token: string
  email: string
}

/**
 * Email verification response
 */
export interface VerifyEmailResponse {
  message: string
  success: boolean
  tokens?: {
    accessToken: string
    refreshToken: string
    expiresIn: number
    tokenType: 'Bearer'
  }
}

/**
 * Profile update request
 */
export interface UpdateProfileRequest {
  firstName?: string
  lastName?: string
  phone?: string
  timezone?: string
  locale?: string
  avatar?: string
  preferences?: {
    theme?: 'light' | 'dark' | 'system'
    notifications?: {
      email?: boolean
      push?: boolean
      sms?: boolean
    }
    dashboard?: {
      layout?: 'default' | 'compact' | 'expanded'
      widgets?: string[]
    }
  }
}

/**
 * Permission check types
 */
export interface Permission {
  id: string
  name: string
  description: string
  resource?: string
  action: string
}

export interface Role {
  id: string
  name: string
  description: string
  permissions: Permission[]
  tenantId?: string
  isSystemRole: boolean
}

/**
 * Authentication error types
 */
export interface AuthError {
  code: string
  message: string
  details?: {
    field?: string
    attempts?: number
    lockoutUntil?: string
    requiresTwoFactor?: boolean
  }
}

/**
 * Common auth error codes
 */
export const AUTH_ERROR_CODES = {
  INVALID_CREDENTIALS: 'INVALID_CREDENTIALS',
  ACCOUNT_LOCKED: 'ACCOUNT_LOCKED',
  ACCOUNT_SUSPENDED: 'ACCOUNT_SUSPENDED',
  EMAIL_NOT_VERIFIED: 'EMAIL_NOT_VERIFIED',
  TWO_FACTOR_REQUIRED: 'TWO_FACTOR_REQUIRED',
  INVALID_TWO_FACTOR_CODE: 'INVALID_TWO_FACTOR_CODE',
  TOKEN_EXPIRED: 'TOKEN_EXPIRED',
  TOKEN_INVALID: 'TOKEN_INVALID',
  TENANT_ACCESS_DENIED: 'TENANT_ACCESS_DENIED',
  TENANT_NOT_FOUND: 'TENANT_NOT_FOUND',
  PASSWORD_TOO_WEAK: 'PASSWORD_TOO_WEAK',
  EMAIL_ALREADY_EXISTS: 'EMAIL_ALREADY_EXISTS',
  INVITATION_INVALID: 'INVITATION_INVALID',
  INVITATION_EXPIRED: 'INVITATION_EXPIRED',
} as const

export type AuthErrorCode = typeof AUTH_ERROR_CODES[keyof typeof AUTH_ERROR_CODES]

/**
 * Session information
 */
export interface Session {
  id: string
  userId: string
  deviceName: string
  deviceType: 'web' | 'mobile' | 'desktop' | 'api'
  ipAddress: string
  userAgent: string
  location?: {
    country: string
    city: string
    region: string
  }
  createdAt: string
  lastActiveAt: string
  expiresAt: string
  isCurrent: boolean
}

/**
 * Two-factor authentication types
 */
export interface TwoFactorSetup {
  secret: string
  qrCode: string
  backupCodes: string[]
  setupToken: string
}

export interface TwoFactorVerification {
  code: string
  sessionToken?: string
  backupCode?: boolean
}

/**
 * OAuth provider types
 */
export interface OAuthProvider {
  id: string
  name: string
  displayName: string
  enabled: boolean
  clientId: string
  authorizeUrl: string
  scope: string[]
}

export interface OAuthAuthorizationRequest {
  provider: string
  redirectUri: string
  state: string
  tenantSlug?: string
}

export interface OAuthCallbackRequest {
  provider: string
  code: string
  state: string
  redirectUri: string
}

/**
 * Multi-tenant context types
 */
export interface TenantContext {
  id: string
  name: string
  slug: string
  domain?: string
  settings: {
    allowSelfRegistration: boolean
    requireEmailVerification: boolean
    passwordPolicy: {
      minLength: number
      requireUppercase: boolean
      requireLowercase: boolean
      requireNumbers: boolean
      requireSymbols: boolean
      maxAge?: number
    }
    twoFactorPolicy: 'disabled' | 'optional' | 'required'
    sessionTimeout: number
    allowedDomains?: string[]
  }
  features: string[]
  subscription: {
    plan: string
    status: 'active' | 'past_due' | 'canceled' | 'unpaid'
    trialEndsAt?: string
    currentPeriodEnd: string
  }
}

/**
 * Invitation types
 */
export interface Invitation {
  id: string
  email: string
  tenantId: string
  tenantName: string
  role: string
  invitedBy: {
    id: string
    name: string
    email: string
  }
  status: 'pending' | 'accepted' | 'expired' | 'revoked'
  expiresAt: string
  createdAt: string
  acceptedAt?: string
}

export interface InvitationAcceptance {
  token: string
  firstName: string
  lastName: string
  password: string
  acceptTerms: boolean
  acceptPrivacy: boolean
}
