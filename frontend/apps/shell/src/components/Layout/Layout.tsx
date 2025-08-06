import React, { Suspense } from 'react'
import { Outlet } from 'react-router-dom'
import { cn } from '@adx-core/ui-components'
import { Header } from './Header'
import { Sidebar } from './Sidebar'
import { LoadingSpinner } from '../LoadingSpinner'
import { ErrorBoundary } from '../ErrorBoundary'
import { useAuth } from '../../stores/authStore'

interface LayoutProps {
  className?: string
  children?: React.ReactNode
}

/**
 * Main application layout component
 * Provides the shell structure for all authenticated pages
 */
export const Layout: React.FC<LayoutProps> = ({ className, children }) => {
  const { isAuthenticated, isLoading, currentTenant } = useAuth()
  const [sidebarOpen, setSidebarOpen] = React.useState(false)

  // Don't render layout for unauthenticated users
  if (!isAuthenticated) {
    return null
  }

  return (
    <div className={cn('min-h-screen bg-gray-50', className)}>
      {/* Header */}
      <Header
        onMenuClick={() => setSidebarOpen(!sidebarOpen)}
        className="fixed top-0 left-0 right-0 z-50"
      />

      <div className="flex pt-16">
        {/* Sidebar */}
        <Sidebar
          isOpen={sidebarOpen}
          onClose={() => setSidebarOpen(false)}
          className="fixed left-0 top-16 bottom-0 z-40 lg:relative lg:top-0"
        />

        {/* Main content area */}
        <main className="flex-1 min-w-0">
          <div className="px-4 sm:px-6 lg:px-8 py-6">
            {/* Tenant context indicator */}
            {currentTenant && (
              <div className="mb-4 px-3 py-2 bg-blue-50 border border-blue-200 rounded-md">
                <p className="text-sm text-blue-800">
                  <span className="font-medium">Current workspace:</span>{' '}
                  {currentTenant.name}
                </p>
              </div>
            )}

            {/* Content wrapper with error boundary */}
            <ErrorBoundary
              fallback={
                <div className="flex items-center justify-center min-h-[400px]">
                  <div className="text-center">
                    <h2 className="text-lg font-semibold text-gray-900 mb-2">
                      Something went wrong
                    </h2>
                    <p className="text-gray-600 mb-4">
                      We encountered an error while loading this page.
                    </p>
                    <button
                      onClick={() => window.location.reload()}
                      className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
                    >
                      Reload page
                    </button>
                  </div>
                </div>
              }
            >
              <Suspense
                fallback={
                  <div className="flex items-center justify-center min-h-[400px]">
                    <LoadingSpinner size="lg" />
                  </div>
                }
              >
                {children || <Outlet />}
              </Suspense>
            </ErrorBoundary>
          </div>
        </main>
      </div>

      {/* Loading overlay */}
      {isLoading && (
        <div className="fixed inset-0 bg-black bg-opacity-25 flex items-center justify-center z-50">
          <div className="bg-white rounded-lg p-6 shadow-xl">
            <LoadingSpinner size="lg" />
            <p className="mt-4 text-sm text-gray-600">Loading...</p>
          </div>
        </div>
      )}

      {/* Mobile sidebar overlay */}
      {sidebarOpen && (
        <div
          className="fixed inset-0 bg-black bg-opacity-25 z-30 lg:hidden"
          onClick={() => setSidebarOpen(false)}
        />
      )}
    </div>
  )
}

export default Layout
