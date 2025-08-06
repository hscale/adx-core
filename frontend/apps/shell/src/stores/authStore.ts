import { create } from 'zustand'
import { persist, createJSONStorage } from 'zustand/middleware'
import {
  User,
  UserProfile,
  AuthTokens,
  TenantContext as ApiTenantContext,
  authApi,
  LoginRequest,
  RegisterRequest,
  isApiError,
  getErrorMessage
} from '@adx-core/api-client'

/**
 * Authentication state interface
 */
export interface AuthState {
  // Authentication status
  isAuthenticated: boolean
  isLoading: boolean

  // User data
  user: User | null
  profile: UserProfile | null

  // Tokens
  tokens: AuthTokens | null

  // Tenant context
  currentTenant: ApiTenantContext | null
  availableTenants: ApiTenantContext[]

  // Error handling
  error: string | null

  // Actions
  login: (credentials: LoginRequest) => Promise<void>
  register: (userData: RegisterRequest) => Promise<void>
  logout: () => Promise<void>
  refreshTokens: () => Promise<void>
  loadProfile: () => Promise<void>
  updateProfile: (data: Partial<UserProfile>) => Promise<void>
  switchTenant: (tenantId: string) => Promise<void>
  clearError: () => void
  setLoading: (loading: boolean) => void

  // Token management
  setTokens: (tokens: AuthTokens | null) => void
  getAccessToken: () => string | null
  isTokenExpired: () => boolean
}

/**
 * Authentication store with persistence
 */
export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      // Initial state
      isAuthenticated: false,
      isLoading: false,
      user: null,
      profile: null,
      tokens: null,
      currentTenant: null,
      availableTenants: [],
      error: null,

      // Authentication actions
      login: async (credentials: LoginRequest) => {
        try {
          set({ isLoading: true, error: null })

          const response = await authApi.login(credentials)

          const tokens: AuthTokens = {
            accessToken: response.tokens.accessToken,
            refreshToken: response.tokens.refreshToken,
            expiresAt: Date.now() + (response.tokens.expiresIn * 1000),
          }

          const tenant: ApiTenantContext | null = response.tenant ? {
            id: response.tenant.id,
            name: response.tenant.name,
            slug: response.tenant.slug,
          } : null

          set({
            isAuthenticated: true,
            user: response.user,
            tokens,
            currentTenant: tenant,
            isLoading: false,
            error: null,
          })

          // Load full profile after login
          await get().loadProfile()

        } catch (error) {
          const errorMessage = getErrorMessage(error)
          set({
            isAuthenticated: false,
            user: null,
            tokens: null,
            currentTenant: null,
            isLoading: false,
            error: errorMessage,
          })
          throw error
        }
      },

      register: async (userData: RegisterRequest) => {
        try {
          set({ isLoading: true, error: null })

          const response = await authApi.register(userData)

          // If registration provides tokens (auto-login)
          if (response.tokens) {
            const tokens: AuthTokens = {
              accessToken: response.tokens.accessToken,
              refreshToken: response.tokens.refreshToken,
              expiresAt: Date.now() + (response.tokens.expiresIn * 1000),
            }

            const tenant: ApiTenantContext | null = response.tenant ? {
              id: response.tenant.id,
              name: response.tenant.name,
              slug: response.tenant.slug,
            } : null

            set({
              isAuthenticated: true,
              user: response.user,
              tokens,
              currentTenant: tenant,
              isLoading: false,
              error: null,
            })

            await get().loadProfile()
          } else {
            // Registration successful but requires email verification
            set({
              isLoading: false,
              error: null,
            })
          }

        } catch (error) {
          const errorMessage = getErrorMessage(error)
          set({
            isAuthenticated: false,
            user: null,
            tokens: null,
            currentTenant: null,
            isLoading: false,
            error: errorMessage,
          })
          throw error
        }
      },

      logout: async () => {
        try {
          set({ isLoading: true })

          // Call logout API to invalidate tokens
          await authApi.logout()

        } catch (error) {
          // Even if logout API fails, clear local state
          console.warn('Logout API failed:', error)
        } finally {
          // Clear all auth state
          set({
            isAuthenticated: false,
            isLoading: false,
            user: null,
            profile: null,
            tokens: null,
            currentTenant: null,
            availableTenants: [],
            error: null,
          })
        }
      },

      refreshTokens: async () => {
        const { tokens } = get()

        if (!tokens?.refreshToken) {
          throw new Error('No refresh token available')
        }

        try {
          const response = await authApi.refreshToken({
            refreshToken: tokens.refreshToken,
          })

          const newTokens: AuthTokens = {
            accessToken: response.accessToken,
            refreshToken: response.refreshToken,
            expiresAt: Date.now() + (response.expiresIn * 1000),
          }

          set({ tokens: newTokens })

        } catch (error) {
          // Refresh failed, clear auth state
          set({
            isAuthenticated: false,
            user: null,
            profile: null,
            tokens: null,
            currentTenant: null,
            availableTenants: [],
          })
          throw error
        }
      },

      loadProfile: async () => {
        try {
          const profile = await authApi.getProfile()

          // Extract available tenants from profile
          const availableTenants: ApiTenantContext[] = profile.tenants.map(t => ({
            id: t.id,
            name: t.name,
            slug: t.slug,
          }))

          // Set default tenant if none selected
          const { currentTenant } = get()
          const defaultTenant = availableTenants.find(t =>
            profile.tenants.find(pt => pt.id === t.id)?.isDefault
          ) || availableTenants[0]

          set({
            profile,
            availableTenants,
            currentTenant: currentTenant || defaultTenant || null,
          })

        } catch (error) {
          console.error('Failed to load profile:', error)
          // Don't throw here to avoid breaking auth flow
        }
      },

      updateProfile: async (data: Partial<UserProfile>) => {
        try {
          set({ isLoading: true, error: null })

          const updatedProfile = await authApi.updateProfile(data)

          set({
            profile: updatedProfile,
            user: updatedProfile, // Update user data as well
            isLoading: false,
          })

        } catch (error) {
          const errorMessage = getErrorMessage(error)
          set({
            isLoading: false,
            error: errorMessage,
          })
          throw error
        }
      },

      switchTenant: async (tenantId: string) => {
        const { availableTenants } = get()
        const tenant = availableTenants.find(t => t.id === tenantId)

        if (!tenant) {
          throw new Error('Tenant not found')
        }

        set({ currentTenant: tenant })

        // Reload profile to get tenant-specific data
        await get().loadProfile()
      },

      clearError: () => {
        set({ error: null })
      },

      setLoading: (loading: boolean) => {
        set({ isLoading: loading })
      },

      // Token management utilities
      setTokens: (tokens: AuthTokens | null) => {
        set({ tokens })
      },

      getAccessToken: () => {
        const { tokens } = get()
        return tokens?.accessToken || null
      },

      isTokenExpired: () => {
        const { tokens } = get()
        if (!tokens) return true

        // Add 5 minute buffer before expiration
        const bufferTime = 5 * 60 * 1000
        return Date.now() >= (tokens.expiresAt - bufferTime)
      },
    }),
    {
      name: 'adx-auth-storage',
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        // Only persist essential auth state
        isAuthenticated: state.isAuthenticated,
        user: state.user,
        tokens: state.tokens,
        currentTenant: state.currentTenant,
      }),
      version: 1,
      migrate: (persistedState: any, version: number) => {
        // Handle storage migration if needed
        if (version === 0) {
          // Migrate from v0 to v1
          return {
            ...persistedState,
            profile: null,
            availableTenants: [],
          }
        }
        return persistedState
      },
    }
  )
)

/**
 * Auth store selectors for optimized re-renders
 */
export const authSelectors = {
  isAuthenticated: (state: AuthState) => state.isAuthenticated,
  user: (state: AuthState) => state.user,
  profile: (state: AuthState) => state.profile,
  currentTenant: (state: AuthState) => state.currentTenant,
  availableTenants: (state: AuthState) => state.availableTenants,
  isLoading: (state: AuthState) => state.isLoading,
  error: (state: AuthState) => state.error,
  tokens: (state: AuthState) => state.tokens,
}

/**
 * Hook for accessing auth state with selectors
 */
export const useAuth = () => {
  const store = useAuthStore()

  return {
    // State
    isAuthenticated: store.isAuthenticated,
    isLoading: store.isLoading,
    user: store.user,
    profile: store.profile,
    currentTenant: store.currentTenant,
    availableTenants: store.availableTenants,
    error: store.error,

    // Actions
    login: store.login,
    register: store.register,
    logout: store.logout,
    refreshTokens: store.refreshTokens,
    loadProfile: store.loadProfile,
    updateProfile: store.updateProfile,
    switchTenant: store.switchTenant,
    clearError: store.clearError,

    // Utilities
    getAccessToken: store.getAccessToken,
    isTokenExpired: store.isTokenExpired,
  }
}

/**
 * Initialize auth store on app startup
 */
export const initializeAuth = async () => {
  const store = useAuthStore.getState()

  // Check if we have valid tokens
  if (store.tokens && !store.isTokenExpired()) {
    try {
      // Load user profile to validate session
      await store.loadProfile()
    } catch (error) {
      // Session invalid, clear auth state
      console.warn('Session validation failed:', error)
      await store.logout()
    }
  } else if (store.tokens?.refreshToken) {
    try {
      // Try to refresh expired tokens
      await store.refreshTokens()
      await store.loadProfile()
    } catch (error) {
      // Refresh failed, clear auth state
      console.warn('Token refresh failed:', error)
      await store.logout()
    }
  }
}
