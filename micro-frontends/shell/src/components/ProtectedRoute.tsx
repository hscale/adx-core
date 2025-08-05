import React from 'react'
import { Navigate, useLocation } from 'react-router-dom'
import { useAuth } from '../hooks/useAuth'
import { LoadingSpinner } from './LoadingSpinner'

interface ProtectedRouteProps {
  children: React.ReactNode
  permissions?: string[]
  requiresAuth?: boolean
  fallbackPath?: string
  allowedRoles?: string[]
  requiresEmailVerification?: boolean
}

export const ProtectedRoute: React.FC<ProtectedRouteProps> = ({
  children,
  permissions = [],
  requiresAuth = true,
  fallbackPath = '/auth/login',
  allowedRoles = [],
  requiresEmailVerification = false,
}) => {
  const { user, isAuthenticated, isLoading, hasPermission, hasAnyPermission } = useAuth()
  const location = useLocation()

  // Show loading spinner while checking authentication
  if (isLoading) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <LoadingSpinner size="large" />
          <p className="mt-4 text-gray-600 dark:text-gray-300">
            Verifying access...
          </p>
        </div>
      </div>
    )
  }

  // Check if authentication is required
  if (requiresAuth && !isAuthenticated) {
    // Redirect to login with return path
    return (
      <Navigate
        to={fallbackPath}
        state={{ from: location }}
        replace
      />
    )
  }

  // Check email verification if required
  if (requiresEmailVerification && user && !user.isEmailVerified) {
    return (
      <Navigate
        to="/auth/verify-email"
        state={{ from: location }}
        replace
      />
    )
  }

  // Check role-based access
  if (allowedRoles.length > 0 && user) {
    const hasAllowedRole = allowedRoles.includes(user.role) || user.role === 'admin'

    if (!hasAllowedRole) {
      return (
        <div className="min-h-screen flex items-center justify-center">
          <div className="text-center max-w-md">
            <div className="w-16 h-16 mx-auto mb-4 bg-red-100 dark:bg-red-900 rounded-full flex items-center justify-center">
              <svg
                className="w-8 h-8 text-red-600 dark:text-red-400"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M18.364 18.364A9 9 0 005.636 5.636m12.728 12.728L5.636 5.636m12.728 12.728L18.364 5.636M5.636 18.364l12.728-12.728"
                />
              </svg>
            </div>
            <h1 className="text-2xl font-bold text-gray-900 dark:text-white mb-2">
              Access Denied
            </h1>
            <p className="text-gray-600 dark:text-gray-300 mb-6">
              You don't have the required role to access this page.
            </p>
            <p className="text-sm text-gray-500 dark:text-gray-400 mb-4">
              Required roles: {allowedRoles.join(', ')}
            </p>
            <button
              onClick={() => window.history.back()}
              className="btn btn-primary"
            >
              Go Back
            </button>
          </div>
        </div>
      )
    }
  }

  // Check permission-based access
  if (permissions.length > 0 && user) {
    const hasRequiredPermissions = hasAnyPermission(permissions)

    if (!hasRequiredPermissions) {
      return (
        <div className="min-h-screen flex items-center justify-center">
          <div className="text-center max-w-md">
            <div className="w-16 h-16 mx-auto mb-4 bg-yellow-100 dark:bg-yellow-900 rounded-full flex items-center justify-center">
              <svg
                className="w-8 h-8 text-yellow-600 dark:text-yellow-400"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z"
                />
              </svg>
            </div>
            <h1 className="text-2xl font-bold text-gray-900 dark:text-white mb-2">
              Insufficient Permissions
            </h1>
            <p className="text-gray-600 dark:text-gray-300 mb-6">
              You don't have the required permissions to access this page.
            </p>
            <p className="text-sm text-gray-500 dark:text-gray-400 mb-4">
              Required permissions: {permissions.join(', ')}
            </p>
            <div className="flex flex-col sm:flex-row gap-2 justify-center">
              <button
                onClick={() => window.history.back()}
                className="btn btn-secondary"
              >
                Go Back
              </button>
              <button
                onClick={() => window.location.href = '/dashboard'}
                className="btn btn-primary"
              >
                Go to Dashboard
              </button>
            </div>
          </div>
        </div>
      )
    }
  }

  // All checks passed, render the protected content
  return <>{children}</>
}

// Higher-order component for protecting components
export const withPermissions = (
  Component: React.ComponentType,
  permissions: string[] = [],
  allowedRoles: string[] = []
) => {
  return (props: any) => (
    <ProtectedRoute permissions={permissions} allowedRoles={allowedRoles}>
      <Component {...props} />
    </ProtectedRoute>
  )
}

// Hook for checking permissions in components
export const usePermissionCheck = () => {
  const { hasPermission, hasAnyPermission, user } = useAuth()

  const checkPermission = (permission: string): boolean => {
    return hasPermission(permission)
  }

  const checkAnyPermission = (permissions: string[]): boolean => {
    return hasAnyPermission(permissions)
  }

  const checkRole = (role: string): boolean => {
    return user?.role === role || user?.role === 'admin'
  }

  const checkAnyRole = (roles: string[]): boolean => {
    if (!user) return false
    return roles.includes(user.role) || user.role === 'admin'
  }

  return {
    checkPermission,
    checkAnyPermission,
    checkRole,
    checkAnyRole,
    user,
  }
}

export default ProtectedRoute
