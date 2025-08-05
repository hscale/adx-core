import React, { useState, useEffect, useRef } from 'react'
import { useMonitoring } from '@adx-core/monitoring'
import { useEventBus } from '@adx-core/event-bus'
import { MicroFrontendErrorBoundary } from './ErrorBoundary'
import { LoadingSpinner } from './LoadingSpinner'

interface MicroFrontendLoaderProps {
  name: string
  component: React.ComponentType
  requiresAuth?: boolean
  permissions?: string[]
  fallback?: React.ReactNode
  timeout?: number
}

export const MicroFrontendLoader: React.FC<MicroFrontendLoaderProps> = ({
  name,
  component: Component,
  requiresAuth = false,
  permissions = [],
  fallback,
  timeout = 10000, // 10 seconds timeout
}) => {
  const [loadingState, setLoadingState] = useState<'loading' | 'loaded' | 'error' | 'timeout'>('loading')
  const [loadStartTime, setLoadStartTime] = useState<number>(Date.now())
  const [error, setError] = useState<string | null>(null)
  const { trackEvent, trackPerformance } = useMonitoring()
  const eventBus = useEventBus()
  const timeoutRef = useRef<NodeJS.Timeout>()
  const mountedRef = useRef(true)

  useEffect(() => {
    return () => {
      mountedRef.current = false
      if (timeoutRef.current) {
        clearTimeout(timeoutRef.current)
      }
    }
  }, [])

  useEffect(() => {
    const startTime = Date.now()
    setLoadStartTime(startTime)

    // Set up timeout
    timeoutRef.current = setTimeout(() => {
      if (mountedRef.current && loadingState === 'loading') {
        setLoadingState('timeout')
        setError(`Micro-frontend "${name}" failed to load within ${timeout}ms`)

        trackEvent('microfrontend_load_timeout', {
          name,
          timeout,
          timestamp: new Date().toISOString(),
        })
      }
    }, timeout)

    // Simulate component loading
    const loadComponent = async () => {
      try {
        // Track load start
        trackEvent('microfrontend_load_start', {
          name,
          requiresAuth,
          permissions,
          timestamp: new Date().toISOString(),
        })

        // Artificial delay for demonstration - in real implementation,
        // this would be the actual component loading
        await new Promise(resolve => setTimeout(resolve, 100))

        if (mountedRef.current) {
          const loadTime = Date.now() - startTime

          setLoadingState('loaded')

          // Clear timeout
          if (timeoutRef.current) {
            clearTimeout(timeoutRef.current)
          }

          // Track successful load
          trackEvent('microfrontend_loaded', {
            name,
            loadTime,
            timestamp: new Date().toISOString(),
          })

          // Track performance
          trackPerformance(`microfrontend_${name}_load`, loadTime)

          // Emit load event for other components
          eventBus.emit('microfrontend:loaded', {
            name,
            loadTime,
            timestamp: new Date().toISOString(),
          })

          // Dispatch custom event for micro-frontend communication
          window.dispatchEvent(new CustomEvent('microfrontend-loaded', {
            detail: { name, loadTime }
          }))
        }

      } catch (err) {
        if (mountedRef.current) {
          const errorMessage = err instanceof Error ? err.message : 'Unknown error'
          const loadTime = Date.now() - startTime

          setLoadingState('error')
          setError(errorMessage)

          // Clear timeout
          if (timeoutRef.current) {
            clearTimeout(timeoutRef.current)
          }

          // Track load error
          trackEvent('microfrontend_load_error', {
            name,
            error: errorMessage,
            loadTime,
            timestamp: new Date().toISOString(),
          })

          // Emit error event
          eventBus.emit('microfrontend:error', {
            name,
            error: errorMessage,
            timestamp: new Date().toISOString(),
          })

          console.error(`Failed to load micro-frontend "${name}":`, err)
        }
      }
    }

    loadComponent()

    return () => {
      if (timeoutRef.current) {
        clearTimeout(timeoutRef.current)
      }
    }
  }, [name, requiresAuth, permissions, timeout, trackEvent, trackPerformance, eventBus])

  // Handle retry
  const handleRetry = () => {
    setLoadingState('loading')
    setError(null)
    setLoadStartTime(Date.now())

    // Trigger reload by re-mounting component
    window.location.reload()
  }

  // Handle fallback to legacy
  const handleFallbackToLegacy = () => {
    trackEvent('microfrontend_fallback_to_legacy', {
      name,
      reason: 'user_requested',
      timestamp: new Date().toISOString(),
    })

    // Navigate to legacy version if available
    const legacyPath = `/legacy${window.location.pathname}`
    window.location.href = legacyPath
  }

  // Render loading state
  if (loadingState === 'loading') {
    if (fallback) {
      return <>{fallback}</>
    }

    return (
      <div className="micro-frontend-loading">
        <LoadingSpinner size="medium" />
        <p className="mt-4 text-sm text-gray-600 dark:text-gray-300">
          Loading {name} module...
        </p>
        <div className="mt-2 text-xs text-gray-500 dark:text-gray-400">
          {Math.round((Date.now() - loadStartTime) / 1000)}s
        </div>
      </div>
    )
  }

  // Render timeout state
  if (loadingState === 'timeout') {
    return (
      <div className="micro-frontend-error">
        <div className="w-12 h-12 mx-auto mb-4 bg-yellow-100 dark:bg-yellow-900 rounded-full flex items-center justify-center">
          <svg
            className="w-6 h-6 text-yellow-600 dark:text-yellow-400"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"
            />
          </svg>
        </div>

        <h3 className="text-lg font-medium text-gray-900 dark:text-white mb-2">
          Loading Timeout
        </h3>

        <p className="text-gray-600 dark:text-gray-300 mb-4">
          The {name} module is taking longer than expected to load.
        </p>

        <div className="flex flex-col sm:flex-row gap-2 justify-center">
          <button
            onClick={handleRetry}
            className="btn btn-primary btn-sm"
          >
            Try Again
          </button>
          <button
            onClick={handleFallbackToLegacy}
            className="btn btn-secondary btn-sm"
          >
            Use Legacy Version
          </button>
        </div>

        {process.env.NODE_ENV === 'development' && (
          <div className="mt-4 text-xs text-gray-500">
            Timeout: {timeout}ms
          </div>
        )}
      </div>
    )
  }

  // Render error state
  if (loadingState === 'error') {
    return (
      <div className="micro-frontend-error">
        <div className="w-12 h-12 mx-auto mb-4 bg-red-100 dark:bg-red-900 rounded-full flex items-center justify-center">
          <svg
            className="w-6 h-6 text-red-600 dark:text-red-400"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z"
            />
          </svg>
        </div>

        <h3 className="text-lg font-medium text-gray-900 dark:text-white mb-2">
          Module Load Error
        </h3>

        <p className="text-gray-600 dark:text-gray-300 mb-4">
          Failed to load the {name} module.
        </p>

        {process.env.NODE_ENV === 'development' && error && (
          <div className="mb-4 p-3 bg-gray-100 dark:bg-gray-800 rounded text-xs font-mono text-left max-w-md">
            {error}
          </div>
        )}

        <div className="flex flex-col sm:flex-row gap-2 justify-center">
          <button
            onClick={handleRetry}
            className="btn btn-primary btn-sm"
          >
            Retry Loading
          </button>
          <button
            onClick={handleFallbackToLegacy}
            className="btn btn-secondary btn-sm"
          >
            Use Legacy Version
          </button>
        </div>
      </div>
    )
  }

  // Render loaded component
  return (
    <MicroFrontendErrorBoundary
      microfrontendName={name}
      fallbackComponent={
        <div className="micro-frontend-error">
          <h3 className="text-lg font-medium text-gray-900 dark:text-white mb-2">
            {name} Runtime Error
          </h3>
          <p className="text-gray-600 dark:text-gray-300 mb-4">
            The {name} module encountered a runtime error.
          </p>
          <div className="flex gap-2 justify-center">
            <button onClick={handleRetry} className="btn btn-primary btn-sm">
              Reload Module
            </button>
            <button onClick={handleFallbackToLegacy} className="btn btn-secondary btn-sm">
              Use Legacy Version
            </button>
          </div>
        </div>
      }
    >
      <div className="micro-frontend-container">
        <Component />
      </div>
    </MicroFrontendErrorBoundary>
  )
}

export default MicroFrontendLoader
