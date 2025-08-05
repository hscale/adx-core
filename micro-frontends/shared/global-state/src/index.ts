import { create } from 'zustand'
import { subscribeWithSelector } from 'zustand/middleware'
import type { User, Tenant, Notification, FeatureFlags } from '@adx-core/shared-types'
import { eventBus } from '@adx-core/event-bus'
import { EventTypes } from '@adx-core/shared-types'

interface GlobalState {
  user: User | null
  isAuthenticated: boolean
  tenant: Tenant | null
  theme: 'light' | 'dark' | 'system'
  notifications: Notification[]
  featureFlags: FeatureFlags
  loading: {
    auth: boolean
    tenant: boolean
  }
  errors: {
    auth: string | null
    tenant: string | null
  }
}

interface GlobalActions {
  setUser: (user: User | null) => void
  setTenant: (tenant: Tenant | null) => void
  setTheme: (theme: 'light' | 'dark' | 'system') => void
  addNotification: (notification: Omit<Notification, 'id'>) => void
  removeNotification: (id: string) => void
  setFeatureFlags: (flags: Partial<FeatureFlags>) => void
  setLoading: (key: keyof GlobalState['loading'], loading: boolean) => void
  setError: (key: keyof GlobalState['errors'], error: string | null) => void
  reset: () => void
}

const initialState: GlobalState = {
  user: null,
  isAuthenticated: false,
  tenant: null,
  theme: 'system',
  notifications: [],
  featureFlags: {
    USE_AUTH_MICRO_FRONTEND: false,
    USE_TENANT_MICRO_FRONTEND: false,
    USE_FILE_MICRO_FRONTEND: false,
    USE_USER_MICRO_FRONTEND: false,
    USE_WORKFLOW_MICRO_FRONTEND: false,
    USE_DASHBOARD_MICRO_FRONTEND: false,
    USE_SETTINGS_MICRO_FRONTEND: false,
    GRADUAL_ROLLOUT_PERCENTAGE: 0,
    PERFORMANCE_MONITORING: false,
    ANALYTICS_ENABLED: false,
  },
  loading: {
    auth: false,
    tenant: false,
  },
  errors: {
    auth: null,
    tenant: null,
  },
}

export const useGlobalState = create<GlobalState & GlobalActions>()(
  subscribeWithSelector((set, get) => ({
    ...initialState,

    setUser: (user) => {
      set({ user, isAuthenticated: !!user })
      eventBus.emit(EventTypes.AUTH_STATE_CHANGED, { user })
    },

    setTenant: (tenant) => {
      set({ tenant })
      if (tenant) {
        eventBus.emit(EventTypes.TENANT_SWITCHED, { tenant })
      }
    },

    setTheme: (theme) => {
      set({ theme })
      eventBus.emit(EventTypes.THEME_CHANGED, { theme })
    },

    addNotification: (notification) => {
      const newNotification: Notification = {
        ...notification,
        id: `notification-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
        read: false,
        createdAt: new Date().toISOString(),
      }

      set((state) => ({
        notifications: [newNotification, ...state.notifications],
      }))

      eventBus.emit(EventTypes.NOTIFICATION_RECEIVED, { notification: newNotification })
    },

    removeNotification: (id) => {
      set((state) => ({
        notifications: state.notifications.filter(n => n.id !== id),
      }))
    },

    setFeatureFlags: (flags) => {
      set((state) => ({
        featureFlags: { ...state.featureFlags, ...flags },
      }))
    },

    setLoading: (key, loading) => {
      set((state) => ({
        loading: { ...state.loading, [key]: loading },
      }))
    },

    setError: (key, error) => {
      set((state) => ({
        errors: { ...state.errors, [key]: error },
      }))
    },

    reset: () => {
      set(initialState)
    },
  }))
)

// Selectors
export const useAuth = () => useGlobalState((state) => ({
  user: state.user,
  isAuthenticated: state.isAuthenticated,
  loading: state.loading.auth,
  error: state.errors.auth,
}))

export const useTenant = () => useGlobalState((state) => ({
  tenant: state.tenant,
  loading: state.loading.tenant,
  error: state.errors.tenant,
}))

export const useTheme = () => useGlobalState((state) => ({
  theme: state.theme,
  setTheme: state.setTheme,
}))

export const useNotifications = () => useGlobalState((state) => ({
  notifications: state.notifications,
  addNotification: state.addNotification,
  removeNotification: state.removeNotification,
}))

export const useFeatureFlags = () => useGlobalState((state) => ({
  flags: state.featureFlags,
  setFeatureFlags: state.setFeatureFlags,
}))
