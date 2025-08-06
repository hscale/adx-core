import React, { useEffect } from 'react'
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import { initializeHttpClient } from '@adx-core/api-client'
import { useAuth, initializeAuth } from './stores/authStore'
import { Layout } from './components/Layout/Layout'
import { AuthGuard } from './components/Auth/AuthGuard'
import { LoadingSpinner } from './components/LoadingSpinner'
import { ToastProvider } from './components/Toast/ToastProvider'
import { ErrorBoundary } from './components/ErrorBoundary'

// Lazy load micro-frontends
const AuthApp = React.lazy(() => import('auth/App'))
const WorkflowApp = React.lazy(() => import('workflow/App'))
const FileApp = React.lazy(() => import('file/App'))
const TenantApp = React.lazy(() => import('tenant/App'))

// Dashboard component (placeholder)
const Dashboard = React.lazy(() => import('./pages/Dashboard'))

// Create React Query client
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: (failureCount, error: any) => {
        // Don't retry on 401/403 errors
        if (error?.status === 401 || error?.status === 403) {
          return false
        }
        return failureCount < 3
      },
      staleTime: 5 * 60 * 1000, // 5 minutes
      cacheTime: 10 * 60 * 1000, // 10 minutes
    },
    mutations: {
      retry: false,
    },
  },
})

/**
 * Application initialization hook
 */
const useAppInitialization = () => {
  const [isInitialized, setIsInitialized] = React.useState(false)
  const [initError, setInitError] = React.useState<string | null>(null)
  const { getAccessToken, currentTenant, setTokens } = useAuth()

  useEffect(() => {
    const initializeApp = async () => {
      try {
        // Initialize HTTP client with auth configuration
        initializeHttpClient({
          baseURL: import.meta.env.VITE_API_URL || 'http://localhost:8080/api',
          timeout: 30000,
          getAuthTokens: () => {
            const accessToken = getAccessToken()
            if (!accessToken) return null

            return {
              accessToken,
              refreshToken: '', // Will be handled by auth store
              expiresAt: 0, // Will be handled by auth store
            }
          },
          getTenantContext: () => currentTenant,
          setAuthTokens: (tokens) => setTokens(tokens),
          onAuthRequired: () => {
            // Redirect to login
            window.location.href = '/auth/login'
          },
          onUnauthorized: () => {
            // Clear auth and redirect to login
            useAuth.getState().logout()
            window.location.href = '/auth/login'
          },
          onTenantRequired: () => {
            // Redirect to tenant selection
            window.location.href = '/tenant/select'
          },
        })

        // Initialize authentication state
        await initializeAuth()

        setIsInitialized(true)
      } catch (error) {
        console.error('App initialization failed:', error)
        setInitError(error instanceof Error ? error.message : 'Unknown initialization error')
      }
    }

    initializeApp()
  }, [getAccessToken, currentTenant, setTokens])

  return { isInitialized, initError }
}

/**
 * App routes configuration
 */
const AppRoutes: React.FC = () => {
  const { isAuthenticated } = useAuth()

  return (
    <Routes>
      {/* Public routes */}
      <Route
        path="/auth/*"
        element={
          <React.Suspense fallback={<LoadingSpinner size="lg" />}>
            <AuthApp />
          </React.Suspense>
        }
      />

      {/* Protected routes */}
      <Route
        path="/*"
        element={
          <AuthGuard>
            <Layout>
              <Routes>
                {/* Dashboard */}
                <Route
                  index
                  element={
                    <React.Suspense fallback={<LoadingSpinner size="lg" />}>
                      <Dashboard />
                    </React.Suspense>
                  }
                />

                {/* Workflow management */}
                <Route
                  path="workflows/*"
                  element={
                    <React.Suspense fallback={<LoadingSpinner size="lg" />}>
                      <WorkflowApp />
                    </React.Suspense>
                  }
                />

                {/* File management */}
                <Route
                  path="files/*"
                  element={
                    <React.Suspense fallback={<LoadingSpinner size="lg" />}>
                      <FileApp />
                    </React.Suspense>
                  }
                />

                {/* Tenant management */}
                <Route
                  path="tenant/*"
                  element={
                    <React.Suspense fallback={<LoadingSpinner size="lg" />}>
                      <TenantApp />
                    </React.Suspense>
                  }
                />

                {/* Catch-all redirect */}
                <Route path="*" element={<Navigate to="/" replace />} />
              </Routes>
            </Layout>
          </AuthGuard>
        }
      />

      {/* Default redirect */}
      <Route
        path="/"
        element={
          isAuthenticated ?
            <Navigate to="/dashboard" replace /> :
            <Navigate to="/auth/login" replace />
        }
      />
    </Routes>
  )
}

/**
 * Main App component
 */
const App: React.FC = () => {
  const { isInitialized, initError } = useAppInitialization()

  // Show loading screen during initialization
  if (!isInitialized) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <LoadingSpinner size="lg" />
          <p className="mt-4 text-sm text-gray-600">
            Initializing ADX CORE...
          </p>
        </div>
      </div>
    )
  }

  // Show error screen if initialization failed
  if (initError) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center max-w-md mx-auto px-4">
          <div className="w-12 h-12 bg-red-100 rounded-full flex items-center justify-center mx-auto mb-4">
            <svg className="w-6 h-6 text-red-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z" />
            </svg>
          </div>
          <h1 className="text-lg font-semibold text-gray-900 mb-2">
            Initialization Failed
          </h1>
          <p className="text-sm text-gray-600 mb-4">
            {initError}
          </p>
          <button
            onClick={() => window.location.reload()}
            className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2"
          >
            Retry
          </button>
        </div>
      </div>
    )
  }

  return (
    <ErrorBoundary
      fallback={
        <div className="min-h-screen bg-gray-50 flex items-center justify-center">
          <div className="text-center">
            <h1 className="text-xl font-semibold text-gray-900 mb-2">
              Something went wrong
            </h1>
            <p className="text-gray-600 mb-4">
              An unexpected error occurred. Please refresh the page.
            </p>
            <button
              onClick={() => window.location.reload()}
              className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
            >
              Refresh Page
            </button>
          </div>
        </div>
      }
    >
      <QueryClientProvider client={queryClient}>
        <Router>
          <ToastProvider>
            <div className="min-h-screen bg-gray-50">
              <AppRoutes />
            </div>
          </ToastProvider>
        </Router>

        {/* React Query DevTools (development only) */}
        {import.meta.env.DEV && (
          <ReactQueryDevtools initialIsOpen={false} />
        )}
      </QueryClientProvider>
    </ErrorBoundary>
  )
}

export default App
