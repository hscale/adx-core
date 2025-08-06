/**
 * ADX CORE Design Tokens - Colors
 *
 * Enterprise-grade color palette for multi-tenant applications
 * Following accessibility guidelines (WCAG 2.1 AA compliance)
 */

export const colors = {
  // Primary brand colors
  primary: {
    50: '#eff6ff',
    100: '#dbeafe',
    200: '#bfdbfe',
    300: '#93c5fd',
    400: '#60a5fa',
    500: '#3b82f6', // Main brand color
    600: '#2563eb',
    700: '#1d4ed8',
    800: '#1e40af',
    900: '#1e3a8a',
    950: '#172554',
  },

  // Secondary/accent colors
  secondary: {
    50: '#f8fafc',
    100: '#f1f5f9',
    200: '#e2e8f0',
    300: '#cbd5e1',
    400: '#94a3b8',
    500: '#64748b',
    600: '#475569',
    700: '#334155',
    800: '#1e293b',
    900: '#0f172a',
    950: '#020617',
  },

  // Success states
  success: {
    50: '#f0fdf4',
    100: '#dcfce7',
    200: '#bbf7d0',
    300: '#86efac',
    400: '#4ade80',
    500: '#22c55e',
    600: '#16a34a',
    700: '#15803d',
    800: '#166534',
    900: '#14532d',
    950: '#052e16',
  },

  // Warning states
  warning: {
    50: '#fffbeb',
    100: '#fef3c7',
    200: '#fde68a',
    300: '#fcd34d',
    400: '#fbbf24',
    500: '#f59e0b',
    600: '#d97706',
    700: '#b45309',
    800: '#92400e',
    900: '#78350f',
    950: '#451a03',
  },

  // Error/danger states
  error: {
    50: '#fef2f2',
    100: '#fee2e2',
    200: '#fecaca',
    300: '#fca5a5',
    400: '#f87171',
    500: '#ef4444',
    600: '#dc2626',
    700: '#b91c1c',
    800: '#991b1b',
    900: '#7f1d1d',
    950: '#450a0a',
  },

  // Info states
  info: {
    50: '#eff6ff',
    100: '#dbeafe',
    200: '#bfdbfe',
    300: '#93c5fd',
    400: '#60a5fa',
    500: '#3b82f6',
    600: '#2563eb',
    700: '#1d4ed8',
    800: '#1e40af',
    900: '#1e3a8a',
    950: '#172554',
  },

  // Neutral grays for backgrounds, borders, text
  gray: {
    50: '#f9fafb',
    100: '#f3f4f6',
    200: '#e5e7eb',
    300: '#d1d5db',
    400: '#9ca3af',
    500: '#6b7280',
    600: '#4b5563',
    700: '#374151',
    800: '#1f2937',
    900: '#111827',
    950: '#030712',
  },

  // Specialized colors for enterprise features
  enterprise: {
    // Workflow status colors
    workflow: {
      pending: '#f59e0b',
      running: '#3b82f6',
      completed: '#22c55e',
      failed: '#ef4444',
      cancelled: '#6b7280',
    },

    // Tenant-specific accent colors (can be overridden per tenant)
    tenant: {
      primary: '#3b82f6',
      accent: '#8b5cf6',
    },

    // Security/permission level indicators
    security: {
      low: '#22c55e',
      medium: '#f59e0b',
      high: '#ef4444',
      critical: '#7c2d12',
    },
  },
} as const

/**
 * Semantic color mappings for consistent usage across components
 */
export const semanticColors = {
  background: {
    primary: colors.gray[50],
    secondary: colors.gray[100],
    tertiary: colors.gray[200],
    inverse: colors.gray[900],
    overlay: 'rgba(0, 0, 0, 0.5)',
  },

  text: {
    primary: colors.gray[900],
    secondary: colors.gray[600],
    tertiary: colors.gray[500],
    inverse: colors.gray[50],
    link: colors.primary[600],
    linkHover: colors.primary[700],
  },

  border: {
    primary: colors.gray[200],
    secondary: colors.gray[300],
    focus: colors.primary[500],
    error: colors.error[500],
    success: colors.success[500],
  },

  surface: {
    primary: '#ffffff',
    secondary: colors.gray[50],
    tertiary: colors.gray[100],
    elevated: '#ffffff',
    overlay: colors.gray[900],
  },
} as const

/**
 * Dark mode color overrides
 */
export const darkColors = {
  background: {
    primary: colors.gray[900],
    secondary: colors.gray[800],
    tertiary: colors.gray[700],
    inverse: colors.gray[50],
    overlay: 'rgba(0, 0, 0, 0.8)',
  },

  text: {
    primary: colors.gray[50],
    secondary: colors.gray[300],
    tertiary: colors.gray[400],
    inverse: colors.gray[900],
    link: colors.primary[400],
    linkHover: colors.primary[300],
  },

  border: {
    primary: colors.gray[700],
    secondary: colors.gray[600],
    focus: colors.primary[400],
    error: colors.error[400],
    success: colors.success[400],
  },

  surface: {
    primary: colors.gray[900],
    secondary: colors.gray[800],
    tertiary: colors.gray[700],
    elevated: colors.gray[800],
    overlay: colors.gray[50],
  },
} as const

export type ColorScale = typeof colors.primary
export type SemanticColors = typeof semanticColors
export type DarkColors = typeof darkColors
