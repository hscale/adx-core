import React, { Suspense, useEffect, useState } from 'react'
import { Routes, Route, Navigate, useLocation, useNavigate } from 'react-router-dom'
import { useGlobalState } from '@adx-core/global-state'
import { useEventBus } from '@adx-core/event-bus'
import { useMonitoring } from '@adx-core/monitoring'
import { ShellLayout } from './components/ShellLayout'
import { MicroFrontendLoader } from './components/MicroFrontendLoader'
import { FeatureFlagProvider } from './components/FeatureFlagProvider'
import { LoadingSpinner } from './components/LoadingSpinner'
import { ErrorFallback } from './components/ErrorFallback'
import { ProtectedRoute } from './components/ProtectedRoute'
import { useAuth } from './hooks/useAuth'
import { useFeatureFlags } from './hooks/useFeatureFlags'

// Lazy load micro-frontends with error boundaries
const AuthMicroApp = React.lazy(() =>
  import('authMicroApp/App').catch((error) => {
    console.error('Failed to load Auth micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="auth" /> }
  })
)

const TenantMicroApp = React.lazy(() =>
  import('tenantMicroApp/App').catch((error) => {
    console.error('Failed to load Tenant micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="tenant" /> }
  })
)

const FileMicroApp = React.lazy(() =>
  import('fileMicroApp/App').catch((error) => {
    console.error('Failed to load File micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="file" /> }
  })
)

const UserMicroApp = React.lazy(() =>
  import('userMicroApp/App').catch((error) => {
    console.error('Failed to load User micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="user" /> }
  })
)

const WorkflowMicroApp = React.lazy(() =>
  import('workflowMicroApp/App').catch((error) => {
    console.error('Failed to load Workflow micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="workflow" /> }
  })
)

const DashboardMicroApp = React.lazy(() =>
  import('dashboardMicroApp/App').catch((error) => {
    console.error('Failed to load Dashboard micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="dashboard" /> }
  })
)

const SettingsMicroApp = React.lazy(() =>
  import('settingsMicroApp/App').catch((error) => {
    console.error('Failed to load Settings micro-frontend:', error)
    return { default: () => <ErrorFallback error={error} microfrontend="settings" /> }
  })
)

interface MicroFrontendConfig {
  name: string
  path: string
  component: React.ComponentType
  requiresAuth: boolean
  permissions?: string[]
  preload?: boolean
}

const microFrontends: MicroFrontendConfig[] = [
  {
    name: 'auth',
    path: '/auth/*',
    component: AuthMicroApp,
    requiresAuth: false,
  },
  {
    name: 'dashboard',
    path: '/dashboard/*',
    component: DashboardMicroApp,
    requiresAuth: true,
    preload: true,
  },
  {
    name: 'tenant',
    path: '/tenant/*',
    component: TenantMicroApp,
    requiresAuth: true,
    permissions: ['tenant:read'],
  },
  {
    name: 'file',
    path: '/file/*',
    component: FileMicroApp,
    requiresAuth: true,
    permissions: ['file:read'],
  },
  {
    name: 'user',
    path: '/user/*',
    component: UserMicroApp,
    requiresAuth: true,
    permissions: ['user:read'],
  },
  {
    name: 'workflow',
    path: '/workflow/*',
    component: WorkflowMicroApp,
    requiresAuth: true,
    permissions: ['workflow:read'],
  },
  {
    name: 'settings',
    path: '/settings/*',
    component: SettingsMicroApp,
    requiresAuth: true,
    permissions: ['settings:read'],
  },
]

const App: React.FC = () => {
  const location = useLocation()
  const navigate = useNavigate()
  const { user, isAuthenticated, isLoading: authLoading } = useAuth()
  const { flags, isLoading: flagsLoading } = useFeatureFlags()
  const { trackEvent, trackPageView } = useMonitoring()
  const eventBus = useEventBus()
  const { theme } = useGlobalState()

  const [preloadedMicroFrontends, setPreloadedMicroFrontends] = useState<Set<string>>(new Set())

  // Track page views
  useEffect(() => {
    trackPageView(location.pathname)
  }, [location.pathname, trackEvent])

  // Preload critical micro-frontends
  useEffect(() => {
    const preloadMicroFrontends = () => {
      microFrontends
        .filter(mf => mf.preload && !preloadedMicroFrontends.has(mf.name))
        .forEach(mf => {
          const startTime = performance.now()

          // Preload the micro-frontend
          import(mf.name === 'dashboard' ? 'dashboardMicroApp/App' : `${mf.name}MicroApp/App`)
            .then(() => {
              const loadTime = performance.now() - startTime
              setPreloadedMicroFrontends(prev => new Set([...prev, mf.name]))

              trackEvent('microfrontend_preloaded', {
                name: mf.name,
                loadTime,
                route: location.pathname,
              })
            })
            .catch(error => {
              console.error(`Failed to preload ${mf.name} micro-frontend:`, error)
              trackEvent('microfrontend_preload_error', {
                name: mf.name,
                error: error.message,
                route: location.pathname,
              })
            })
        })
    }

    if (isAuthenticated) {
      preloadMicroFrontends()
    }
  }, [isAuthenticated, preloadedMicroFrontends, trackEvent, location.pathname])

  // Handle cross micro-frontend navigation
  useEffect(() => {
    const handleNavigation = (event: CustomEvent) => {
      const { path, replace = false } = event.detail

      if (replace) {
        navigate(path, { replace: true })
      } else {
        navigate(path)
      }
    }

    eventBus.on('navigate', handleNavigation)

    return () => {
      eventBus.off('navigate', handleNavigation)
    }
  }, [navigate, eventBus])

  // Handle micro-frontend communication
  useEffect(() => {
    const handleUserUpdated = (event: CustomEvent) => {
      trackEvent('user_updated', {
        userId: event.detail.userId,
        updatedFields: event.detail.fields,
      })
    }

    const handleTenantChanged = (event: CustomEvent) => {
      trackEvent('tenant_changed', {
        previousTenant: event.detail.previousTenant,
        newTenant: event.detail.newTenant,
      })
    }

    eventBus.on('user:updated', handleUserUpdated)
    eventBus.on('tenant:changed', handleTenantChanged)

    return () => {
      eventBus.off('user:updated', handleUserUpdated)
      eventBus.off('tenant:changed', handleTenantChanged)
    }
  }, [eventBus, trackEvent])

  // Show loading screen during initial auth check
  if (authLoading || flagsLoading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-blue-50 to-indigo-100 dark:from-gray-900 dark:to-gray-800">
        <div className="text-center">
          <LoadingSpinner size="large" />
          <p className="mt-4 text-gray-600 dark:text-gray-300">
            Initializing ADX CORE...
          </p>
        </div>
      </div>
    )
  }

  // Redirect to login if not authenticated and trying to access protected route
  const currentRoute = location.pathname
  const publicRoutes = ['/auth', '/']
  const isPublicRoute = publicRoutes.some(route => currentRoute.startsWith(route))

  if (!isAuthenticated && !isPublicRoute) {
    return <Navigate to="/auth/login" replace />
  }

  // Redirect to dashboard if authenticated and on root
  if (isAuthenticated && currentRoute === '/') {
    return <Navigate to="/dashboard" replace />
  }

  return (
    <FeatureFlagProvider>
      <div className={`app ${theme}`} data-theme={theme}>
        <Routes>
          {/* Public routes (auth) */}
          <Route
            path="/auth/*"
            element={
              <Suspense fallback={<LoadingSpinner />}>
                <MicroFrontendLoader
                  name="auth"
                  component={AuthMicroApp}
                  requiresAuth={false}
                />
              </Suspense>
            }
          />

          {/* Protected routes with shell layout */}
          <Route
            path="/*"
            element={
              <ProtectedRoute>
                <ShellLayout>
                  <Routes>
                    {/* Default redirect to dashboard */}
                    <Route
                      path="/"
                      element={<Navigate to="/dashboard" replace />}
                    />

                    {/* Micro-frontend routes */}
                    {microFrontends
                      .filter(mf => mf.requiresAuth)
                      .map(mf => (
                        <Route
                          key={mf.name}
                          path={mf.path}
                          element={
                            <ProtectedRoute permissions={mf.permissions}>
                              <Suspense
                                fallback={
                                  <div className="micro-frontend-loading">
                                    <LoadingSpinner />
                                    <p className="mt-4 text-sm text-gray-500">
                                      Loading {mf.name} module...
                                    </p>
                                  </div>
                                }
                              >
                                <MicroFrontendLoader
                                  name={mf.name}
                                  component={mf.component}
                                  requiresAuth={mf.requiresAuth}
                                  permissions={mf.permissions}
                                />
                              </Suspense>
                            </ProtectedRoute>
                          }
                        />
                      ))}

                    {/* 404 fallback */}
                    <Route
                      path="*"
                      element={
                        <div className="min-h-screen flex items-center justify-center">
                          <div className="text-center">
                            <h1 className="text-4xl font-bold text-gray-900 dark:text-white mb-4">
                              404
                            </h1>
                            <p className="text-gray-600 dark:text-gray-300 mb-8">
                              The page you're looking for doesn't exist.
                            </p>
                            <button
                              onClick={() => navigate('/dashboard')}
                              className="btn btn-primary"
                            >
                              Go to Dashboard
                            </button>
                          </div>
                        </div>
                      }
                    />
                  </Routes>
                </ShellLayout>
              </ProtectedRoute>
            }
          />
        </Routes>
      </div>
    </FeatureFlagProvider>
  )
}

export default App
