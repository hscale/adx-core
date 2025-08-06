import React from 'react'
import { useForm } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import { z } from 'zod'
import { Link, useNavigate } from 'react-router-dom'
import { Button, Input, cn } from '@adx-core/ui-components'
import { authApi, isApiError, getErrorMessage, AUTH_ERROR_CODES } from '@adx-core/api-client'
import { Eye, EyeOff, AlertCircle, Check, UserPlus } from 'lucide-react'

/**
 * Password strength validation
 */
const passwordSchema = z
  .string()
  .min(8, 'Password must be at least 8 characters')
  .regex(/[A-Z]/, 'Password must contain at least one uppercase letter')
  .regex(/[a-z]/, 'Password must contain at least one lowercase letter')
  .regex(/[0-9]/, 'Password must contain at least one number')
  .regex(/[^A-Za-z0-9]/, 'Password must contain at least one special character')

/**
 * Registration form validation schema
 */
const registerSchema = z
  .object({
    firstName: z
      .string()
      .min(1, 'First name is required')
      .min(2, 'First name must be at least 2 characters')
      .max(50, 'First name must be less than 50 characters'),
    lastName: z
      .string()
      .min(1, 'Last name is required')
      .min(2, 'Last name must be at least 2 characters')
      .max(50, 'Last name must be less than 50 characters'),
    email: z
      .string()
      .min(1, 'Email is required')
      .email('Please enter a valid email address'),
    password: passwordSchema,
    confirmPassword: z
      .string()
      .min(1, 'Please confirm your password'),
    tenantName: z
      .string()
      .optional(),
    tenantSlug: z
      .string()
      .optional(),
    phone: z
      .string()
      .optional(),
    invitationToken: z
      .string()
      .optional(),
    acceptTerms: z
      .boolean()
      .refine((val) => val === true, 'You must accept the terms and conditions'),
    acceptPrivacy: z
      .boolean()
      .refine((val) => val === true, 'You must accept the privacy policy'),
  })
  .refine((data) => data.password === data.confirmPassword, {
    message: "Passwords don't match",
    path: ['confirmPassword'],
  })

type RegisterFormData = z.infer<typeof registerSchema>

/**
 * RegisterForm component props
 */
export interface RegisterFormProps {
  onSuccess?: () => void
  onLoginClick?: () => void
  className?: string
  invitationMode?: boolean
  defaultInvitationToken?: string
  showTenantFields?: boolean
}

/**
 * Password strength indicator
 */
const PasswordStrength: React.FC<{ password: string }> = ({ password }) => {
  const requirements = [
    { test: /.{8,}/, label: 'At least 8 characters' },
    { test: /[A-Z]/, label: 'One uppercase letter' },
    { test: /[a-z]/, label: 'One lowercase letter' },
    { test: /[0-9]/, label: 'One number' },
    { test: /[^A-Za-z0-9]/, label: 'One special character' },
  ]

  const score = requirements.reduce((acc, req) => {
    return acc + (req.test.test(password) ? 1 : 0)
  }, 0)

  const getStrengthColor = () => {
    if (score < 2) return 'bg-red-500'
    if (score < 4) return 'bg-yellow-500'
    return 'bg-green-500'
  }

  const getStrengthText = () => {
    if (score < 2) return 'Weak'
    if (score < 4) return 'Medium'
    return 'Strong'
  }

  if (!password) return null

  return (
    <div className="mt-2 space-y-2">
      <div className="flex items-center gap-2">
        <div className="flex-1 bg-gray-200 rounded-full h-2">
          <div
            className={cn('h-2 rounded-full transition-all', getStrengthColor())}
            style={{ width: `${(score / 5) * 100}%` }}
          />
        </div>
        <span className="text-xs text-gray-600">{getStrengthText()}</span>
      </div>
      <div className="space-y-1">
        {requirements.map((req, index) => (
          <div key={index} className="flex items-center gap-2">
            <div
              className={cn(
                'w-3 h-3 rounded-full flex items-center justify-center',
                req.test.test(password) ? 'bg-green-100' : 'bg-gray-100'
              )}
            >
              {req.test.test(password) && (
                <Check className="w-2 h-2 text-green-600" />
              )}
            </div>
            <span
              className={cn(
                'text-xs',
                req.test.test(password) ? 'text-green-600' : 'text-gray-500'
              )}
            >
              {req.label}
            </span>
          </div>
        ))}
      </div>
    </div>
  )
}

/**
 * RegisterForm component for user registration
 *
 * Features:
 * - Complete form validation with password strength
 * - Multi-tenant support with optional tenant creation
 * - Invitation-based registration
 * - Terms and privacy policy acceptance
 * - Real-time validation feedback
 * - Responsive design
 */
export const RegisterForm: React.FC<RegisterFormProps> = ({
  onSuccess,
  onLoginClick,
  className,
  invitationMode = false,
  defaultInvitationToken,
  showTenantFields = !invitationMode,
}) => {
  const navigate = useNavigate()
  const [showPassword, setShowPassword] = React.useState(false)
  const [showConfirmPassword, setShowConfirmPassword] = React.useState(false)
  const [isLoading, setIsLoading] = React.useState(false)
  const [error, setError] = React.useState<string | null>(null)
  const [registrationSuccess, setRegistrationSuccess] = React.useState(false)

  const {
    register,
    handleSubmit,
    formState: { errors, isValid },
    setError: setFieldError,
    watch,
  } = useForm<RegisterFormData>({
    resolver: zodResolver(registerSchema),
    defaultValues: {
      firstName: '',
      lastName: '',
      email: '',
      password: '',
      confirmPassword: '',
      tenantName: '',
      tenantSlug: '',
      phone: '',
      invitationToken: defaultInvitationToken || '',
      acceptTerms: false,
      acceptPrivacy: false,
    },
    mode: 'onChange',
  })

  const watchedPassword = watch('password')
  const watchedTenantName = watch('tenantName')

  // Auto-generate tenant slug from tenant name
  React.useEffect(() => {
    if (watchedTenantName && showTenantFields) {
      const slug = watchedTenantName
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '')

      // Update the form value without triggering validation
      const form = document.querySelector('input[name="tenantSlug"]') as HTMLInputElement
      if (form) {
        form.value = slug
      }
    }
  }, [watchedTenantName, showTenantFields])

  /**
   * Handle form submission
   */
  const onSubmit = async (data: RegisterFormData) => {
    try {
      setIsLoading(true)
      setError(null)

      const response = await authApi.register({
        firstName: data.firstName,
        lastName: data.lastName,
        email: data.email,
        password: data.password,
        tenantName: data.tenantName || undefined,
        tenantSlug: data.tenantSlug || undefined,
        phone: data.phone || undefined,
        invitationToken: data.invitationToken || undefined,
        timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
        locale: navigator.language,
        acceptTerms: data.acceptTerms,
        acceptPrivacy: data.acceptPrivacy,
      })

      setRegistrationSuccess(true)

      // If auto-login after registration
      if (response.tokens) {
        onSuccess?.()
        navigate('/', { replace: true })
      } else {
        // Show success message and redirect to login after delay
        setTimeout(() => {
          navigate('/auth/login', {
            state: {
              message: 'Registration successful! Please check your email to verify your account.',
              email: data.email
            }
          })
        }, 3000)
      }

    } catch (err) {
      setIsLoading(false)

      if (isApiError(err)) {
        switch (err.code) {
          case AUTH_ERROR_CODES.EMAIL_ALREADY_EXISTS:
            setFieldError('email', { message: 'An account with this email already exists' })
            break
          case AUTH_ERROR_CODES.PASSWORD_TOO_WEAK:
            setFieldError('password', { message: 'Password does not meet security requirements' })
            break
          case AUTH_ERROR_CODES.INVITATION_INVALID:
            setFieldError('invitationToken', { message: 'Invalid invitation token' })
            break
          case AUTH_ERROR_CODES.INVITATION_EXPIRED:
            setFieldError('invitationToken', { message: 'Invitation has expired' })
            break
          default:
            setError(getErrorMessage(err))
        }
      } else {
        setError('An unexpected error occurred. Please try again.')
      }
    }
  }

  // Show success screen
  if (registrationSuccess) {
    return (
      <div className={cn('w-full max-w-md space-y-6 text-center', className)}>
        <div className="w-16 h-16 bg-green-100 rounded-full flex items-center justify-center mx-auto">
          <Check className="w-8 h-8 text-green-600" />
        </div>
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Registration successful!</h1>
          <p className="mt-2 text-sm text-gray-600">
            {invitationMode
              ? 'Welcome to the team! You can now start using ADX CORE.'
              : 'Please check your email to verify your account before signing in.'}
          </p>
        </div>
        <Button onClick={() => navigate('/auth/login')} className="w-full">
          Continue to Sign In
        </Button>
      </div>
    )
  }

  return (
    <div className={cn('w-full max-w-md space-y-6', className)}>
      {/* Header */}
      <div className="text-center">
        <div className="w-12 h-12 bg-blue-100 rounded-full flex items-center justify-center mx-auto mb-4">
          <UserPlus className="w-6 h-6 text-blue-600" />
        </div>
        <h1 className="text-2xl font-bold text-gray-900">
          {invitationMode ? 'Accept invitation' : 'Create your account'}
        </h1>
        <p className="mt-2 text-sm text-gray-600">
          {invitationMode
            ? 'Complete your profile to join the workspace'
            : 'Get started with ADX CORE today'}
        </p>
      </div>

      {/* Error message */}
      {error && (
        <div className="flex items-center gap-2 p-3 text-sm text-red-800 bg-red-50 border border-red-200 rounded-md">
          <AlertCircle className="h-4 w-4 flex-shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {/* Registration form */}
      <form onSubmit={handleSubmit(onSubmit)} className="space-y-4">
        {/* Personal information */}
        <div className="grid grid-cols-2 gap-3">
          <Input
            label="First name"
            placeholder="John"
            error={errors.firstName?.message}
            autoComplete="given-name"
            {...register('firstName')}
          />
          <Input
            label="Last name"
            placeholder="Doe"
            error={errors.lastName?.message}
            autoComplete="family-name"
            {...register('lastName')}
          />
        </div>

        <Input
          type="email"
          label="Email address"
          placeholder="john@company.com"
          error={errors.email?.message}
          autoComplete="email"
          {...register('email')}
        />

        <Input
          type="tel"
          label="Phone number (optional)"
          placeholder="+1 (555) 123-4567"
          error={errors.phone?.message}
          autoComplete="tel"
          {...register('phone')}
        />

        {/* Tenant information (if not invitation mode) */}
        {showTenantFields && (
          <>
            <Input
              label="Workspace name"
              placeholder="Acme Corporation"
              error={errors.tenantName?.message}
              helperText="The name of your organization or workspace"
              {...register('tenantName')}
            />
            <Input
              label="Workspace URL"
              placeholder="acme-corp"
              error={errors.tenantSlug?.message}
              helperText="This will be part of your workspace URL"
              leftIcon={<span className="text-sm text-gray-500">adx.com/</span>}
              {...register('tenantSlug')}
            />
          </>
        )}

        {/* Invitation token (if invitation mode) */}
        {invitationMode && (
          <Input
            label="Invitation token"
            placeholder="inv_xxxxxxxxxxxxxxxx"
            error={errors.invitationToken?.message}
            {...register('invitationToken')}
          />
        )}

        {/* Password fields */}
        <div className="space-y-4">
          <div>
            <Input
              type={showPassword ? 'text' : 'password'}
              label="Password"
              placeholder="Create a strong password"
              error={errors.password?.message}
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
              {...register('password')}
            />
            <PasswordStrength password={watchedPassword} />
          </div>

          <Input
            type={showConfirmPassword ? 'text' : 'password'}
            label="Confirm password"
            placeholder="Confirm your password"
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
        </div>

        {/* Terms and conditions */}
        <div className="space-y-3">
          <div className="flex items-start gap-3">
            <input
              type="checkbox"
              id="acceptTerms"
              className="mt-1 h-4 w-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500"
              {...register('acceptTerms')}
            />
            <label htmlFor="acceptTerms" className="text-sm text-gray-600">
              I agree to the{' '}
              <Link
                to="/legal/terms"
                target="_blank"
                className="text-blue-600 hover:text-blue-500"
              >
                Terms and Conditions
              </Link>
            </label>
          </div>
          {errors.acceptTerms && (
            <p className="text-sm text-red-600">{errors.acceptTerms.message}</p>
          )}

          <div className="flex items-start gap-3">
            <input
              type="checkbox"
              id="acceptPrivacy"
              className="mt-1 h-4 w-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500"
              {...register('acceptPrivacy')}
            />
            <label htmlFor="acceptPrivacy" className="text-sm text-gray-600">
              I agree to the{' '}
              <Link
                to="/legal/privacy"
                target="_blank"
                className="text-blue-600 hover:text-blue-500"
              >
                Privacy Policy
              </Link>
            </label>
          </div>
          {errors.acceptPrivacy && (
            <p className="text-sm text-red-600">{errors.acceptPrivacy.message}</p>
          )}
        </div>

        {/* Submit button */}
        <Button
          type="submit"
          loading={isLoading}
          disabled={!isValid || isLoading}
          className="w-full"
        >
          {isLoading
            ? 'Creating account...'
            : invitationMode
            ? 'Accept invitation'
            : 'Create account'}
        </Button>
      </form>

      {/* Login link */}
      <div className="text-center">
        <p className="text-sm text-gray-600">
          Already have an account?{' '}
          <button
            type="button"
            onClick={onLoginClick}
            className="font-medium text-blue-600 hover:text-blue-500"
          >
            Sign in
          </button>
        </p>
      </div>
    </div>
  )
}

export default RegisterForm
