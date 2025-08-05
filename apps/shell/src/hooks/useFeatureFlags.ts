import { useState, useEffect, useCallback } from 'react'
import { useEventBus } from '@adx-core/event-bus'
import { useMonitoring } from '@adx-core/monitoring'

interface FeatureFlag {
  key: string
  enabled: boolean
  rolloutPercentage: number
  conditions?: {
    userRole?: string[]
    tenantId?: string[]
    userSegment?: string[]
  }
  metadata?: {
    description?: string
    owner?: string
    createdAt?: string
    updatedAt?: string
  }
}

interface FeatureFlagsState {
  flags: Record<string, FeatureFlag>
  isLoading: boolean
  error: string | null
  lastUpdated: string | null
}

interface FeatureFlagContext {
  userId?: string
  userRole?: string
  tenantId?: string
  userSegment?: string
  sessionId?: string
}

export const useFeatureFlags = (context?: FeatureFlagContext) => {
  const [state, setState] = useState<FeatureFlagsState>({
    flags: {},
    isLoading: true,
    error: null,
    lastUpdated: null,
  })

  const eventBus = useEventBus()
  const { trackEvent } = useMonitoring()

  // Check if a feature flag is enabled
  const isEnabled = useCallback((flagKey: string): boolean => {
    const flag = state.flags[flagKey]

    if (!flag) {
      // Track unknown flag usage
      trackEvent('feature_flag_unknown', {
        flagKey,
        timestamp: new Date().toISOString(),
        context,
      })
      return false
    }

    // Check if flag is globally disabled
    if (!flag.enabled) {
      return false
    }

    // Check rollout percentage
    if (flag.rolloutPercentage < 100) {
      const hash = hashString(`${flagKey}-${context?.userId || 'anonymous'}`)
      const userPercentile = hash % 100

      if (userPercentile >= flag.rolloutPercentage) {
        return false
      }
    }

    // Check conditions
    if (flag.conditions) {
      const { userRole, tenantId, userSegment } = flag.conditions

      if (userRole && context?.userRole && !userRole.includes(context.userRole)) {
        return false
      }

      if (tenantId && context?.tenantId && !tenantId.includes(context.tenantId)) {
        return false
      }

      if (userSegment && context?.userSegment && !userSegment.includes(context.userSegment)) {
        return false
      }
    }

    return true
  }, [state.flags, context, trackEvent])

  // Get flag value with fallback
  const getFlag = useCallback((flagKey: string, fallback: boolean = false): boolean => {
    const result = isEnabled(flagKey)

    // Track flag evaluation
    trackEvent('feature_flag_evaluated', {
      flagKey,
      result,
      fallback,
      timestamp: new Date().toISOString(),
      context,
    })

    return result
  }, [isEnabled, context, trackEvent])

  // Get all enabled flags
  const getEnabledFlags = useCallback((): string[] => {
    return Object.keys(state.flags).filter(key => isEnabled(key))
  }, [state.flags, isEnabled])

  // Get flag metadata
  const getFlagMetadata = useCallback((flagKey: string): FeatureFlag | null => {
    return state.flags[flagKey] || null
  }, [state.flags])

  // Simple hash function for consistent user bucketing
  const hashString = (str: string): number => {
    let hash = 0
    for (let i = 0; i < str.length; i++) {
      const char = str.charCodeAt(i)
      hash = ((hash << 5) - hash) + char
      hash = hash & hash // Convert to 32-bit integer
    }
    return Math.abs(hash)
  }

  // Fetch feature flags from API
  const fetchFeatureFlags = useCallback(async (): Promise<void> => {
    setState(prev => ({ ...prev, isLoading: true, error: null }))

    try {
      const queryParams = new URLSearchParams()

      if (context?.userId) queryParams.append('userId', context.userId)
      if (context?.userRole) queryParams.append('userRole', context.userRole)
      if (context?.tenantId) queryParams.append('tenantId', context.tenantId)
      if (context?.userSegment) queryParams.append('userSegment', context.userSegment)

      const response = await fetch(`/api/feature-flags?${queryParams.toString()}`, {
        headers: {
          'Content-Type': 'application/json',
          'X-Session-ID': context?.sessionId || 'anonymous',
        },
      })

      if (!response.ok) {
        throw new Error(`Failed to fetch feature flags: ${response.statusText}`)
      }

      const data = await response.json()
      const flagsMap: Record<string, FeatureFlag> = {}

      // Convert array to map for easier lookup
      data.flags?.forEach((flag: FeatureFlag) => {
        flagsMap[flag.key] = flag
      })

      setState({
        flags: flagsMap,
        isLoading: false,
        error: null,
        lastUpdated: new Date().toISOString(),
      })

      // Track successful fetch
      trackEvent('feature_flags_fetched', {
        flagCount: Object.keys(flagsMap).length,
        timestamp: new Date().toISOString(),
        context,
      })

    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : 'Unknown error'

      setState(prev => ({
        ...prev,
        isLoading: false,
        error: errorMessage,
      }))

      // Track fetch error
      trackEvent('feature_flags_fetch_error', {
        error: errorMessage,
        timestamp: new Date().toISOString(),
        context,
      })

      console.error('Failed to fetch feature flags:', error)
    }
  }, [context, trackEvent])

  // Initialize feature flags on mount
  useEffect(() => {
    fetchFeatureFlags()
  }, [fetchFeatureFlags])

  // Listen for feature flag updates
  useEffect(() => {
    const handleFlagUpdate = (event: CustomEvent) => {
      const { flagKey, enabled, rolloutPercentage } = event.detail

      setState(prev => ({
        ...prev,
        flags: {
          ...prev.flags,
          [flagKey]: {
            ...prev.flags[flagKey],
            enabled,
            rolloutPercentage,
          },
        },
        lastUpdated: new Date().toISOString(),
      }))

      trackEvent('feature_flag_updated', {
        flagKey,
        enabled,
        rolloutPercentage,
        timestamp: new Date().toISOString(),
      })
    }

    const handleFlagRefresh = () => {
      fetchFeatureFlags()
    }

    eventBus.on('feature-flag:update', handleFlagUpdate)
    eventBus.on('feature-flag:refresh', handleFlagRefresh)

    return () => {
      eventBus.off('feature-flag:update', handleFlagUpdate)
      eventBus.off('feature-flag:refresh', handleFlagRefresh)
    }
  }, [eventBus, fetchFeatureFlags, trackEvent])

  // Set up polling for flag updates (optional)
  useEffect(() => {
    const pollInterval = 5 * 60 * 1000 // 5 minutes

    const intervalId = setInterval(() => {
      fetchFeatureFlags()
    }, pollInterval)

    return () => clearInterval(intervalId)
  }, [fetchFeatureFlags])

  // Emergency flag override (for testing/debugging)
  const overrideFlag = useCallback((flagKey: string, enabled: boolean): void => {
    if (process.env.NODE_ENV !== 'development') {
      console.warn('Flag override is only available in development mode')
      return
    }

    setState(prev => ({
      ...prev,
      flags: {
        ...prev.flags,
        [flagKey]: {
          key: flagKey,
          enabled,
          rolloutPercentage: enabled ? 100 : 0,
          metadata: {
            description: 'Development override',
            owner: 'developer',
            createdAt: new Date().toISOString(),
            updatedAt: new Date().toISOString(),
          },
        },
      },
    }))

    trackEvent('feature_flag_overridden', {
      flagKey,
      enabled,
      timestamp: new Date().toISOString(),
    })
  }, [trackEvent])

  // Clear all overrides
  const clearOverrides = useCallback((): void => {
    if (process.env.NODE_ENV !== 'development') {
      console.warn('Clear overrides is only available in development mode')
      return
    }

    fetchFeatureFlags()
  }, [fetchFeatureFlags])

  return {
    // State
    flags: state.flags,
    isLoading: state.isLoading,
    error: state.error,
    lastUpdated: state.lastUpdated,

    // Core methods
    isEnabled,
    getFlag,
    getEnabledFlags,
    getFlagMetadata,

    // Actions
    refresh: fetchFeatureFlags,

    // Development utilities
    overrideFlag,
    clearOverrides,
  }
}

// Higher-order component for feature flag gating
export interface FeatureGateProps {
  flag: string
  fallback?: React.ReactNode
  children: React.ReactNode
  context?: FeatureFlagContext
}

export const FeatureGate: React.FC<FeatureGateProps> = ({
  flag,
  fallback = null,
  children,
  context,
}) => {
  const { isEnabled } = useFeatureFlags(context)

  return isEnabled(flag) ? <>{children}</> : <>{fallback}</>
}

export default useFeatureFlags
