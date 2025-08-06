import React from 'react'
import { Routes, Route, Navigate, useNavigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { LoginForm } from './components/LoginForm'
import { RegisterForm } from './components/RegisterForm'
import { PasswordReset } from './components/PasswordReset'
import { EmailVerification } from './components/EmailVerification'
import { TwoFactorRecovery } from './components/TwoFactorRecovery'
import { InvitationAcceptance } from './components/InvitationAcceptance'
import { ErrorBoundary } from './components/ErrorBoundary'
import { LoadingSpinner } from './components/LoadingSpinner'
import './index.css'

// Create React Query client for auth app
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: (failureCount, error: any) => {
        // Don't retry on 401/403 errors
        if (error?.status === 401 || error?.status === 403) {
          return false
        }
        return failureCount < 2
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
 * Auth App Layout Component
 */
const AuthLayout: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  return (
    <div className="min-h-screen bg-gray-50 flex flex-col justify-center py-12 sm:px-6 lg:px-8">
      <div className="sm:mx-auto sm:w-full sm:max-w-md">
        {/* Logo */}
        <div className="flex justify-center">
          <div className="w-12 h-12 bg-blue-600 rounded-lg flex items-center justify-center">
            <span className="text-white font-bold text-lg">ADX</span>
          </div>
        </div>
      </div>

      <div className="mt-8 sm:mx-auto sm:w-full sm:max-w-md">
        <div className="bg-white py-8 px-4 shadow sm:rounded-lg sm:px-10">
          {children}
        </div>
      </div>

      {/* Footer */}
      <div className="mt-8 text-center">
        <p className="text-xs text-gray-500">
          © 2024 ADX CORE. All rights reserved.
        </p>
      </div>
    </div>
  )
}

/**
 * Auth Routes Component
 */
const AuthRoutes: React.FC = () => {
  const navigate = useNavigate()

  const handleLoginSuccess = (redirectTo?: string) => {
    // Notify parent shell about successful authentication
    if (window.parent !== window) {
      window.parent.postMessage(
        {
          type: 'AUTH_SUCCESS',
          payload: { redirectTo },
        },
        '*'
      )
    }
  }

  const handleRegistrationSuccess = () => {
    // Notify parent shell about successful registration
    if (window.parent !== window) {
      window.parent.postMessage(
        {
          type: 'REGISTRATION_SUCCESS',
        },
        '*'
      )
    }
  }

  return (
    <Routes>
      {/* Login page */}
      <Route
        path="/login"
        element={
          <AuthLayout>
            <LoginForm
              onSuccess={handleLoginSuccess}
              onRegisterClick={() => navigate('/auth/register')}
              onForgotPasswordClick={() => navigate('/auth/forgot-password')}
              showTenantField={true}
            />
          </AuthLayout>
        }
      />

      {/* Registration page */}
      <Route
        path="/register"
        element={
          <AuthLayout>
            <RegisterForm
              onSuccess={handleRegistrationSuccess}
              onLoginClick={() => navigate('/auth/login')}
              showTenantFields={true}
            />
          </AuthLayout>
        }
      />

      {/* Password reset request */}
      <Route
        path="/forgot-password"
        element={
          <AuthLayout>
            <PasswordReset
              onBackToLogin={() => navigate('/auth/login')}
            />
          </AuthLayout>
        }
      />

      {/* Password reset with token */}
      <Route
        path="/reset-password"
        element={
          <AuthLayout>
            <PasswordReset
              mode="reset"
              onBackToLogin={() => navigate('/auth/login')}
              onSuccess={() => navigate('/auth/login')}
            />
          </AuthLayout>
        }
      />

      {/* Email verification */}
      <Route
        path="/verify-email"
        element={
          <AuthLayout>
            <EmailVerification
              onSuccess={handleLoginSuccess}
              onBackToLogin={() => navigate('/auth/login')}
            />
          </AuthLayout>
        }
      />

      {/* Two-factor recovery */}
      <Route
        path="/recovery"
        element={
          <AuthLayout>
            <TwoFactorRecovery
              onSuccess={handleLoginSuccess}
              onBackToLogin={() => navigate('/auth/login')}
            />
          </AuthLayout>
        }
      />

      {/* Invitation acceptance */}
      <Route
        path="/invitation"
        element={
          <AuthLayout>
            <InvitationAcceptance
              onSuccess={handleRegistrationSuccess}
              onLoginClick={() => navigate('/auth/login')}
            />
          </AuthLayout>
        }
      />

      {/* OAuth callback handler */}
      <Route
        path="/callback/:provider"
        element={
          <AuthLayout>
            <div className="text-center">
              <LoadingSpinner size="lg" />
              <p className="mt-4 text-sm text-gray-600">
                Completing authentication...
              </p>
            </div>
          </AuthLayout>
        }
      />

      {/* Default redirect */}
      <Route path="/" element={<Navigate to="/auth/login" replace />} />
      <Route path="/auth" element={<Navigate to="/auth/login" replace />} />
      <Route path="*" element={<Navigate to="/auth/login" replace />} />
    </Routes>
  )
}

/**
 * Main Auth App Component
 */
const AuthApp: React.FC = () => {
  // Listen for messages from parent shell
  React.useEffect(() => {
    const handleMessage = (event: MessageEvent) => {
      // Security: In production, verify origin
      if (event.data?.type === 'AUTH_REQUIRED') {
        // Parent shell is requesting authentication
        window.location.hash = '#/auth/login'
      }
    }

    window.addEventListener('message', handleMessage)
    return () => window.removeEventListener('message', handleMessage)
  }, [])

  return (
    <ErrorBoundary
      fallback={
        <AuthLayout>
          <div className="text-center space-y-4">
            <div className="w-12 h-12 bg-red-100 rounded-full flex items-center justify-center mx-auto">
              <svg className="w-6 h-6 text-red-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z" />
              </svg>
            </div>
            <div>
              <h2 className="text-lg font-semibold text-gray-900">
                Authentication Error
              </h2>
              <p className="mt-2 text-sm text-gray-600">
                Something went wrong with the authentication system.
              </p>
            </div>
            <button
              onClick={() => window.location.reload()}
              className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2"
            >
              Retry
            </button>
          </div>
        </AuthLayout>
      }
    >
      <QueryClientProvider client={queryClient}>
        <div className="auth-app">
          <AuthRoutes />
        </div>
      </QueryClientProvider>
    </ErrorBoundary>
  )
}

// Export as default for Module Federation
export default AuthApp

// Named exports for individual components (for shell app usage)
export {
  LoginForm,
  RegisterForm,
  PasswordReset,
  EmailVerification,
  TwoFactorRecovery,
  InvitationAcceptance,
}
