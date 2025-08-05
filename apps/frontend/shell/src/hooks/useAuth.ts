import { useState, useEffect, useCallback } from 'react'
import { useGlobalState } from '@adx-core/global-state'
import { useEventBus } from '@adx-core/event-bus'
import { useMonitoring } from '@adx-core/monitoring'

interface User {
  id: string
  email: string
  name: string
  role: string
  permissions: string[]
  avatar?: string
  tenantId?: string
  lastLogin?: string
  isEmailVerified: boolean
}

interface AuthState {
  user: User | null
  isAuthenticated: boolean
  isLoading: boolean
  error: string | null
}

interface LoginCredentials {
  email: string
  password: string
  rememberMe?: boolean
}

interface RegisterCredentials {
  email: string
  password: string
  name: string
  confirmPassword: string
}

export const useAuth = () => {
  const [authState, setAuthState] = useState<AuthState>({
    user: null,
    isAuthenticated: false,
    isLoading: true,
    error: null,
  })

  const { setUser, clearUser } = useGlobalState()
  const eventBus = useEventBus()
  const { trackEvent } = useMonitoring()

  // Check if user has specific permission
  const hasPermission = useCallback((permission: string): boolean => {
    if (!authState.user) return false
    return authState.user.permissions.includes(permission) || authState.user.role === 'admin'
  }, [authState.user])

  // Check if user has any of the specified permissions
  const hasAnyPermission = useCallback((permissions: string[]): boolean => {
    if (!authState.user) return false
    if (authState.user.role === 'admin') return true
    return permissions.some(permission => authState.user!.permissions.includes(permission))
  }, [authState.user])

  // Get stored token
  const getStoredToken = (): string | null => {
    return localStorage.getItem('adx-auth-token') || sessionStorage.getItem('adx-auth-token')
  }

  // Store token
  const storeToken = (token: string, rememberMe: boolean = false) => {
    if (rememberMe) {
      localStorage.setItem('adx-auth-token', token)
      sessionStorage.removeItem('adx-auth-token')
    } else {
      sessionStorage.setItem('adx-auth-token', token)
      localStorage.removeItem('adx-auth-token')
    }
  }

  // Remove stored token
  const removeStoredToken = () => {
    localStorage.removeItem('adx-auth-token')
    sessionStorage.removeItem('adx-auth-token')
  }

  // API call helper with auth header
  const authFetch = async (url: string, options: RequestInit = {}) => {
    const token = getStoredToken()

    const headers = {
      'Content-Type': 'application/json',
      ...(token && { Authorization: `Bearer ${token}` }),
      ...options.headers,
    }

    const response = await fetch(url, {
      ...options,
      headers,
    })

    if (response.status === 401) {
      // Token expired or invalid
      await logout()
      throw new Error('Authentication expired')
    }

    return response
  }

  // Login function
  const login = useCallback(async (credentials: LoginCredentials): Promise<void> => {
    setAuthState(prev => ({ ...prev, isLoading: true, error: null }))

    try {
      const response = await fetch('/api/auth/login', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(credentials),
      })

      if (!response.ok) {
        const errorData = await response.json()
        throw new Error(errorData.message || 'Login failed')
      }

      const data = await response.json()
      const { user, token } = data

      // Store token
      storeToken(token, credentials.rememberMe || false)

      // Update state
      setAuthState({
        user,
        isAuthenticated: true,
        isLoading: false,
        error: null,
      })

      // Update global state
      setUser(user)

      // Emit login event
      eventBus.emit('auth:login', { user })

      // Track login
      trackEvent('user_login', {
        userId: user.id,
        email: user.email,
        timestamp: new Date().toISOString(),
        rememberMe: credentials.rememberMe || false,
      })

    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : 'Login failed'

      setAuthState(prev => ({
        ...prev,
        isLoading: false,
        error: errorMessage,
      }))

      // Track login failure
      trackEvent('user_login_failed', {
        email: credentials.email,
        error: errorMessage,
        timestamp: new Date().toISOString(),
      })

      throw error
    }
  }, [setUser, eventBus, trackEvent])

  // Register function
  const register = useCallback(async (credentials: RegisterCredentials): Promise<void> => {
    setAuthState(prev => ({ ...prev, isLoading: true, error: null }))

    try {
      const response = await fetch('/api/auth/register', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(credentials),
      })

      if (!response.ok) {
        const errorData = await response.json()
        throw new Error(errorData.message || 'Registration failed')
      }

      const data = await response.json()
      const { user, token } = data

      // Store token
      storeToken(token, false)

      // Update state
      setAuthState({
        user,
        isAuthenticated: true,
        isLoading: false,
        error: null,
      })

      // Update global state
      setUser(user)

      // Emit registration event
      eventBus.emit('auth:register', { user })

      // Track registration
      trackEvent('user_register', {
        userId: user.id,
        email: user.email,
        timestamp: new Date().toISOString(),
      })

    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : 'Registration failed'

      setAuthState(prev => ({
        ...prev,
        isLoading: false,
        error: errorMessage,
      }))

      // Track registration failure
      trackEvent('user_register_failed', {
        email: credentials.email,
        error: errorMessage,
        timestamp: new Date().toISOString(),
      })

      throw error
    }
  }, [setUser, eventBus, trackEvent])

  // Logout function
  const logout = useCallback(async (): Promise<void> => {
    const currentUser = authState.user

    try {
      // Call logout endpoint if user is authenticated
      if (authState.isAuthenticated) {
        await authFetch('/api/auth/logout', {
          method: 'POST',
        })
      }
    } catch (error) {
      console.error('Logout API call failed:', error)
      // Continue with local logout even if API call fails
    }

    // Clear token
    removeStoredToken()

    // Update state
    setAuthState({
      user: null,
      isAuthenticated: false,
      isLoading: false,
      error: null,
    })

    // Clear global state
    clearUser()

    // Emit logout event
    eventBus.emit('auth:logout', { user: currentUser })

    // Track logout
    if (currentUser) {
      trackEvent('user_logout', {
        userId: currentUser.id,
        timestamp: new Date().toISOString(),
      })
    }
  }, [authState.user, authState.isAuthenticated, clearUser, eventBus, trackEvent])

  // Refresh user data
  const refreshUser = useCallback(async (): Promise<void> => {
    const token = getStoredToken()
    if (!token) return

    try {
      const response = await authFetch('/api/auth/me')

      if (!response.ok) {
        throw new Error('Failed to fetch user data')
      }

      const user = await response.json()

      setAuthState(prev => ({
        ...prev,
        user,
        isAuthenticated: true,
        isLoading: false,
        error: null,
      }))

      setUser(user)

    } catch (error) {
      console.error('Failed to refresh user:', error)
      await logout()
    }
  }, [setUser, logout])

  // Check authentication status on mount
  useEffect(() => {
    const initializeAuth = async () => {
      const token = getStoredToken()

      if (!token) {
        setAuthState(prev => ({ ...prev, isLoading: false }))
        return
      }

      try {
        await refreshUser()
      } catch (error) {
        console.error('Auth initialization failed:', error)
        setAuthState(prev => ({ ...prev, isLoading: false }))
      }
    }

    initializeAuth()
  }, [refreshUser])

  // Listen for auth events from other micro-frontends
  useEffect(() => {
    const handleAuthEvent = (event: CustomEvent) => {
      const { type, payload } = event.detail

      switch (type) {
        case 'logout':
          logout()
          break
        case 'token-refresh':
          refreshUser()
          break
        case 'user-updated':
          if (payload.user) {
            setAuthState(prev => ({
              ...prev,
              user: { ...prev.user, ...payload.user }
            }))
            setUser(payload.user)
          }
          break
      }
    }

    eventBus.on('auth:event', handleAuthEvent)

    return () => {
      eventBus.off('auth:event', handleAuthEvent)
    }
  }, [logout, refreshUser, setUser, eventBus])

  // Update password
  const updatePassword = useCallback(async (currentPassword: string, newPassword: string): Promise<void> => {
    try {
      const response = await authFetch('/api/auth/update-password', {
        method: 'PUT',
        body: JSON.stringify({
          currentPassword,
          newPassword,
        }),
      })

      if (!response.ok) {
        const errorData = await response.json()
        throw new Error(errorData.message || 'Failed to update password')
      }

      trackEvent('password_updated', {
        userId: authState.user?.id,
        timestamp: new Date().toISOString(),
      })

    } catch (error) {
      trackEvent('password_update_failed', {
        userId: authState.user?.id,
        error: error instanceof Error ? error.message : 'Unknown error',
        timestamp: new Date().toISOString(),
      })
      throw error
    }
  }, [authState.user?.id, trackEvent])

  // Reset password
  const resetPassword = useCallback(async (email: string): Promise<void> => {
    try {
      const response = await fetch('/api/auth/reset-password', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({ email }),
      })

      if (!response.ok) {
        const errorData = await response.json()
        throw new Error(errorData.message || 'Failed to reset password')
      }

      trackEvent('password_reset_requested', {
        email,
        timestamp: new Date().toISOString(),
      })

    } catch (error) {
      trackEvent('password_reset_failed', {
        email,
        error: error instanceof Error ? error.message : 'Unknown error',
        timestamp: new Date().toISOString(),
      })
      throw error
    }
  }, [trackEvent])

  return {
    // State
    user: authState.user,
    isAuthenticated: authState.isAuthenticated,
    isLoading: authState.isLoading,
    error: authState.error,

    // Actions
    login,
    register,
    logout,
    refreshUser,
    updatePassword,
    resetPassword,

    // Permissions
    hasPermission,
    hasAnyPermission,

    // Utilities
    authFetch,
  }
}

export default useAuth
