import React, { createContext, useContext, ReactNode } from 'react'
import { useFeatureFlags, FeatureFlagContext } from '../hooks/useFeatureFlags'
import { useAuth } from '../hooks/useAuth'
import { useGlobalState } from '@adx-core/global-state'

interface FeatureFlagProviderProps {
  children: ReactNode
  context?: Partial<FeatureFlagContext>
}

const FeatureFlagContext = createContext<ReturnType<typeof useFeatureFlags> | undefined>(undefined)

export const FeatureFlagProvider: React.FC<FeatureFlagProviderProps> = ({
  children,
  context: providedContext = {},
}) => {
  const { user } = useAuth()
  const { currentTenant } = useGlobalState()

  // Build context from auth and global state
  const flagContext: FeatureFlagContext = {
    userId: user?.id,
    userRole: user?.role,
    tenantId: currentTenant?.id,
    userSegment: user?.segment || 'default',
    sessionId: window.sessionStorage.getItem('session-id') || 'anonymous',
    ...providedContext,
  }

  const featureFlags = useFeatureFlags(flagContext)

  return (
    <FeatureFlagContext.Provider value={featureFlags}>
      {children}
    </FeatureFlagContext.Provider>
  )
}

export const useFeatureFlagContext = () => {
  const context = useContext(FeatureFlagContext)
  if (context === undefined) {
    throw new Error('useFeatureFlagContext must be used within a FeatureFlagProvider')
  }
  return context
}

// Feature gate component with provider context
export const FeatureGate: React.FC<{
  flag: string
  fallback?: ReactNode
  children: ReactNode
}> = ({ flag, fallback = null, children }) => {
  const { isEnabled } = useFeatureFlagContext()

  return isEnabled(flag) ? <>{children}</> : <>{fallback}</>
}

// Conditional render based on multiple flags
export const MultiFeatureGate: React.FC<{
  flags: string[]
  mode?: 'all' | 'any'
  fallback?: ReactNode
  children: ReactNode
}> = ({ flags, mode = 'all', fallback = null, children }) => {
  const { isEnabled } = useFeatureFlagContext()

  const shouldRender = mode === 'all'
    ? flags.every(flag => isEnabled(flag))
    : flags.some(flag => isEnabled(flag))

  return shouldRender ? <>{children}</> : <>{fallback}</>
}

// HOC for feature gating components
export const withFeatureFlag = (
  Component: React.ComponentType,
  flag: string,
  fallback?: ReactNode
) => {
  return (props: any) => (
    <FeatureGate flag={flag} fallback={fallback}>
      <Component {...props} />
    </FeatureGate>
  )
}

export default FeatureFlagProvider
