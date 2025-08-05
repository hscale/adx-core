#!/bin/bash

# ADX CORE - Automated Frontend Migration Script
# Usage: ./scripts/migrate-frontend-automated.sh [phase|all]
# Example: ./scripts/migrate-frontend-automated.sh all
# Example: ./scripts/migrate-frontend-automated.sh auth

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${PURPLE}[SUCCESS]${NC} $1"
}

print_step() {
    echo -e "${CYAN}[STEP]${NC} $1"
}

# Configuration
MICRO_FRONTENDS=(
    "auth:3001:nodejs:4001"
    "tenant:3002:nodejs:4002"
    "file:3003:rust:4003"
    "user:3004:rust:4004"
    "workflow:3005:rust:4005"
    "dashboard:3006:nodejs:4006"
    "settings:3007:nodejs:4007"
)

SHELL_PORT=3000

# Check if running from project root
if [ ! -f "package.json" ] || [ ! -d "frontend" ]; then
    print_error "This script must be run from the ADX CORE project root directory"
    exit 1
fi

# Function to check prerequisites
check_prerequisites() {
    print_step "Checking prerequisites..."

    # Check Node.js
    if ! command -v node &> /dev/null; then
        print_error "Node.js is required but not installed"
        exit 1
    fi

    # Check npm
    if ! command -v npm &> /dev/null; then
        print_error "npm is required but not installed"
        exit 1
    fi

    # Check Rust (for Rust BFF services)
    if ! command -v cargo &> /dev/null; then
        print_warning "Rust is not installed. Rust BFF services will be skipped."
    fi

    # Check Docker (optional)
    if ! command -v docker &> /dev/null; then
        print_warning "Docker is not installed. Container builds will be skipped."
    fi

    print_success "Prerequisites check completed"
}

# Function to setup project structure
setup_project_structure() {
    print_step "Setting up project structure..."

    # Create micro-frontends directory structure
    mkdir -p micro-frontends/{shared/{design-system,types,utils,event-bus,state,monitoring},shell}
    mkdir -p bff-services
    mkdir -p monitoring/{dashboards,alerts}
    mkdir -p tests/{integration,e2e}

    print_success "Project structure created"
}

# Function to create shared packages
create_shared_packages() {
    print_step "Creating shared packages..."

    # Create shared design system
    create_shared_design_system

    # Create shared types
    create_shared_types

    # Create shared utilities
    create_shared_utils

    # Create event bus
    create_event_bus

    # Create global state management
    create_global_state

    # Create monitoring utilities
    create_monitoring_utils

    print_success "Shared packages created"
}

# Function to create shared design system
create_shared_design_system() {
    local design_dir="micro-frontends/shared/design-system"

    cat > "$design_dir/package.json" << 'EOF'
{
  "name": "@adx-core/design-system",
  "version": "1.0.0",
  "description": "ADX CORE Shared Design System",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc && vite build",
    "dev": "vite build --watch",
    "storybook": "storybook dev -p 6006",
    "build-storybook": "storybook build"
  },
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "tailwindcss": "^3.3.6",
    "@headlessui/react": "^1.7.17",
    "framer-motion": "^10.16.5",
    "lucide-react": "^0.294.0"
  },
  "devDependencies": {
    "@types/react": "^18.2.37",
    "@types/react-dom": "^18.2.15",
    "typescript": "^5.2.2",
    "vite": "^5.0.0",
    "@storybook/react-vite": "^7.5.3"
  },
  "peerDependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0"
  }
}
EOF

    # Create design system components
    mkdir -p "$design_dir/src/components"

    cat > "$design_dir/src/components/Button.tsx" << 'EOF'
import React from 'react'
import { motion } from 'framer-motion'

interface ButtonProps {
  variant?: 'primary' | 'secondary' | 'danger'
  size?: 'sm' | 'md' | 'lg'
  disabled?: boolean
  loading?: boolean
  children: React.ReactNode
  onClick?: () => void
  type?: 'button' | 'submit' | 'reset'
}

export const Button: React.FC<ButtonProps> = ({
  variant = 'primary',
  size = 'md',
  disabled = false,
  loading = false,
  children,
  onClick,
  type = 'button'
}) => {
  const baseClasses = "inline-flex items-center justify-center font-medium rounded-md focus:outline-none focus:ring-2 focus:ring-offset-2 transition-colors"

  const variantClasses = {
    primary: "bg-blue-600 hover:bg-blue-700 text-white focus:ring-blue-500",
    secondary: "bg-gray-200 hover:bg-gray-300 text-gray-900 focus:ring-gray-500",
    danger: "bg-red-600 hover:bg-red-700 text-white focus:ring-red-500"
  }

  const sizeClasses = {
    sm: "px-3 py-2 text-sm",
    md: "px-4 py-2 text-base",
    lg: "px-6 py-3 text-lg"
  }

  const classes = `${baseClasses} ${variantClasses[variant]} ${sizeClasses[size]} ${
    disabled || loading ? 'opacity-50 cursor-not-allowed' : ''
  }`

  return (
    <motion.button
      whileHover={{ scale: disabled || loading ? 1 : 1.02 }}
      whileTap={{ scale: disabled || loading ? 1 : 0.98 }}
      className={classes}
      disabled={disabled || loading}
      onClick={onClick}
      type={type}
    >
      {loading && (
        <svg className="animate-spin -ml-1 mr-3 h-5 w-5" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
          <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
          <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
        </svg>
      )}
      {children}
    </motion.button>
  )
}
EOF

    cat > "$design_dir/src/index.ts" << 'EOF'
export { Button } from './components/Button'
// Export other components here as they are created
EOF
}

# Function to create shared types
create_shared_types() {
    local types_dir="micro-frontends/shared/types"

    cat > "$types_dir/package.json" << 'EOF'
{
  "name": "@adx-core/shared-types",
  "version": "1.0.0",
  "description": "ADX CORE Shared TypeScript Types",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch"
  },
  "devDependencies": {
    "typescript": "^5.2.2"
  }
}
EOF

    cat > "$types_dir/src/index.ts" << 'EOF'
export interface User {
  id: string
  email: string
  firstName: string
  lastName: string
  roles: string[]
  tenantId: string
  preferences: UserPreferences
  createdAt: string
  updatedAt: string
}

export interface Tenant {
  id: string
  name: string
  domain: string
  settings: TenantSettings
  createdAt: string
  updatedAt: string
}

export interface UserPreferences {
  theme: 'light' | 'dark' | 'system'
  language: string
  timezone: string
  notifications: NotificationPreferences
}

export interface TenantSettings {
  branding: BrandingSettings
  features: FeatureSettings
  security: SecuritySettings
}

export interface BrandingSettings {
  logo?: string
  primaryColor: string
  secondaryColor: string
  favicon?: string
}

export interface FeatureSettings {
  fileManagement: boolean
  workflowEngine: boolean
  analytics: boolean
  apiAccess: boolean
}

export interface SecuritySettings {
  mfaRequired: boolean
  passwordPolicy: PasswordPolicy
  sessionTimeout: number
}

export interface PasswordPolicy {
  minLength: number
  requireUppercase: boolean
  requireLowercase: boolean
  requireNumbers: boolean
  requireSymbols: boolean
}

export interface NotificationPreferences {
  email: boolean
  push: boolean
  inApp: boolean
  frequency: 'immediate' | 'hourly' | 'daily' | 'weekly'
}

export interface Notification {
  id: string
  type: 'info' | 'success' | 'warning' | 'error'
  title: string
  message: string
  read: boolean
  createdAt: string
  expiresAt?: string
}

export interface ApiResponse<T = any> {
  data?: T
  error?: string
  message?: string
  timestamp: string
  requestId?: string
}

export interface PaginatedResponse<T> {
  items: T[]
  pagination: {
    page: number
    limit: number
    total: number
    totalPages: number
  }
}

export interface MicroFrontendConfig {
  name: string
  url: string
  scope: string
  module: string
  route: string
  port: number
  fallback: React.ComponentType
  preload: boolean
  featureFlag: string
  healthCheck: string
}

export interface FeatureFlags {
  USE_AUTH_MICRO_FRONTEND: boolean
  USE_TENANT_MICRO_FRONTEND: boolean
  USE_FILE_MICRO_FRONTEND: boolean
  USE_USER_MICRO_FRONTEND: boolean
  USE_WORKFLOW_MICRO_FRONTEND: boolean
  USE_DASHBOARD_MICRO_FRONTEND: boolean
  USE_SETTINGS_MICRO_FRONTEND: boolean
  GRADUAL_ROLLOUT_PERCENTAGE: number
  PERFORMANCE_MONITORING: boolean
  ANALYTICS_ENABLED: boolean
}

// Event types for cross-micro-frontend communication
export enum EventTypes {
  AUTH_STATE_CHANGED = 'auth.state.changed',
  TENANT_SWITCHED = 'tenant.switched',
  FILE_UPLOADED = 'file.uploaded',
  FILE_DELETED = 'file.deleted',
  USER_UPDATED = 'user.updated',
  WORKFLOW_COMPLETED = 'workflow.completed',
  WORKFLOW_FAILED = 'workflow.failed',
  NOTIFICATION_RECEIVED = 'notification.received',
  THEME_CHANGED = 'theme.changed',
  LANGUAGE_CHANGED = 'language.changed'
}

export interface EventPayload {
  [EventTypes.AUTH_STATE_CHANGED]: { user: User | null }
  [EventTypes.TENANT_SWITCHED]: { tenant: Tenant }
  [EventTypes.FILE_UPLOADED]: { fileId: string; fileName: string; size: number }
  [EventTypes.FILE_DELETED]: { fileId: string; fileName: string }
  [EventTypes.USER_UPDATED]: { user: User }
  [EventTypes.WORKFLOW_COMPLETED]: { workflowId: string; result: any }
  [EventTypes.WORKFLOW_FAILED]: { workflowId: string; error: string }
  [EventTypes.NOTIFICATION_RECEIVED]: { notification: Notification }
  [EventTypes.THEME_CHANGED]: { theme: 'light' | 'dark' | 'system' }
  [EventTypes.LANGUAGE_CHANGED]: { language: string }
}
EOF
}

# Function to create shared utilities
create_shared_utils() {
    local utils_dir="micro-frontends/shared/utils"

    cat > "$utils_dir/package.json" << 'EOF'
{
  "name": "@adx-core/shared-utils",
  "version": "1.0.0",
  "description": "ADX CORE Shared Utilities",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch",
    "test": "vitest"
  },
  "dependencies": {
    "date-fns": "^2.30.0",
    "crypto-js": "^4.2.0"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0",
    "@types/crypto-js": "^4.2.1"
  }
}
EOF

    cat > "$utils_dir/src/index.ts" << 'EOF'
export * from './api'
export * from './auth'
export * from './formatting'
export * from './validation'
export * from './storage'
export * from './utils'
EOF

    cat > "$utils_dir/src/api.ts" << 'EOF'
import type { ApiResponse } from '@adx-core/shared-types'

export class ApiClient {
  private baseUrl: string
  private defaultHeaders: Record<string, string>

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl
    this.defaultHeaders = {
      'Content-Type': 'application/json',
    }
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<ApiResponse<T>> {
    const token = localStorage.getItem('auth_token')
    const tenantId = localStorage.getItem('tenant_id')

    const headers = {
      ...this.defaultHeaders,
      ...options.headers,
    }

    if (token) {
      headers['Authorization'] = `Bearer ${token}`
    }

    if (tenantId) {
      headers['X-Tenant-ID'] = tenantId
    }

    const url = `${this.baseUrl}${endpoint}`

    try {
      const response = await fetch(url, {
        ...options,
        headers,
      })

      const data = await response.json()

      if (!response.ok) {
        throw new Error(data.message || 'Request failed')
      }

      return data
    } catch (error) {
      throw new Error(error instanceof Error ? error.message : 'Unknown error')
    }
  }

  async get<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, { method: 'GET' })
  }

  async post<T>(endpoint: string, data?: any): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, {
      method: 'POST',
      body: data ? JSON.stringify(data) : undefined,
    })
  }

  async put<T>(endpoint: string, data?: any): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, {
      method: 'PUT',
      body: data ? JSON.stringify(data) : undefined,
    })
  }

  async delete<T>(endpoint: string): Promise<ApiResponse<T>> {
    return this.request<T>(endpoint, { method: 'DELETE' })
  }
}
EOF

    cat > "$utils_dir/src/auth.ts" << 'EOF'
import CryptoJS from 'crypto-js'

export const hashCode = (str: string): number => {
  let hash = 0
  for (let i = 0; i < str.length; i++) {
    const char = str.charCodeAt(i)
    hash = ((hash << 5) - hash) + char
    hash = hash & hash // Convert to 32bit integer
  }
  return hash
}

export const encryptData = (data: string, secret: string): string => {
  return CryptoJS.AES.encrypt(data, secret).toString()
}

export const decryptData = (encryptedData: string, secret: string): string => {
  const bytes = CryptoJS.AES.decrypt(encryptedData, secret)
  return bytes.toString(CryptoJS.enc.Utf8)
}

export const generateRequestId = (): string => {
  return `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`
}

export const parseJWTToken = (token: string) => {
  try {
    const base64Url = token.split('.')[1]
    const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/')
    const jsonPayload = decodeURIComponent(
      atob(base64)
        .split('')
        .map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2))
        .join('')
    )
    return JSON.parse(jsonPayload)
  } catch (error) {
    return null
  }
}

export const isTokenExpired = (token: string): boolean => {
  const decoded = parseJWTToken(token)
  if (!decoded || !decoded.exp) return true

  const currentTime = Date.now() / 1000
  return decoded.exp < currentTime
}
EOF

    cat > "$utils_dir/src/formatting.ts" << 'EOF'
import { format, formatDistanceToNow, isValid } from 'date-fns'

export const formatDate = (date: string | Date, formatStr: string = 'MMM dd, yyyy'): string => {
  const dateObj = typeof date === 'string' ? new Date(date) : date
  return isValid(dateObj) ? format(dateObj, formatStr) : 'Invalid date'
}

export const formatRelativeTime = (date: string | Date): string => {
  const dateObj = typeof date === 'string' ? new Date(date) : date
  return isValid(dateObj) ? formatDistanceToNow(dateObj, { addSuffix: true }) : 'Invalid date'
}

export const formatFileSize = (bytes: number): string => {
  if (bytes === 0) return '0 Bytes'

  const k = 1024
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))

  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

export const formatCurrency = (amount: number, currency: string = 'USD'): string => {
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency,
  }).format(amount)
}

export const formatNumber = (num: number): string => {
  return new Intl.NumberFormat('en-US').format(num)
}

export const slugify = (text: string): string => {
  return text
    .toLowerCase()
    .replace(/[^\w ]+/g, '')
    .replace(/ +/g, '-')
}

export const truncateText = (text: string, maxLength: number): string => {
  if (text.length <= maxLength) return text
  return text.slice(0, maxLength) + '...'
}
EOF

    cat > "$utils_dir/src/validation.ts" << 'EOF'
export const isValidEmail = (email: string): boolean => {
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
  return emailRegex.test(email)
}

export const isValidPassword = (password: string): boolean => {
  // At least 8 characters, 1 uppercase, 1 lowercase, 1 number
  const passwordRegex = /^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)[a-zA-Z\d@$!%*?&]{8,}$/
  return passwordRegex.test(password)
}

export const isValidUrl = (url: string): boolean => {
  try {
    new URL(url)
    return true
  } catch {
    return false
  }
}

export const isValidUUID = (uuid: string): boolean => {
  const uuidRegex = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i
  return uuidRegex.test(uuid)
}

export const validateField = (value: any, rules: ValidationRule[]): string[] => {
  const errors: string[] = []

  for (const rule of rules) {
    if (rule.required && !value) {
      errors.push(rule.message || 'This field is required')
      continue
    }

    if (value && rule.validator && !rule.validator(value)) {
      errors.push(rule.message || 'Invalid value')
    }
  }

  return errors
}

export interface ValidationRule {
  required?: boolean
  validator?: (value: any) => boolean
  message?: string
}
EOF

    cat > "$utils_dir/src/storage.ts" << 'EOF'
export const storage = {
  get: <T>(key: string, defaultValue?: T): T | null => {
    try {
      const item = localStorage.getItem(key)
      return item ? JSON.parse(item) : defaultValue || null
    } catch {
      return defaultValue || null
    }
  },

  set: (key: string, value: any): void => {
    try {
      localStorage.setItem(key, JSON.stringify(value))
    } catch (error) {
      console.error('Error saving to localStorage:', error)
    }
  },

  remove: (key: string): void => {
    try {
      localStorage.removeItem(key)
    } catch (error) {
      console.error('Error removing from localStorage:', error)
    }
  },

  clear: (): void => {
    try {
      localStorage.clear()
    } catch (error) {
      console.error('Error clearing localStorage:', error)
    }
  }
}

export const sessionStorage = {
  get: <T>(key: string, defaultValue?: T): T | null => {
    try {
      const item = window.sessionStorage.getItem(key)
      return item ? JSON.parse(item) : defaultValue || null
    } catch {
      return defaultValue || null
    }
  },

  set: (key: string, value: any): void => {
    try {
      window.sessionStorage.setItem(key, JSON.stringify(value))
    } catch (error) {
      console.error('Error saving to sessionStorage:', error)
    }
  },

  remove: (key: string): void => {
    try {
      window.sessionStorage.removeItem(key)
    } catch (error) {
      console.error('Error removing from sessionStorage:', error)
    }
  },

  clear: (): void => {
    try {
      window.sessionStorage.clear()
    } catch (error) {
      console.error('Error clearing sessionStorage:', error)
    }
  }
}
EOF

    cat > "$utils_dir/src/utils.ts" << 'EOF'
export const debounce = <T extends (...args: any[]) => any>(
  func: T,
  wait: number
): (...args: Parameters<T>) => void => {
  let timeout: NodeJS.Timeout
  return (...args: Parameters<T>) => {
    clearTimeout(timeout)
    timeout = setTimeout(() => func(...args), wait)
  }
}

export const throttle = <T extends (...args: any[]) => any>(
  func: T,
  limit: number
): (...args: Parameters<T>) => void => {
  let inThrottle: boolean
  return (...args: Parameters<T>) => {
    if (!inThrottle) {
      func(...args)
      inThrottle = true
      setTimeout(() => inThrottle = false, limit)
    }
  }
}

export const sleep = (ms: number): Promise<void> => {
  return new Promise(resolve => setTimeout(resolve, ms))
}

export const retry = async <T>(
  fn: () => Promise<T>,
  maxAttempts: number = 3,
  delay: number = 1000
): Promise<T> => {
  let lastError: Error

  for (let attempt = 1; attempt <= maxAttempts; attempt++) {
    try {
      return await fn()
    } catch (error) {
      lastError = error instanceof Error ? error : new Error('Unknown error')

      if (attempt === maxAttempts) {
        throw lastError
      }

      await sleep(delay * attempt)
    }
  }

  throw lastError!
}

export const deepClone = <T>(obj: T): T => {
  return JSON.parse(JSON.stringify(obj))
}

export const mergeDeep = (target: any, ...sources: any[]): any => {
  if (!sources.length) return target
  const source = sources.shift()

  if (isObject(target) && isObject(source)) {
    for (const key in source) {
      if (isObject(source[key])) {
        if (!target[key]) Object.assign(target, { [key]: {} })
        mergeDeep(target[key], source[key])
      } else {
        Object.assign(target, { [key]: source[key] })
      }
    }
  }

  return mergeDeep(target, ...sources)
}

const isObject = (item: any): boolean => {
  return item && typeof item === 'object' && !Array.isArray(item)
}

export const generateId = (): string => {
  return Math.random().toString(36).substr(2, 9)
}

export const capitalizeFirst = (str: string): string => {
  return str.charAt(0).toUpperCase() + str.slice(1)
}

export const camelToKebab = (str: string): string => {
  return str.replace(/([a-z0-9]|(?=[A-Z]))([A-Z])/g, '$1-$2').toLowerCase()
}

export const kebabToCamel = (str: string): string => {
  return str.replace(/-([a-z])/g, (match, letter) => letter.toUpperCase())
}
EOF
}

# Function to create event bus
create_event_bus() {
    local event_dir="micro-frontends/shared/event-bus"

    cat > "$event_dir/package.json" << 'EOF'
{
  "name": "@adx-core/event-bus",
  "version": "1.0.0",
  "description": "ADX CORE Event Bus for Micro-Frontend Communication",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch",
    "test": "vitest"
  },
  "dependencies": {
    "@adx-core/shared-types": "workspace:*"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0"
  }
}
EOF

    cat > "$event_dir/src/index.ts" << 'EOF'
import type { EventTypes, EventPayload } from '@adx-core/shared-types'

export type EventHandler<T = any> = (payload: T) => void

export interface EventBus {
  emit<K extends EventTypes>(event: K, payload: EventPayload[K]): void
  on<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): () => void
  off<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void
  once<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void
  clear(): void
}

class EventBusImpl implements EventBus {
  private listeners: Map<EventTypes, Set<EventHandler>> = new Map()
  private isLoggingEnabled: boolean = process.env.NODE_ENV === 'development'

  emit<K extends EventTypes>(event: K, payload: EventPayload[K]): void {
    const handlers = this.listeners.get(event)

    if (this.isLoggingEnabled) {
      console.log(`[EventBus] Emitting ${event}:`, payload)
    }

    if (handlers) {
      handlers.forEach(handler => {
        try {
          handler(payload)
        } catch (error) {
          console.error(`[EventBus] Error in handler for ${event}:`, error)
        }
      })
    }

    // Send to monitoring service if available
    this.logEvent(event, payload)
  }

  on<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): () => void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set())
    }

    this.listeners.get(event)!.add(handler)

    if (this.isLoggingEnabled) {
      console.log(`[EventBus] Handler registered for ${event}`)
    }

    // Return unsubscribe function
    return () => this.off(event, handler)
  }

  off<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void {
    const handlers = this.listeners.get(event)
    if (handlers) {
      handlers.delete(handler)

      if (handlers.size === 0) {
        this.listeners.delete(event)
      }
    }

    if (this.isLoggingEnabled) {
      console.log(`[EventBus] Handler unregistered for ${event}`)
    }
  }

  once<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void {
    const onceHandler = (payload: EventPayload[K]) => {
      handler(payload)
      this.off(event, onceHandler)
    }

    this.on(event, onceHandler)
  }

  clear(): void {
    this.listeners.clear()

    if (this.isLoggingEnabled) {
      console.log('[EventBus] All handlers cleared')
    }
  }

  private logEvent(event: EventTypes, payload: any): void {
    // Only send to monitoring in production or when explicitly enabled
    if (process.env.NODE_ENV === 'production' || process.env.ENABLE_EVENT_MONITORING === 'true') {
      fetch('/api/monitoring/events', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          event,
          payload,
          timestamp: new Date().toISOString(),
          source: window.location.hostname,
          userAgent: navigator.userAgent,
        }),
      }).catch(error => {
        console.error('[EventBus] Failed to log event to monitoring:', error)
      })
    }
  }
}

// Create singleton instance
export const eventBus: EventBus = new EventBusImpl()

// React hook for using event bus
export const useEventBus = () => {
  return eventBus
}

// React hook for subscribing to events
export const useEventSubscription = <K extends EventTypes>(
  event: K,
  handler: EventHandler<EventPayload[K]>,
  deps: React.DependencyList = []
) => {
  React.useEffect(() => {
    const unsubscribe = eventBus.on(event, handler)
    return unsubscribe
  }, deps)
}
EOF
}

# Function to create global state management
create_global_state() {
    local state_dir="micro-frontends/shared/state"

    cat > "$state_dir/package.json" << 'EOF'
{
  "name": "@adx-core/global-state",
  "version": "1.0.0",
  "description": "ADX CORE Global State Management",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch"
  },
  "dependencies": {
    "zustand": "^4.4.7",
    "@adx-core/shared-types": "workspace:*",
    "@adx-core/event-bus": "workspace:*"
  },
  "devDependencies": {
    "typescript": "^5.2.2"
  }
}
EOF

    cat > "$state_dir/src/index.ts" << 'EOF'
import { create } from 'zustand'
import { subscribeWithSelector } from 'zustand/middleware'
import type { User, Tenant, Notification, FeatureFlags } from '@adx-core/shared-types'
import { eventBus } from '@adx-core/event-bus'
import { EventTypes } from '@adx-core/shared-types'

interface GlobalState {
  // Auth state
  user: User | null
  isAuthenticated: boolean

  // Tenant state
  tenant: Tenant | null

  // UI state
  theme: 'light' | 'dark' | 'system'
  sidebarOpen: boolean

  // Notifications
  notifications: Notification[]

  // Feature flags
  featureFlags: FeatureFlags

  // Loading states
  loading: {
    auth: boolean
    tenant: boolean
    global: boolean
  }

  // Error states
  errors: {
    auth: string | null
    tenant: string | null
    global: string | null
  }
}

interface GlobalActions {
  // Auth actions
  setUser: (user: User | null) => void
  setAuthenticated: (authenticated: boolean) => void

  // Tenant actions
  setTenant: (tenant: Tenant | null) => void

  // UI actions
  setTheme: (theme: 'light' | 'dark' | 'system') => void
  setSidebarOpen: (open: boolean) => void

  // Notification actions
  addNotification: (notification: Omit<Notification, 'id'>) => void
  removeNotification: (id: string) => void
  markNotificationRead: (id: string) => void
  clearNotifications: () => void

  // Feature flag actions
  setFeatureFlags: (flags: Partial<FeatureFlags>) => void

  // Loading actions
  setLoading: (key: keyof GlobalState['loading'], loading: boolean) => void

  // Error actions
  setError: (key: keyof GlobalState['errors'], error: string | null) => void
  clearErrors: () => void

  // Reset
  reset: () => void
}

const initialState: GlobalState = {
  user: null,
  isAuthenticated: false,
  tenant: null,
  theme: 'system',
  sidebarOpen: true,
  notifications: [],
  featureFlags: {
    USE_AUTH_MICRO_FRONTEND: false,
    USE_TENANT_MICRO_FRONTEND: false,
    USE_FILE_MICRO_FRONTEND: false,
    USE_USER_MICRO_FRONTEND: false,
    USE_WORKFLOW_MICRO_FRONTEND: false,
    USE_DASHBOARD_MICRO_FRONTEND: false,
    USE_SETTINGS_MICRO_FRONTEND: false,
    GRADUAL_ROLLOUT_PERCENTAGE: 0,
    PERFORMANCE_MONITORING: false,
    ANALYTICS_ENABLED: false,
  },
  loading: {
    auth: false,
    tenant: false,
    global: false,
  },
  errors: {
    auth: null,
    tenant: null,
    global: null,
  },
}

export const useGlobalState = create<GlobalState & GlobalActions>()(
  subscribeWithSelector((set, get) => ({
    ...initialState,

    // Auth actions
    setUser: (user) => {
      set({ user, isAuthenticated: !!user })
      eventBus.emit(EventTypes.AUTH_STATE_CHANGED, { user })
    },

    setAuthenticated: (isAuthenticated) => {
      set({ isAuthenticated })
    },

    // Tenant actions
    setTenant: (tenant) => {
      set({ tenant })
      if (tenant) {
        eventBus.emit(EventTypes.TENANT_SWITCHED, { tenant })
      }
    },

    // UI actions
    setTheme: (theme) => {
      set({ theme })
      eventBus.emit(EventTypes.THEME_CHANGED, { theme })

      // Apply theme to document
      document.documentElement.classList.remove('light', 'dark')
      if (theme !== 'system') {
        document.documentElement.classList.add(theme)
      } else {
        const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
        document.documentElement.classList.add(prefersDark ? 'dark' : 'light')
      }
    },

    setSidebarOpen: (sidebarOpen) => {
      set({ sidebarOpen })
    },

    // Notification actions
    addNotification: (notification) => {
      const newNotification: Notification = {
        ...notification,
        id: `notification-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
        read: false,
        createdAt: new Date().toISOString(),
      }

      set((state) => ({
        notifications: [newNotification, ...state.notifications],
      }))

      eventBus.emit(EventTypes.NOTIFICATION_RECEIVED, { notification: newNotification })
    },

    removeNotification: (id) => {
      set((state) => ({
        notifications: state.notifications.filter(n => n.id !== id),
      }))
    },

    markNotificationRead: (id) => {
      set((state) => ({
        notifications: state.notifications.map(n =>
          n.id === id ? { ...n, read: true } : n
        ),
      }))
    },

    clearNotifications: () => {
      set({ notifications: [] })
    },

    // Feature flag actions
    setFeatureFlags: (flags) => {
      set((state) => ({
        featureFlags: { ...state.featureFlags, ...flags },
      }))
    },

    // Loading actions
    setLoading: (key, loading) => {
      set((state) => ({
        loading: { ...state.loading, [key]: loading },
      }))
    },

    // Error actions
    setError: (key, error) => {
      set((state) => ({
        errors: { ...state.errors, [key]: error },
      }))
    },

    clearErrors: () => {
      set({ errors: initialState.errors })
    },

    // Reset
    reset: () => {
      set(initialState)
    },
  }))
)

// Selectors for common state
export const useAuth = () => useGlobalState((state) => ({
  user: state.user,
  isAuthenticated: state.isAuthenticated,
  loading: state.loading.auth,
  error: state.errors.auth,
}))

export const useTenant = () => useGlobalState((state) => ({
  tenant: state.tenant,
  loading: state.loading.tenant,
  error: state.errors.tenant,
}))

export const useTheme = () => useGlobalState((state) => ({
  theme: state.theme,
  setTheme: state.setTheme,
}))

export const useNotifications = () => useGlobalState((state) => ({
  notifications: state.notifications,
  addNotification: state.addNotification,
  removeNotification: state.removeNotification,
  markNotificationRead: state.markNotificationRead,
  clearNotifications: state.clearNotifications,
}))

export const useFeatureFlags = () => useGlobalState((state) => ({
  flags: state.featureFlags,
  setFeatureFlags: state.setFeatureFlags,
}))

// Subscribe to state changes for persistence
useGlobalState.subscribe(
  (state) => state.theme,
  (theme) => {
    localStorage.setItem('adx-theme', theme)
  }
)

useGlobalState.subscribe(
  (state) => state.sidebarOpen,
  (sidebarOpen) => {
    localStorage.setItem('adx-sidebar-open', JSON.stringify(sidebarOpen))
  }
)

// Initialize state from localStorage
const initializeFromStorage = () => {
  const savedTheme = localStorage.getItem('adx-theme') as 'light' | 'dark' | 'system' | null
  const savedSidebarOpen = localStorage.getItem('adx-sidebar-open')

  if (savedTheme) {
    useGlobalState.getState().setTheme(savedTheme)
  }

  if (savedSidebarOpen) {
    useGlobalState.getState().setSidebarOpen(JSON.parse(savedSidebarOpen))
  }
}

// Initialize on load
if (typeof window !== 'undefined') {
  initializeFromStorage()
}
EOF
}

# Function to create monitoring utilities
create_monitoring_utils() {
    local monitoring_dir="micro-frontends/shared/monitoring"

    cat > "$monitoring_dir/package.json" << 'EOF'
{
  "name": "@adx-core/monitoring",
  "version": "1.0.0",
  "description": "ADX CORE Monitoring and Performance Utilities",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch"
  },
  "dependencies": {
    "web-vitals": "^3.5.0"
  },
  "devDependencies": {
    "typescript": "^5.2.2"
  }
}
EOF

    cat > "$monitoring_dir/src/index.ts" << 'EOF'
export * from './performance'
export * from './errors'
export * from './analytics'
EOF

    cat > "$monitoring_dir/src/performance.ts" << 'EOF'
import { getCLS, getFID, getFCP, getLCP, getTTFB, type Metric } from 'web-vitals'

export interface PerformanceMetrics {
  cls: number
  fid: number
  fcp: number
  lcp: number
  ttfb: number
  loadTime: number
  domContentLoaded: number
}

export class PerformanceMonitor {
  private metrics: Partial<PerformanceMetrics> = {}
  private microFrontendName: string
  private startTime: number

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
    this.startTime = performance.now()
    this.initializeMetrics()
  }

  private initializeMetrics() {
    // Collect Core Web Vitals
    getCLS(this.onCLS.bind(this))
    getFID(this.onFID.bind(this))
    getFCP(this.onFCP.bind(this))
    getLCP(this.onLCP.bind(this))
    getTTFB(this.onTTFB.bind(this))

    // Custom metrics
    this.measureLoadTime()
    this.measureDOMContentLoaded()
  }

  private onCLS(metric: Metric) {
    this.metrics.cls = metric.value
    this.sendMetric('CLS', metric.value)
  }

  private onFID(metric: Metric) {
    this.metrics.fid = metric.value
    this.sendMetric('FID', metric.value)
  }

  private onFCP(metric: Metric) {
    this.metrics.fcp = metric.value
    this.sendMetric('FCP', metric.value)
  }

  private onLCP(metric: Metric) {
    this.metrics.lcp = metric.value
    this.sendMetric('LCP', metric.value)
  }

  private onTTFB(metric: Metric) {
    this.metrics.ttfb = metric.value
    this.sendMetric('TTFB', metric.value)
  }

  private measureLoadTime() {
    const loadTime = performance.now() - this.startTime
    this.metrics.loadTime = loadTime
    this.sendMetric('LOAD_TIME', loadTime)
  }

  private measureDOMContentLoaded() {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', () => {
        const domContentLoaded = performance.now() - this.startTime
        this.metrics.domContentLoaded = domContentLoaded
        this.sendMetric('DOM_CONTENT_LOADED', domContentLoaded)
      })
    } else {
      // DOM already loaded
      const domContentLoaded = performance.now() - this.startTime
      this.metrics.domContentLoaded = domContentLoaded
      this.sendMetric('DOM_CONTENT_LOADED', domContentLoaded)
    }
  }

  private sendMetric(name: string, value: number) {
    const metric = {
      name,
      value,
      microFrontend: this.microFrontendName,
      timestamp: Date.now(),
      url: window.location.href,
      userAgent: navigator.userAgent,
      connection: this.getConnectionInfo(),
    }

    // Send to monitoring endpoint
    fetch('/api/monitoring/metrics', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(metric),
    }).catch(console.error)

    // Log in development
    if (process.env.NODE_ENV === 'development') {
      console.log(`[Performance] ${this.microFrontendName} - ${name}:`, value)
    }
  }

  private getConnectionInfo() {
    const connection = (navigator as any).connection || (navigator as any).mozConnection || (navigator as any).webkitConnection

    if (connection) {
      return {
        effectiveType: connection.effectiveType,
        downlink: connection.downlink,
        rtt: connection.rtt,
      }
    }

    return null
  }

  public getMetrics(): Partial<PerformanceMetrics> {
    return { ...this.metrics }
  }

  public measureCustom(name: string, fn: () => void | Promise<void>) {
    const start = performance.now()

    const result = fn()

    if (result instanceof Promise) {
      return result.then(() => {
        const duration = performance.now() - start
        this.sendMetric(`CUSTOM_${name.toUpperCase()}`, duration)
      })
    } else {
      const duration = performance.now() - start
      this.sendMetric(`CUSTOM_${name.toUpperCase()}`, duration)
    }
  }
}

// React component for performance monitoring
export const PerformanceMonitorComponent: React.FC<{
  microFrontendName: string
  children: React.ReactNode
}> = ({ microFrontendName, children }) => {
  React.useEffect(() => {
    const monitor = new PerformanceMonitor(microFrontendName)

    return () => {
      // Cleanup if needed
    }
  }, [microFrontendName])

  return <>{children}</>
}
EOF

    cat > "$monitoring_dir/src/errors.ts" << 'EOF'
export interface ErrorInfo {
  message: string
  stack?: string
  componentStack?: string
  microFrontend: string
  timestamp: string
  url: string
  userAgent: string
  userId?: string
  tenantId?: string
}

export class ErrorTracker {
  private microFrontendName: string

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
    this.setupGlobalErrorHandlers()
  }

  private setupGlobalErrorHandlers() {
    // JavaScript errors
    window.addEventListener('error', (event) => {
      this.trackError({
        message: event.message,
        stack: event.error?.stack,
        url: event.filename,
        line: event.lineno,
        column: event.colno,
      })
    })

    // Promise rejections
    window.addEventListener('unhandledrejection', (event) => {
      this.trackError({
        message: `Unhandled Promise Rejection: ${event.reason}`,
        stack: event.reason?.stack,
      })
    })
  }

  public trackError(error: {
    message: string
    stack?: string
    componentStack?: string
    url?: string
    line?: number
    column?: number
    userId?: string
    tenantId?: string
  }) {
    const errorInfo: ErrorInfo = {
      message: error.message,
      stack: error.stack,
      componentStack: error.componentStack,
      microFrontend: this.microFrontendName,
      timestamp: new Date().toISOString(),
      url: error.url || window.location.href,
      userAgent: navigator.userAgent,
      userId: error.userId,
      tenantId: error.tenantId,
    }

    // Send to monitoring service
    this.sendError(errorInfo)

    // Log in development
    if (process.env.NODE_ENV === 'development') {
      console.error(`[Error] ${this.microFrontendName}:`, errorInfo)
    }
  }

  private sendError(errorInfo: ErrorInfo) {
    fetch('/api/monitoring/errors', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(errorInfo),
    }).catch((err) => {
      console.error('Failed to send error to monitoring service:', err)
    })
  }
}

// React Error Boundary
export class ErrorBoundary extends React.Component<
  { microFrontendName: string; fallback?: React.ComponentType; children: React.ReactNode },
  { hasError: boolean; error?: Error }
> {
  private errorTracker: ErrorTracker

  constructor(props: any) {
    super(props)
    this.state = { hasError: false }
    this.errorTracker = new ErrorTracker(props.microFrontendName)
  }

  static getDerivedStateFromError(error: Error) {
    return { hasError: true, error }
  }

  componentDidCatch(error: Error, errorInfo: React.ErrorInfo) {
    this.errorTracker.trackError({
      message: error.message,
      stack: error.stack,
      componentStack: errorInfo.componentStack,
    })
  }

  render() {
    if (this.state.hasError) {
      const Fallback = this.props.fallback || DefaultErrorFallback
      return <Fallback />
    }

    return this.props.children
  }
}

const DefaultErrorFallback: React.FC = () => (
  <div className="flex items-center justify-center min-h-screen bg-gray-50">
    <div className="text-center">
      <h1 className="text-2xl font-bold text-gray-900 mb-4">Something went wrong</h1>
      <p className="text-gray-600 mb-6">
        We're sorry, but something unexpected happened. Please try refreshing the page.
      </p>
      <button
        onClick={() => window.location.reload()}
        className="bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded-md"
      >
        Refresh Page
      </button>
    </div>
  </div>
)
EOF

    cat > "$monitoring_dir/src/analytics.ts" << 'EOF'
export interface AnalyticsEvent {
  name: string
  properties?: Record<string, any>
  userId?: string
  tenantId?: string
  microFrontend: string
  timestamp: string
  sessionId: string
}

export class Analytics {
  private microFrontendName: string
  private sessionId: string
  private userId?: string
  private tenantId?: string

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
    this.sessionId = this.generateSessionId()
  }

  public setUser(userId: string, tenantId?: string) {
    this.userId = userId
    this.tenantId = tenantId
  }

  public track(eventName: string, properties?: Record<string, any>) {
    const event: AnalyticsEvent = {
      name: eventName,
      properties,
      userId: this.userId,
      tenantId: this.tenantId,
      microFrontend: this.microFrontendName,
      timestamp: new Date().toISOString(),
      sessionId: this.sessionId,
    }

    this.sendEvent(event)

    if (process.env.NODE_ENV === 'development') {
      console.log(`[Analytics] ${this.microFrontendName} - ${eventName}:`, properties)
    }
  }

  public page(pageName: string, properties?: Record<string, any>) {
    this.track('page_view', {
      page: pageName,
      url: window.location.href,
      referrer: document.referrer,
      ...properties,
    })
  }

  public identify(userId: string, traits?: Record<string, any>) {
    this.userId = userId
    this.track('identify', { userId, ...traits })
  }

  private sendEvent(event: AnalyticsEvent) {
    fetch('/api/analytics/events', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(event),
    }).catch(console.error)
  }

  private generateSessionId(): string {
    let sessionId = sessionStorage.getItem('adx-session-id')

    if (!sessionId) {
      sessionId = `session-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`
      sessionStorage.setItem('adx-session-id', sessionId)
    }

    return sessionId
  }
}

// React hook for analytics
export const useAnalytics = (microFrontendName: string) => {
  const analytics = React.useMemo(() => new Analytics(microFrontendName), [microFrontendName])

  return analytics
}

// Higher-order component for automatic page tracking
export const withAnalytics = <P extends object>(
  Component: React.ComponentType<P>,
  microFrontendName: string
) => {
  return (props: P) => {
    const analytics = useAnalytics(microFrontendName)

    React.useEffect(() => {
      analytics.page(Component.displayName || Component.name || 'Unknown')
    }, [analytics])

    return <Component {...props} />
  }
}
EOF
}

# Function to create shell application
create_shell_application() {
    print_step "Creating shell application..."

    if [ ! -d "micro-frontends/shell" ]; then
        ./scripts/create-micro-frontend.sh shell $SHELL_PORT react
    else
        print_warning "Shell application already exists, skipping creation"
    fi

    # Enhance shell application with advanced features
    enhance_shell_application

    print_success "Shell application created and enhanced"
}

# Function to enhance shell application
enhance_shell_application() {
    local shell_dir="micro-frontends/shell"

    # Update shell package.json with all dependencies
    cat > "$shell_dir/package.json" << EOF
{
  "name": "@adx-core/shell",
  "version": "1.0.0",
  "description": "ADX CORE Shell Application - Module Federation Host",
  "type": "module",
  "scripts": {
    "dev": "vite --port $SHELL_PORT",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "test": "vitest",
    "test:ui": "vitest --ui",
    "test:e2e": "playwright test",
    "lint": "eslint . --ext ts,tsx --report-unused-disable-directives --max-warnings 0",
    "type-check": "tsc --noEmit",
    "analyze": "npx vite-bundle-analyzer dist"
  },
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.1",
    "@tanstack/react-query": "^5.8.4",
    "react-i18next": "^13.5.0",
    "@headlessui/react": "^1.7.17",
    "framer-motion": "^10.16.5",
    "lucide-react": "^0.294.0",
    "tailwindcss": "^3.3.6",
    "@adx-core/design-system": "workspace:*",
    "@adx-core/shared-types": "workspace:*",
    "@adx-core/shared-utils": "workspace:*",
    "@adx-core/event-bus": "workspace:*",
    "@adx-core/global-state": "workspace:*",
    "@adx-core/monitoring": "workspace:*"
  },
  "devDependencies": {
    "@originjs/vite-plugin-federation": "^1.3.5",
    "@types/react": "^18.2.37",
    "@types/react-dom": "^18.2.15",
    "@typescript-eslint/eslint-plugin": "^6.10.0",
    "@typescript-eslint/parser": "^6.10.0",
    "@vitejs/plugin-react": "^4.1.1",
    "@vitest/ui": "^0.34.6",
    "@playwright/test": "^1.40.0",
    "eslint": "^8.53.0",
    "eslint-plugin-react-hooks": "^4.6.0",
    "eslint-plugin-react-refresh": "^0.4.4",
    "typescript": "^5.2.2",
    "vite": "^5.0.0",
    "vitest": "^0.34.6",
    "autoprefixer": "^10.4.16",
    "postcss": "^8.4.31",
    "vite-bundle-analyzer": "^0.7.0"
  }
}
EOF

    # Create advanced shell App component
    cat > "$shell_dir/src/App.tsx" << 'EOF'
import React, { Suspense } from 'react'
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ErrorBoundary } from '@adx-core/monitoring'
import { PerformanceMonitorComponent } from '@adx-core/monitoring'

import { Layout } from './components/Layout'
import { MicroFrontendRouter } from './components/MicroFrontendRouter'
import { FeatureFlagProvider } from './providers/FeatureFlagProvider'
import { GlobalStateProvider } from './providers/GlobalStateProvider'
import { LoadingSpinner } from './components/LoadingSpinner'
import { useAuth } from '@adx-core/global-state'

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5 * 60 * 1000, // 5 minutes
      retry: 2,
      refetchOnWindowFocus: false,
    },
  },
})

const App: React.FC = () => {
  return (
    <ErrorBoundary microFrontendName="shell">
      <PerformanceMonitorComponent microFrontendName="shell">
        <QueryClientProvider client={queryClient}>
          <FeatureFlagProvider>
            <GlobalStateProvider>
              <BrowserRouter>
                <AppContent />
              </BrowserRouter>
            </GlobalStateProvider>
          </FeatureFlagProvider>
        </QueryClientProvider>
      </PerformanceMonitorComponent>
    </ErrorBoundary>
