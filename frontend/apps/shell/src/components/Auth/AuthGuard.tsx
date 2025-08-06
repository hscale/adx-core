import React from 'react'
import { Navigate, useLocation } from 'react-router-dom'
import { useAuth } from '../../stores/authStore'
import { LoadingSpinner } from '../LoadingSpinner'

interface AuthGuardProps {
  children: React.ReactNode
  requireAuth?: boolean
  requireTenant?: boolean
  requiredPermissions?: string[]
  fallbackPath?: string
  loadingComponent?: React.ReactNode
}

/**
 * AuthGuard component for protecting routes
 *
 * Features:
 * - Redirects unauthenticated users to login
 * - Checks for required tenant context
 * - Validates user permissions
 * - Shows loading state during auth checks
 * - Preserves intended destination for redirect after login
 */
export const AuthGuard: React.FC<AuthGuardProps> = ({
  children,
  requireAuth = true,
  requireTenant = true,
  requiredPermissions = [],
  fallbackPath = '/auth/login',
  loadingComponent,
}) => {
  const location = useLocation()
  const {
    isAuthenticated,
    isLoading,
    user,
    currentTenant,
    profile,
  } = useAuth()

  // Show loading spinner while auth state is being determined
  if (isLoading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gray-50">
        {loadingComponent || <LoadingSpinner size="lg" text="Checking authentication..." />}
      </div>
    )
  }

  // Check if authentication is required and user is not authenticated
  if (requireAuth && !isAuthenticated) {
    // Preserve the current path for redirect after login
    const redirectTo = location.pathname + location.search
    const loginPath = `${fallbackPath}?redirect=${encodeURIComponent(redirectTo)}`

    return <Navigate to={loginPath} replace />
  }

  // If user is authenticated but route doesn't require auth, allow access
  if (!requireAuth) {
    return <>{children}</>
  }

  // Check if tenant context is required
  if (requireTenant && !currentTenant) {
    return <Navigate to="/tenant/select" replace />
  }

  // Check if user has required permissions
  if (requiredPermissions.length > 0 && profile) {
    const userPermissions = profile.tenants
      .find(t => t.id === currentTenant?.id)
      ?.permissions || []

    const hasAllPermissions = requiredPermissions.every(permission =>
      userPermissions.includes(permission)
    )

    if (!hasAllPermissions) {
      return <Navigate to="/unauthorized" replace />
    }
  }

  // Check if user account is active
  if (user && user.status !== 'active') {
    switch (user.status) {
      case 'inactive':
        return <Navigate to="/account/activate" replace />
      case 'suspended':
        return <Navigate to="/account/suspended" replace />
      default:
        return <Navigate to="/account/status" replace />
    }
  }

  // Check if email verification is required
  if (user && !user.emailVerified) {
    // Allow access to email verification routes
    if (!location.pathname.startsWith('/auth/verify-email')) {
      return <Navigate to="/auth/verify-email" replace />
    }
  }

  // All checks passed, render children
  return <>{children}</>
}

/**
 * Hook for checking permissions within components
 */
export const usePermissions = () => {
  const { profile, currentTenant } = useAuth()

  const hasPermission = (permission: string): boolean => {
    if (!profile || !currentTenant) return false

    const userPermissions = profile.tenants
      .find(t => t.id === currentTenant.id)
      ?.permissions || []

    return userPermissions.includes(permission)
  }

  const hasAnyPermission = (permissions: string[]): boolean => {
    return permissions.some(permission => hasPermission(permission))
  }

  const hasAllPermissions = (permissions: string[]): boolean => {
    return permissions.every(permission => hasPermission(permission))
  }

  const getUserRole = (): string | null => {
    if (!profile || !currentTenant) return null

    return profile.tenants
      .find(t => t.id === currentTenant.id)
      ?.role || null
  }

  return {
    hasPermission,
    hasAnyPermission,
    hasAllPermissions,
    getUserRole,
  }
}

/**
 * Component for conditionally rendering content based on permissions
 */
interface PermissionGateProps {
  children: React.ReactNode
  permissions?: string[]
  roles?: string[]
  requireAll?: boolean
  fallback?: React.ReactNode
}

export const PermissionGate: React.FC<PermissionGateProps> = ({
  children,
  permissions = [],
  roles = [],
  requireAll = false,
  fallback = null,
}) => {
  const { hasPermission, hasAnyPermission, hasAllPermissions, getUserRole } = usePermissions()

  // Check role-based access
  if (roles.length > 0) {
    const userRole = getUserRole()
    const hasRequiredRole = userRole ? roles.includes(userRole) : false

    if (!hasRequiredRole) {
      return <>{fallback}</>
    }
  }

  // Check permission-based access
  if (permissions.length > 0) {
    const hasAccess = requireAll
      ? hasAllPermissions(permissions)
      : hasAnyPermission(permissions)

    if (!hasAccess) {
      return <>{fallback}</>
    }
  }

  return <>{children}</>
}

export default AuthGuard
