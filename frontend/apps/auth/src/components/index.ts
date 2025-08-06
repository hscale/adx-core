/**
 * ADX CORE - Auth Components Exports
 *
 * Centralized exports for all authentication components
 */

// Core auth forms
export { LoginForm } from './LoginForm/LoginForm'
export { RegisterForm } from './RegisterForm/RegisterForm'
export { PasswordReset } from './PasswordReset/PasswordReset'

// Additional auth components (placeholders for now)
export const EmailVerification: React.FC<{
  onSuccess?: () => void
  onBackToLogin?: () => void
}> = ({ onSuccess, onBackToLogin }) => {
  return (
    <div className="text-center space-y-4">
      <h2 className="text-xl font-semibold">Email Verification</h2>
      <p className="text-sm text-gray-600">
        Email verification component coming soon...
      </p>
      <button onClick={onBackToLogin} className="text-blue-600 hover:text-blue-500">
        Back to Login
      </button>
    </div>
  )
}

export const TwoFactorRecovery: React.FC<{
  onSuccess?: () => void
  onBackToLogin?: () => void
}> = ({ onSuccess, onBackToLogin }) => {
  return (
    <div className="text-center space-y-4">
      <h2 className="text-xl font-semibold">Two-Factor Recovery</h2>
      <p className="text-sm text-gray-600">
        Two-factor recovery component coming soon...
      </p>
      <button onClick={onBackToLogin} className="text-blue-600 hover:text-blue-500">
        Back to Login
      </button>
    </div>
  )
}

export const InvitationAcceptance: React.FC<{
  onSuccess?: () => void
  onLoginClick?: () => void
}> = ({ onSuccess, onLoginClick }) => {
  return (
    <div className="text-center space-y-4">
      <h2 className="text-xl font-semibold">Invitation Acceptance</h2>
      <p className="text-sm text-gray-600">
        Invitation acceptance component coming soon...
      </p>
      <button onClick={onLoginClick} className="text-blue-600 hover:text-blue-500">
        Go to Login
      </button>
    </div>
  )
}

// Utility components
export const ErrorBoundary: React.FC<{
  children: React.ReactNode
  fallback: React.ReactNode
}> = ({ children, fallback }) => {
  const [hasError, setHasError] = React.useState(false)

  React.useEffect(() => {
    const handleError = () => setHasError(true)
    window.addEventListener('error', handleError)
    return () => window.removeEventListener('error', handleError)
  }, [])

  if (hasError) {
    return <>{fallback}</>
  }

  return <>{children}</>
}

export const LoadingSpinner: React.FC<{
  size?: 'sm' | 'md' | 'lg'
}> = ({ size = 'md' }) => {
  const sizeClasses = {
    sm: 'w-4 h-4',
    md: 'w-6 h-6',
    lg: 'w-8 h-8'
  }

  return (
    <div className="flex items-center justify-center">
      <div className={`${sizeClasses[size]} animate-spin rounded-full border-2 border-gray-300 border-t-blue-600`} />
    </div>
  )
}

// Re-export types
export type { LoginFormProps } from './LoginForm/LoginForm'
export type { RegisterFormProps } from './RegisterForm/RegisterForm'
export type { PasswordResetProps } from './PasswordReset/PasswordReset'
