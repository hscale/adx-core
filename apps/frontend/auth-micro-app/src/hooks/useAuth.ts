import { useState, useEffect } from 'react'
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { authService } from '@/services/authService'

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
}

export interface AuthState {
  user: User | null
  token: string | null
  isAuthenticated: boolean
  isLoading: boolean
}

export const useAuth = () => {
  const queryClient = useQueryClient()
  const [authState, setAuthState] = useState<AuthState>({
    user: null,
    token: localStorage.getItem('auth_token'),
    isAuthenticated: false,
    isLoading: true,
  })

  // Query to get current user if token exists
  const { data: user, isLoading: isUserLoading } = useQuery({
    queryKey: ['auth', 'user'],
    queryFn: authService.getCurrentUser,
    enabled: !!authState.token,
    retry: false,
  })

  // Login mutation
  const loginMutation = useMutation({
    mutationFn: authService.login,
    onSuccess: (data) => {
      const { user, token } = data
      localStorage.setItem('auth_token', token)
      setAuthState({
        user,
        token,
        isAuthenticated: true,
        isLoading: false,
      })
      queryClient.setQueryData(['auth', 'user'], user)

      // Emit global auth event for shell application
      window.dispatchEvent(new CustomEvent('auth:login', {
        detail: { user, token }
      }))
    },
    onError: (error) => {
      console.error('Login failed:', error)
      throw error
    },
  })

  // Register mutation
  const registerMutation = useMutation({
    mutationFn: authService.register,
    onSuccess: (data) => {
      const { user, token } = data
      localStorage.setItem('auth_token', token)
      setAuthState({
        user,
        token,
        isAuthenticated: true,
        isLoading: false,
      })
      queryClient.setQueryData(['auth', 'user'], user)

      // Emit global auth event for shell application
      window.dispatchEvent(new CustomEvent('auth:register', {
        detail: { user, token }
      }))
    },
    onError: (error) => {
      console.error('Registration failed:', error)
      throw error
    },
  })

  // Logout mutation
  const logoutMutation = useMutation({
    mutationFn: authService.logout,
    onSuccess: () => {
      localStorage.removeItem('auth_token')
      setAuthState({
        user: null,
        token: null,
        isAuthenticated: false,
        isLoading: false,
      })
      queryClient.clear()

      // Emit global auth event for shell application
      window.dispatchEvent(new CustomEvent('auth:logout'))
    },
  })

  // Forgot password mutation
  const forgotPasswordMutation = useMutation({
    mutationFn: authService.forgotPassword,
  })

  // Reset password mutation
  const resetPasswordMutation = useMutation({
    mutationFn: authService.resetPassword,
  })

  // Update auth state when user data changes
  useEffect(() => {
    if (user) {
      setAuthState(prev => ({
        ...prev,
        user,
        isAuthenticated: true,
        isLoading: false,
      }))
    } else if (!isUserLoading && authState.token) {
      // Token exists but user fetch failed - token is invalid
      localStorage.removeItem('auth_token')
      setAuthState({
        user: null,
        token: null,
        isAuthenticated: false,
        isLoading: false,
      })
    } else if (!authState.token) {
      setAuthState(prev => ({
        ...prev,
        isLoading: false,
      }))
    }
  }, [user, isUserLoading, authState.token])

  // Listen for auth events from other micro-frontends or shell
  useEffect(() => {
    const handleAuthEvent = (event: CustomEvent) => {
      switch (event.type) {
        case 'auth:logout:global':
          localStorage.removeItem('auth_token')
          setAuthState({
            user: null,
            token: null,
            isAuthenticated: false,
            isLoading: false,
          })
          queryClient.clear()
          break
        case 'auth:token:refresh':
          const newToken = event.detail?.token
          if (newToken) {
            localStorage.setItem('auth_token', newToken)
            setAuthState(prev => ({
              ...prev,
              token: newToken,
            }))
          }
          break
      }
    }

    window.addEventListener('auth:logout:global', handleAuthEvent as EventListener)
    window.addEventListener('auth:token:refresh', handleAuthEvent as EventListener)

    return () => {
      window.removeEventListener('auth:logout:global', handleAuthEvent as EventListener)
      window.removeEventListener('auth:token:refresh', handleAuthEvent as EventListener)
    }
  }, [queryClient])

  return {
    // State
    user: authState.user,
    token: authState.token,
    isAuthenticated: authState.isAuthenticated,
    isLoading: authState.isLoading || isUserLoading,

    // Actions
    login: loginMutation.mutateAsync,
    register: registerMutation.mutateAsync,
    logout: logoutMutation.mutateAsync,
    forgotPassword: forgotPasswordMutation.mutateAsync,
    resetPassword: resetPasswordMutation.mutateAsync,

    // Mutation states
    isLoginLoading: loginMutation.isPending,
    isRegisterLoading: registerMutation.isPending,
    isLogoutLoading: logoutMutation.isPending,
    isForgotPasswordLoading: forgotPasswordMutation.isPending,
    isResetPasswordLoading: resetPasswordMutation.isPending,

    // Error states
    loginError: loginMutation.error,
    registerError: registerMutation.error,
    logoutError: logoutMutation.error,
    forgotPasswordError: forgotPasswordMutation.error,
    resetPasswordError: resetPasswordMutation.error,
  }
}
