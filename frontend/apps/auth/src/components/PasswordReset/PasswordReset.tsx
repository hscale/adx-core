import React from 'react'
import { useForm } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import { z } from 'zod'
import { useSearchParams } from 'react-router-dom'
import { Button, Input, cn } from '@adx-core/ui-components'
import { authApi, isApiError, getErrorMessage } from '@adx-core/api-client'
import { AlertCircle, Check, Mail, Lock, Eye, EyeOff } from 'lucide-react'

/**
 * Password reset request schema
 */
const resetRequestSchema = z.object({
  email: z
    .string()
    .min(1, 'Email is required')
    .email('Please enter a valid email address'),
})

/**
 * Password reset confirmation schema
 */
const resetConfirmSchema = z
  .object({
    token: z.string().min(1, 'Reset token is required'),
    newPassword: z
      .string()
      .min(8, 'Password must be at least 8 characters')
      .regex(/[A-Z]/, 'Password must contain at least one uppercase letter')
      .regex(/[a-z]/, 'Password must contain at least one lowercase letter')
      .regex(/[0-9]/, 'Password must contain at least one number')
      .regex(/[^A-Za-z0-9]/, 'Password must contain at least one special character'),
    confirmPassword: z.string().min(1, 'Please confirm your password'),
  })
  .refine((data) => data.newPassword === data.confirmPassword, {
    message: "Passwords don't match",
    path: ['confirmPassword'],
  })

type ResetRequestData = z.infer<typeof resetRequestSchema>
type ResetConfirmData = z.infer<typeof resetConfirmSchema>

/**
 * PasswordReset component props
 */
export interface PasswordResetProps {
  mode?: 'request' | 'reset'
  onBackToLogin?: () => void
  onSuccess?: () => void
  className?: string
}

/**
 * PasswordReset component for password recovery
 *
 * Supports two modes:
 * - request: Send password reset email
 * - reset: Reset password with token
 */
export const PasswordReset: React.FC<PasswordResetProps> = ({
  mode = 'request',
  onBackToLogin,
  onSuccess,
  className,
}) => {
  const [searchParams] = useSearchParams()
  const [currentMode, setCurrentMode] = React.useState(mode)
  const [isLoading, setIsLoading] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)
  const [emailSent, setEmailSent] = React.useState(false)
  const [resetSuccess, setResetSuccess] = React.useState(false)
  const [showPassword, setShowPassword] = React.useState(false)
  const [showConfirmPassword, setShowConfirmPassword] = React.useState(false)

  const token = searchParams.get('token') || ''

  // Determine mode based on token presence
  React.useEffect(() => {
    if (token && currentMode === 'request') {
      setCurrentMode('reset')
    }
  }, [token, currentMode])

  /**
   * Form for password reset request
   */
  const RequestForm: React.FC = () => {
    const {
      register,
      handleSubmit,
      formState: { errors, isValid },
    } = useForm<ResetRequestData>({
      resolver: zodResolver(resetRequestSchema),
      defaultValues: { email: '' },
      mode: 'onChange',
    })

    const onSubmit = async (data: ResetRequestData) => {
      try {
        setIsLoading(true)
        setError(null)

        await authApi.requestPasswordReset(data.email)
        setEmailSent(true)
      } catch (err) {
        setError(getErrorMessage(err))
      } finally {
        setIsLoading(false)
      }
    }

    if (emailSent) {
      return (
        <div className="text-center space-y-4">
          <div className="w-16 h-16 bg-green-100 rounded-full flex items-center justify-center mx-auto">
            <Mail className="w-8 h-8 text-green-600" />
          </div>
          <div>
            <h2 className="text-xl font-semibold text-gray-900">
              Check your email
            </h2>
            <p className="mt-2 text-sm text-gray-600">
              We've sent a password reset link to your email address.
              Please check your inbox and follow the instructions.
            </p>
          </div>
          <div className="space-y-2">
            <Button
              variant="outline"
              onClick={() => setEmailSent(false)}
              className="w-full"
            >
              Send another email
            </Button>
            <Button
              variant="ghost"
              onClick={onBackToLogin}
              className="w-full"
            >
              Back to sign in
            </Button>
          </div>
        </div>
      )
    }

    return (
      <div className="space-y-6">
        <div className="text-center">
          <div className="w-12 h-12 bg-blue-100 rounded-full flex items-center justify-center mx-auto mb-4">
            <Lock className="w-6 h-6 text-blue-600" />
          </div>
          <h1 className="text-2xl font-bold text-gray-900">
            Forgot your password?
          </h1>
          <p className="mt-2 text-sm text-gray-600">
            No worries! Enter your email and we'll send you a reset link.
          </p>
        </div>

        {error && (
          <div className="flex items-center gap-2 p-3 text-sm text-red-800 bg-red-50 border border-red-200 rounded-md">
            <AlertCircle className="h-4 w-4 flex-shrink-0" />
            <span>{error}</span>
          </div>
        )}

        <form onSubmit={handleSubmit(onSubmit)} className="space-y-4">
          <Input
            type="email"
            label="Email address"
            placeholder="Enter your email"
            error={errors.email?.message}
            autoComplete="email"
            {...register('email')}
          />

          <Button
            type="submit"
            loading={isLoading}
            disabled={!isValid || isLoading}
            className="w-full"
          >
            {isLoading ? 'Sending...' : 'Send reset link'}
          </Button>
        </form>

        <div className="text-center">
          <button
            type="button"
            onClick={onBackToLogin}
            className="text-sm text-blue-600 hover:text-blue-500 font-medium"
          >
            ← Back to sign in
          </button>
        </div>
      </div>
    )
  }

  /**
   * Form for password reset confirmation
   */
  const ResetForm: React.FC = () => {
    const {
      register,
      handleSubmit,
      formState: { errors, isValid },
      watch,
    } = useForm<ResetConfirmData>({
      resolver: zodResolver(resetConfirmSchema),
      defaultValues: {
        token,
        newPassword: '',
        confirmPassword: '',
      },
      mode: 'onChange',
    })

    const watchedPassword = watch('newPassword')

    const onSubmit = async (data: ResetConfirmData) => {
      try {
        setIsLoading(true)
        setError(null)

        await authApi.resetPassword({
          token: data.token,
          newPassword: data.newPassword,
          confirmPassword: data.confirmPassword,
        })

        setResetSuccess(true)
      } catch (err) {
        if (isApiError(err) && err.code === 'TOKEN_EXPIRED') {
          setError('This reset link has expired. Please request a new one.')
        } else if (isApiError(err) && err.code === 'TOKEN_INVALID') {
          setError('This reset link is invalid. Please request a new one.')
        } else {
          setError(getErrorMessage(err))
        }
      } finally {
        setIsLoading(false)
      }
    }

    if (resetSuccess) {
      return (
        <div className="text-center space-y-4">
          <div className="w-16 h-16 bg-green-100 rounded-full flex items-center justify-center mx-auto">
            <Check className="w-8 h-8 text-green-600" />
          </div>
          <div>
            <h2 className="text-xl font-semibold text-gray-900">
              Password reset successful
            </h2>
            <p className="mt-2 text-sm text-gray-600">
              Your password has been updated. You can now sign in with your new password.
            </p>
          </div>
          <Button onClick={onSuccess || onBackToLogin} className="w-full">
            Continue to sign in
          </Button>
        </div>
      )
    }

    return (
      <div className="space-y-6">
        <div className="text-center">
          <div className="w-12 h-12 bg-blue-100 rounded-full flex items-center justify-center mx-auto mb-4">
            <Lock className="w-6 h-6 text-blue-600" />
          </div>
          <h1 className="text-2xl font-bold text-gray-900">
            Reset your password
          </h1>
          <p className="mt-2 text-sm text-gray-600">
            Please enter your new password below.
          </p>
        </div>

        {error && (
          <div className="flex items-center gap-2 p-3 text-sm text-red-800 bg-red-50 border border-red-200 rounded-md">
            <AlertCircle className="h-4 w-4 flex-shrink-0" />
            <span>{error}</span>
          </div>
        )}

        <form onSubmit={handleSubmit(onSubmit)} className="space-y-4">
          <input type="hidden" {...register('token')} />

          <Input
            type={showPassword ? 'text' : 'password'}
            label="New password"
            placeholder="Enter your new password"
            error={errors.newPassword?.message}
            autoComplete="new-password"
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
            {...register('newPassword')}
          />

          <Input
            type={showConfirmPassword ? 'text' : 'password'}
            label="Confirm new password"
            placeholder="Confirm your new password"
            error={errors.confirmPassword?.message}
            autoComplete="new-password"
            rightIcon={
              <button
                type="button"
                onClick={() => setShowConfirmPassword(!showConfirmPassword)}
                className="p-1 text-gray-400 hover:text-gray-600"
                aria-label={showConfirmPassword ? 'Hide password' : 'Show password'}
              >
                {showConfirmPassword ? (
                  <EyeOff className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
              </button>
            }
            {...register('confirmPassword')}
          />

          <Button
            type="submit"
            loading={isLoading}
            disabled={!isValid || isLoading}
            className="w-full"
          >
            {isLoading ? 'Updating password...' : 'Update password'}
          </Button>
        </form>

        <div className="text-center">
          <button
            type="button"
            onClick={onBackToLogin}
            className="text-sm text-blue-600 hover:text-blue-500 font-medium"
          >
            ← Back to sign in
          </button>
        </div>
      </div>
    )
  }

  return (
    <div className={cn('w-full max-w-md', className)}>
      {currentMode === 'request' ? <RequestForm /> : <ResetForm />}
    </div>
  )
}

export default PasswordReset
