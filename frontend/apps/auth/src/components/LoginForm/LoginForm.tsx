import React from 'react'
import { useForm } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import { z } from 'zod'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { Button, Input, cn } from '@adx-core/ui-components'
import { authApi, isApiError, getErrorMessage, AUTH_ERROR_CODES } from '@adx-core/api-client'
import { Eye, EyeOff, AlertCircle, CheckCircle } from 'lucide-react'

/**
 * Login form validation schema
 */
const loginSchema = z.object({
  email: z
    .string()
    .min(1, 'Email is required')
    .email('Please enter a valid email address'),
  password: z
    .string()
    .min(1, 'Password is required')
    .min(8, 'Password must be at least 8 characters'),
  tenantSlug: z
    .string()
    .optional(),
  rememberMe: z
    .boolean()
    .optional()
    .default(false),
})

type LoginFormData = z.infer<typeof loginSchema>

/**
 * LoginForm component props
 */
export interface LoginFormProps {
  onSuccess?: (redirectTo?: string) => void
  onRegisterClick?: () => void
  onForgotPasswordClick?: () => void
  className?: string
  showTenantField?: boolean
  defaultTenant?: string
}

/**
 * LoginForm component for user authentication
 *
 * Features:
 * - Email and password validation
 * - Optional tenant slug field for multi-tenant setup
 * - Remember me functionality
 * - Password visibility toggle
 * - Error handling with specific messages
 * - Redirect handling after successful login
 */
export const LoginForm: React.FC<LoginFormProps> = ({
  onSuccess,
  onRegisterClick,
  onForgotPasswordClick,
  className,
  showTenantField = false,
  defaultTenant,
}) => {
  const navigate = useNavigate()
  const [searchParams] = useSearchParams()
  const [showPassword, setShowPassword] = React.useState(false)
  const [isLoading, setIsLoading] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)
  const [requiresTwoFactor, setRequiresTwoFactor] = React.useState(false)
  const [sessionToken, setSessionToken] = React.useState<string | null>(null)

  const redirectTo = searchParams.get('redirect') || '/'

  const {
    register,
    handleSubmit,
    formState: { errors, isValid },
    setError: setFieldError,
    watch,
  } = useForm<LoginFormData>({
    resolver: zodResolver(loginSchema),
    defaultValues: {
      email: '',
      password: '',
      tenantSlug: defaultTenant || '',
      rememberMe: false,
    },
    mode: 'onChange',
  })

  const watchedEmail = watch('email')

  /**
   * Handle form submission
   */
  const onSubmit = async (data: LoginFormData) => {
    try {
      setIsLoading(true)
      setError(null)

      const response = await authApi.login({
        email: data.email,
        password: data.password,
        tenantSlug: data.tenantSlug || undefined,
        rememberMe: data.rememberMe,
        deviceName: navigator.userAgent.split(' ')[0] || 'Web Browser',
      })

      // Check if two-factor authentication is required
      if (response.requiresTwoFactor && response.sessionToken) {
        setRequiresTwoFactor(true)
        setSessionToken(response.sessionToken)
        return
      }

      // Login successful
      onSuccess?.(redirectTo)

      // Navigate to redirect URL or dashboard
      if (redirectTo && redirectTo !== '/') {
        navigate(redirectTo, { replace: true })
      } else {
        navigate('/', { replace: true })
      }

    } catch (err) {
      setIsLoading(false)

      if (isApiError(err)) {
        switch (err.code) {
          case AUTH_ERROR_CODES.INVALID_CREDENTIALS:
            setError('Invalid email or password. Please try again.')
            break
          case AUTH_ERROR_CODES.ACCOUNT_LOCKED:
            setError('Your account has been temporarily locked due to too many failed login attempts.')
            break
          case AUTH_ERROR_CODES.ACCOUNT_SUSPENDED:
            setError('Your account has been suspended. Please contact support.')
            break
          case AUTH_ERROR_CODES.EMAIL_NOT_VERIFIED:
            setError('Please verify your email address before logging in.')
            break
          case AUTH_ERROR_CODES.TENANT_NOT_FOUND:
            setFieldError('tenantSlug', { message: 'Workspace not found' })
            break
          case AUTH_ERROR_CODES.TENANT_ACCESS_DENIED:
            setError('You do not have access to this workspace.')
            break
          default:
            setError(getErrorMessage(err))
        }
      } else {
        setError('An unexpected error occurred. Please try again.')
      }
    }
  }

  /**
   * Handle two-factor authentication
   */
  const handleTwoFactorSubmit = async (code: string) => {
    if (!sessionToken) return

    try {
      setIsLoading(true)
      setError(null)

      await authApi.verifyTwoFactor(sessionToken, code)

      // Two-factor verification successful
      onSuccess?.(redirectTo)

      if (redirectTo && redirectTo !== '/') {
        navigate(redirectTo, { replace: true })
      } else {
        navigate('/', { replace: true })
      }

    } catch (err) {
      setIsLoading(false)

      if (isApiError(err)) {
        switch (err.code) {
          case AUTH_ERROR_CODES.INVALID_TWO_FACTOR_CODE:
            setError('Invalid verification code. Please try again.')
            break
          default:
            setError(getErrorMessage(err))
        }
      } else {
        setError('An unexpected error occurred. Please try again.')
      }
    }
  }

  // Render two-factor authentication form
  if (requiresTwoFactor) {
    return (
      <TwoFactorForm
        onSubmit={handleTwoFactorSubmit}
        onBack={() => {
          setRequiresTwoFactor(false)
          setSessionToken(null)
        }}
        isLoading={isLoading}
        error={error}
        className={className}
      />
    )
  }

  return (
    <div className={cn('w-full max-w-md space-y-6', className)}>
      {/* Header */}
      <div className="text-center">
        <h1 className="text-2xl font-bold text-gray-900">
          Sign in to your account
        </h1>
        <p className="mt-2 text-sm text-gray-600">
          Welcome back! Please enter your details
        </p>
      </div>

      {/* Error message */}
      {error && (
        <div className="flex items-center gap-2 p-3 text-sm text-red-800 bg-red-50 border border-red-200 rounded-md">
          <AlertCircle className="h-4 w-4 flex-shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {/* Login form */}
      <form onSubmit={handleSubmit(onSubmit)} className="space-y-4">
        {/* Tenant field (optional) */}
        {showTenantField && (
          <Input
            label="Workspace"
            placeholder="your-workspace"
            error={errors.tenantSlug?.message}
            {...register('tenantSlug')}
          />
        )}

        {/* Email field */}
        <Input
          type="email"
          label="Email address"
          placeholder="Enter your email"
          error={errors.email?.message}
          autoComplete="email"
          {...register('email')}
        />

        {/* Password field */}
        <div className="relative">
          <Input
            type={showPassword ? 'text' : 'password'}
            label="Password"
            placeholder="Enter your password"
            error={errors.password?.message}
            autoComplete="current-password"
            rightIcon={
              <button
                type="button"
                onClick={() => setShowPassword(!showPassword)}
                className="p-1 text-gray-400 hover:text-gray-600"
                aria-label={showPassword ? 'Hide password' : 'Show password'}
              >
                {showPassword ? (
                  <EyeOff className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
              </button>
            }
            {...register('password')}
          />
        </div>

        {/* Remember me and forgot password */}
        <div className="flex items-center justify-between">
          <label className="flex items-center">
            <input
              type="checkbox"
              className="h-4 w-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500"
              {...register('rememberMe')}
            />
            <span className="ml-2 text-sm text-gray-600">Remember me</span>
          </label>

          <button
            type="button"
            onClick={onForgotPasswordClick}
            className="text-sm text-blue-600 hover:text-blue-500 font-medium"
          >
            Forgot password?
          </button>
        </div>

        {/* Submit button */}
        <Button
          type="submit"
          loading={isLoading}
          disabled={!isValid || isLoading}
          className="w-full"
        >
          {isLoading ? 'Signing in...' : 'Sign in'}
        </Button>
      </form>

      {/* Register link */}
      <div className="text-center">
        <p className="text-sm text-gray-600">
          Don't have an account?{' '}
          <button
            type="button"
            onClick={onRegisterClick}
            className="font-medium text-blue-600 hover:text-blue-500"
          >
            Sign up
          </button>
        </p>
      </div>
    </div>
  )
}

/**
 * Two-factor authentication form component
 */
interface TwoFactorFormProps {
  onSubmit: (code: string) => void
  onBack: () => void
  isLoading: boolean
  error: string | null
  className?: string
}

const TwoFactorForm: React.FC<TwoFactorFormProps> = ({
  onSubmit,
  onBack,
  isLoading,
  error,
  className,
}) => {
  const [code, setCode] = React.useState('')

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    if (code.length === 6) {
      onSubmit(code)
    }
  }

  const handleCodeChange = (value: string) => {
    // Only allow numeric input and limit to 6 digits
    const numericValue = value.replace(/[^0-9]/g, '').slice(0, 6)
    setCode(numericValue)
  }

  return (
    <div className={cn('w-full max-w-md space-y-6', className)}>
      {/* Header */}
      <div className="text-center">
        <div className="w-12 h-12 bg-blue-100 rounded-full flex items-center justify-center mx-auto mb-4">
          <CheckCircle className="h-6 w-6 text-blue-600" />
        </div>
        <h1 className="text-2xl font-bold text-gray-900">
          Two-factor authentication
        </h1>
        <p className="mt-2 text-sm text-gray-600">
          Enter the 6-digit code from your authenticator app
        </p>
      </div>

      {/* Error message */}
      {error && (
        <div className="flex items-center gap-2 p-3 text-sm text-red-800 bg-red-50 border border-red-200 rounded-md">
          <AlertCircle className="h-4 w-4 flex-shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {/* Two-factor form */}
      <form onSubmit={handleSubmit} className="space-y-4">
        <Input
          type="text"
          label="Verification code"
          placeholder="000000"
          value={code}
          onChange={(e) => handleCodeChange(e.target.value)}
          maxLength={6}
          className="text-center text-2xl tracking-widest"
          autoComplete="one-time-code"
        />

        <div className="space-y-3">
          <Button
            type="submit"
            loading={isLoading}
            disabled={code.length !== 6 || isLoading}
            className="w-full"
          >
            {isLoading ? 'Verifying...' : 'Verify'}
          </Button>

          <Button
            type="button"
            variant="outline"
            onClick={onBack}
            disabled={isLoading}
            className="w-full"
          >
            Back to login
          </Button>
        </div>
      </form>

      {/* Help text */}
      <div className="text-center">
        <p className="text-xs text-gray-500">
          Can't access your authenticator app?{' '}
          <Link to="/auth/recovery" className="text-blue-600 hover:text-blue-500">
            Use recovery code
          </Link>
        </p>
      </div>
    </div>
  )
}

export default LoginForm
