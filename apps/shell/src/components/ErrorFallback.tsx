import React from 'react'

interface ErrorFallbackProps {
  error?: Error | any
  microfrontend?: string
  onRetry?: () => void
  onFallbackToLegacy?: () => void
}

export const ErrorFallback: React.FC<ErrorFallbackProps> = ({
  error,
  microfrontend = 'module',
  onRetry,
  onFallbackToLegacy,
}) => {
  const handleRetry = () => {
    if (onRetry) {
      onRetry()
    } else {
      window.location.reload()
    }
  }

  const handleFallbackToLegacy = () => {
    if (onFallbackToLegacy) {
      onFallbackToLegacy()
    } else {
      // Navigate to legacy version
      const legacyPath = `/legacy${window.location.pathname}`
      window.location.href = legacyPath
    }
  }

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
        {microfrontend} Module Error
      </h3>

      <p className="text-gray-600 dark:text-gray-300 mb-4">
        The {microfrontend} module encountered an error and couldn't load properly.
      </p>

      {process.env.NODE_ENV === 'development' && error && (
        <details className="mb-4 text-left max-w-md">
          <summary className="cursor-pointer text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            Error Details (Development)
          </summary>
          <div className="bg-gray-100 dark:bg-gray-800 rounded p-3 text-xs font-mono text-gray-800 dark:text-gray-200 overflow-auto max-h-40">
            <div className="mb-2">
              <strong>Error:</strong> {error?.message || 'Unknown error'}
            </div>
            {error?.stack && (
              <div>
                <strong>Stack:</strong>
                <pre className="whitespace-pre-wrap mt-1 text-xs">
                  {error.stack}
                </pre>
              </div>
            )}
          </div>
        </details>
      )}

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

      <p className="text-xs text-gray-500 dark:text-gray-400 mt-4">
        Error ID: {Date.now().toString(36)}
      </p>
    </div>
  )
}

export default ErrorFallback
