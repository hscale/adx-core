#!/bin/bash

# ADX CORE - Setup Remaining Migration Components
# Usage: ./scripts/setup-remaining-migration.sh [component_type]
# Example: ./scripts/setup-remaining-migration.sh all
# Example: ./scripts/setup-remaining-migration.sh shared
# Example: ./scripts/setup-remaining-migration.sh micro-frontends
# Example: ./scripts/setup-remaining-migration.sh bff-services

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Symbols
CHECK="✅"
CROSS="❌"
WARN="⚠️"
INFO="ℹ️"
PROGRESS="🔄"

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

print_success() {
    echo -e "${PURPLE}[SUCCESS]${NC} $1"
}

print_step() {
    echo -e "${CYAN}[STEP]${NC} $1"
}

# Configuration
SHARED_PACKAGES=(
    "shared-types"
    "shared-utils"
    "event-bus"
    "global-state"
    "monitoring"
)

MISSING_MICRO_FRONTENDS=(
    "shell:3000:react"
    "file:3003:react"
    "user:3004:react"
    "workflow:3005:react"
    "dashboard:3006:react"
    "settings:3007:react"
)

MISSING_BFF_SERVICES=(
    "tenant-bff:4002:nodejs"
    "file-bff:4003:rust"
    "user-bff:4004:rust"
    "workflow-bff:4005:rust"
    "dashboard-bff:4006:nodejs"
    "settings-bff:4007:nodejs"
)

# Check if running from project root
if [ ! -f "package.json" ] || [ ! -d "frontend" ]; then
    print_error "This script must be run from the ADX CORE project root directory"
    exit 1
fi

# Function to create shared package structure
create_shared_package() {
    local package_name=$1
    local package_dir="micro-frontends/shared/$package_name"

    print_step "Creating shared package: @adx-core/$package_name"

    if [ -d "$package_dir" ]; then
        print_warning "Package already exists: $package_dir"
        return 0
    fi

    mkdir -p "$package_dir/src"

    # Create package.json
    cat > "$package_dir/package.json" << EOF
{
  "name": "@adx-core/$package_name",
  "version": "1.0.0",
  "description": "ADX CORE Shared $package_name Package",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch",
    "test": "vitest"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0"
  }
}
EOF

    # Create TypeScript config
    cat > "$package_dir/tsconfig.json" << EOF
{
  "compilerOptions": {
    "target": "ES2020",
    "module": "ESNext",
    "moduleResolution": "Node",
    "declaration": true,
    "outDir": "./dist",
    "rootDir": "./src",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true
  },
  "include": ["src/**/*"],
  "exclude": ["node_modules", "dist"]
}
EOF

    # Create basic index file based on package type
    case $package_name in
        "shared-types")
            create_shared_types_content "$package_dir"
            ;;
        "shared-utils")
            create_shared_utils_content "$package_dir"
            ;;
        "event-bus")
            create_event_bus_content "$package_dir"
            ;;
        "global-state")
            create_global_state_content "$package_dir"
            ;;
        "monitoring")
            create_monitoring_content "$package_dir"
            ;;
        *)
            cat > "$package_dir/src/index.ts" << EOF
// ADX CORE $package_name Package
export * from './$package_name'
EOF
            cat > "$package_dir/src/$package_name.ts" << EOF
// TODO: Implement $package_name functionality
export const ${package_name//-/_}Version = '1.0.0'
EOF
            ;;
    esac

    # Create README
    cat > "$package_dir/README.md" << EOF
# @adx-core/$package_name

ADX CORE shared $package_name package for micro-frontend architecture.

## Installation

\`\`\`bash
npm install @adx-core/$package_name
\`\`\`

## Usage

\`\`\`typescript
import { /* exports */ } from '@adx-core/$package_name'
\`\`\`

## Development

\`\`\`bash
# Build the package
npm run build

# Watch for changes
npm run dev

# Run tests
npm run test
\`\`\`
EOF

    print_success "Created shared package: @adx-core/$package_name"
}

# Function to create shared types content
create_shared_types_content() {
    local package_dir=$1

    cat > "$package_dir/src/index.ts" << 'EOF'
// ADX CORE Shared Types
export * from './user'
export * from './tenant'
export * from './common'
export * from './events'
EOF

    cat > "$package_dir/src/user.ts" << 'EOF'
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

export interface UserPreferences {
  theme: 'light' | 'dark' | 'system'
  language: string
  timezone: string
  notifications: NotificationPreferences
}

export interface NotificationPreferences {
  email: boolean
  push: boolean
  inApp: boolean
  frequency: 'immediate' | 'hourly' | 'daily' | 'weekly'
}
EOF

    cat > "$package_dir/src/tenant.ts" << 'EOF'
export interface Tenant {
  id: string
  name: string
  domain: string
  settings: TenantSettings
  createdAt: string
  updatedAt: string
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
EOF

    cat > "$package_dir/src/common.ts" << 'EOF'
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

export interface Notification {
  id: string
  type: 'info' | 'success' | 'warning' | 'error'
  title: string
  message: string
  read: boolean
  createdAt: string
  expiresAt?: string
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
EOF

    cat > "$package_dir/src/events.ts" << 'EOF'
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
  [EventTypes.AUTH_STATE_CHANGED]: { user: import('./user').User | null }
  [EventTypes.TENANT_SWITCHED]: { tenant: import('./tenant').Tenant }
  [EventTypes.FILE_UPLOADED]: { fileId: string; fileName: string; size: number }
  [EventTypes.FILE_DELETED]: { fileId: string; fileName: string }
  [EventTypes.USER_UPDATED]: { user: import('./user').User }
  [EventTypes.WORKFLOW_COMPLETED]: { workflowId: string; result: any }
  [EventTypes.WORKFLOW_FAILED]: { workflowId: string; error: string }
  [EventTypes.NOTIFICATION_RECEIVED]: { notification: import('./common').Notification }
  [EventTypes.THEME_CHANGED]: { theme: 'light' | 'dark' | 'system' }
  [EventTypes.LANGUAGE_CHANGED]: { language: string }
}
EOF
}

# Function to create shared utils content
create_shared_utils_content() {
    local package_dir=$1

    cat > "$package_dir/package.json" << 'EOF'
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
    "date-fns": "^2.30.0"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0"
  }
}
EOF

    cat > "$package_dir/src/index.ts" << 'EOF'
export * from './api'
export * from './formatting'
export * from './validation'
export * from './storage'
export * from './utils'
EOF

    cat > "$package_dir/src/api.ts" << 'EOF'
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
  ): Promise<T> {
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
    const response = await fetch(url, { ...options, headers })

    if (!response.ok) {
      throw new Error(`Request failed: ${response.statusText}`)
    }

    return response.json()
  }

  async get<T>(endpoint: string): Promise<T> {
    return this.request<T>(endpoint, { method: 'GET' })
  }

  async post<T>(endpoint: string, data?: any): Promise<T> {
    return this.request<T>(endpoint, {
      method: 'POST',
      body: data ? JSON.stringify(data) : undefined,
    })
  }

  async put<T>(endpoint: string, data?: any): Promise<T> {
    return this.request<T>(endpoint, {
      method: 'PUT',
      body: data ? JSON.stringify(data) : undefined,
    })
  }

  async delete<T>(endpoint: string): Promise<T> {
    return this.request<T>(endpoint, { method: 'DELETE' })
  }
}
EOF

    cat > "$package_dir/src/formatting.ts" << 'EOF'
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

export const truncateText = (text: string, maxLength: number): string => {
  if (text.length <= maxLength) return text
  return text.slice(0, maxLength) + '...'
}
EOF

    cat > "$package_dir/src/validation.ts" << 'EOF'
export const isValidEmail = (email: string): boolean => {
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
  return emailRegex.test(email)
}

export const isValidPassword = (password: string): boolean => {
  const passwordRegex = /^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)[a-zA-Z\d@$!%*?&]{8,}$/
  return passwordRegex.test(password)
}

export const isValidUUID = (uuid: string): boolean => {
  const uuidRegex = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i
  return uuidRegex.test(uuid)
}
EOF

    cat > "$package_dir/src/storage.ts" << 'EOF'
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
EOF

    cat > "$package_dir/src/utils.ts" << 'EOF'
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

export const sleep = (ms: number): Promise<void> => {
  return new Promise(resolve => setTimeout(resolve, ms))
}

export const generateId = (): string => {
  return Math.random().toString(36).substr(2, 9)
}

export const capitalizeFirst = (str: string): string => {
  return str.charAt(0).toUpperCase() + str.slice(1)
}
EOF
}

# Function to create event bus content
create_event_bus_content() {
    local package_dir=$1

    cat > "$package_dir/package.json" << 'EOF'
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

    cat > "$package_dir/src/index.ts" << 'EOF'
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

  emit<K extends EventTypes>(event: K, payload: EventPayload[K]): void {
    const handlers = this.listeners.get(event)

    if (handlers) {
      handlers.forEach(handler => {
        try {
          handler(payload)
        } catch (error) {
          console.error(`[EventBus] Error in handler for ${event}:`, error)
        }
      })
    }
  }

  on<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): () => void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set())
    }

    this.listeners.get(event)!.add(handler)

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
  }
}

export const eventBus: EventBus = new EventBusImpl()
EOF
}

# Function to create global state content
create_global_state_content() {
    local package_dir=$1

    cat > "$package_dir/package.json" << 'EOF'
{
  "name": "@adx-core/global-state",
  "version": "1.0.0",
  "description": "ADX CORE Global State Management",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch",
    "test": "vitest"
  },
  "dependencies": {
    "zustand": "^4.4.7",
    "@adx-core/shared-types": "workspace:*",
    "@adx-core/event-bus": "workspace:*"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0",
    "@types/react": "^18.2.37"
  },
  "peerDependencies": {
    "react": "^18.2.0"
  }
}
EOF

    cat > "$package_dir/src/index.ts" << 'EOF'
import { create } from 'zustand'
import { subscribeWithSelector } from 'zustand/middleware'
import type { User, Tenant, Notification, FeatureFlags } from '@adx-core/shared-types'
import { eventBus } from '@adx-core/event-bus'
import { EventTypes } from '@adx-core/shared-types'

interface GlobalState {
  user: User | null
  isAuthenticated: boolean
  tenant: Tenant | null
  theme: 'light' | 'dark' | 'system'
  notifications: Notification[]
  featureFlags: FeatureFlags
  loading: {
    auth: boolean
    tenant: boolean
  }
  errors: {
    auth: string | null
    tenant: string | null
  }
}

interface GlobalActions {
  setUser: (user: User | null) => void
  setTenant: (tenant: Tenant | null) => void
  setTheme: (theme: 'light' | 'dark' | 'system') => void
  addNotification: (notification: Omit<Notification, 'id'>) => void
  removeNotification: (id: string) => void
  setFeatureFlags: (flags: Partial<FeatureFlags>) => void
  setLoading: (key: keyof GlobalState['loading'], loading: boolean) => void
  setError: (key: keyof GlobalState['errors'], error: string | null) => void
  reset: () => void
}

const initialState: GlobalState = {
  user: null,
  isAuthenticated: false,
  tenant: null,
  theme: 'system',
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
  },
  errors: {
    auth: null,
    tenant: null,
  },
}

export const useGlobalState = create<GlobalState & GlobalActions>()(
  subscribeWithSelector((set, get) => ({
    ...initialState,

    setUser: (user) => {
      set({ user, isAuthenticated: !!user })
      eventBus.emit(EventTypes.AUTH_STATE_CHANGED, { user })
    },

    setTenant: (tenant) => {
      set({ tenant })
      if (tenant) {
        eventBus.emit(EventTypes.TENANT_SWITCHED, { tenant })
      }
    },

    setTheme: (theme) => {
      set({ theme })
      eventBus.emit(EventTypes.THEME_CHANGED, { theme })
    },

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

    setFeatureFlags: (flags) => {
      set((state) => ({
        featureFlags: { ...state.featureFlags, ...flags },
      }))
    },

    setLoading: (key, loading) => {
      set((state) => ({
        loading: { ...state.loading, [key]: loading },
      }))
    },

    setError: (key, error) => {
      set((state) => ({
        errors: { ...state.errors, [key]: error },
      }))
    },

    reset: () => {
      set(initialState)
    },
  }))
)

// Selectors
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
}))

export const useFeatureFlags = () => useGlobalState((state) => ({
  flags: state.featureFlags,
  setFeatureFlags: state.setFeatureFlags,
}))
EOF
}

# Function to create monitoring content
create_monitoring_content() {
    local package_dir=$1

    cat > "$package_dir/package.json" << 'EOF'
{
  "name": "@adx-core/monitoring",
  "version": "1.0.0",
  "description": "ADX CORE Monitoring and Performance Utilities",
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "scripts": {
    "build": "tsc",
    "dev": "tsc --watch",
    "test": "vitest"
  },
  "dependencies": {
    "web-vitals": "^3.5.0"
  },
  "devDependencies": {
    "typescript": "^5.2.2",
    "vitest": "^1.0.0",
    "@types/react": "^18.2.37"
  },
  "peerDependencies": {
    "react": "^18.2.0"
  }
}
EOF

    cat > "$package_dir/src/index.ts" << 'EOF'
export * from './performance'
export * from './errors'
EOF

    cat > "$package_dir/src/performance.ts" << 'EOF'
import { getCLS, getFID, getFCP, getLCP, getTTFB, type Metric } from 'web-vitals'

export class PerformanceMonitor {
  private microFrontendName: string
  private startTime: number

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
    this.startTime = performance.now()
    this.initializeMetrics()
  }

  private initializeMetrics() {
    getCLS(this.onMetric.bind(this, 'CLS'))
    getFID(this.onMetric.bind(this, 'FID'))
    getFCP(this.onMetric.bind(this, 'FCP'))
    getLCP(this.onMetric.bind(this, 'LCP'))
    getTTFB(this.onMetric.bind(this, 'TTFB'))
  }

  private onMetric(name: string, metric: Metric) {
    this.sendMetric(name, metric.value)
  }

  private sendMetric(name: string, value: number) {
    const metric = {
      name,
      value,
      microFrontend: this.microFrontendName,
      timestamp: Date.now(),
      url: window.location.href,
    }

    fetch('/api/monitoring/metrics', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(metric),
    }).catch(console.error)

    if (process.env.NODE_ENV === 'development') {
      console.log(`[Performance] ${this.microFrontendName} - ${name}:`, value)
    }
  }
}
EOF

    cat > "$package_dir/src/errors.ts" << 'EOF'
import * as React from 'react'

export interface ErrorInfo {
  message: string
  stack?: string
  componentStack?: string
  microFrontend: string
  timestamp: string
  url: string
}

export class ErrorTracker {
  private microFrontendName: string

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
  }

  public trackError(error: {
    message: string
    stack?: string
    componentStack?: string
  }) {
    const errorInfo: ErrorInfo = {
      message: error.message,
      stack: error.stack,
      componentStack: error.componentStack,
      microFrontend: this.microFrontendName,
      timestamp: new Date().toISOString(),
      url: window.location.href,
    }

    this.sendError(errorInfo)

    if (process.env.NODE_ENV === 'development') {
      console.error(`[Error] ${this.microFrontendName}:`, errorInfo)
    }
  }

  private sendError(errorInfo: ErrorInfo) {
    fetch('/api/monitoring/errors', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(errorInfo),
    }).catch(console.error)
  }
}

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
      return React.createElement(Fallback)
    }

    return this.props.children
  }
}

const DefaultErrorFallback: React.FC = () => {
  return React.createElement('div',
    { className: 'flex items-center justify-center min-h-screen bg-gray-50' },
    React.createElement('div',
      { className: 'text-center' },
      React.createElement('h1',
        { className: 'text-2xl font-bold text-gray-900 mb-4' },
        'Something went wrong'
      ),
      React.createElement('p',
        { className: 'text-gray-600 mb-6' },
        'We\'re sorry, but something unexpected happened. Please try refreshing the page.'
      ),
      React.createElement('button',
        {
          onClick: () => window.location.reload(),
          className: 'bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded-md'
        },
        'Refresh Page'
      )
    )
  )
}
EOF
}

# Function to setup shared packages
setup_shared_packages() {
    print_step "Setting up shared packages..."

    # Create shared directory if it doesn't exist
    mkdir -p micro-frontends/shared

    for package in "${SHARED_PACKAGES[@]}"; do
        create_shared_package "$package"
    done

    print_success "All shared packages created"
}

# Function to setup remaining micro-frontends
setup_micro_frontends() {
    print_step "Setting up remaining micro-frontends..."

    for mf_config in "${MISSING_MICRO_FRONTENDS[@]}"; do
        IFS=':' read -r name port framework <<< "$mf_config"

        if [ ! -d "micro-frontends/$name-micro-app" ]; then
            print_step "Creating $name micro-frontend..."
            if [ -f "scripts/create-micro-frontend.sh" ]; then
                ./scripts/create-micro-frontend.sh "$name" "$port" "$framework"
            else
                print_error "create-micro-frontend.sh script not found"
            fi
        else
            print_warning "$name micro-frontend already exists"
        fi
    done

    print_success "All micro-frontends created"
}

# Function to setup remaining BFF services
setup_bff_services() {
    print_step "Setting up remaining BFF services..."

    for bff_config in "${MISSING_BFF_SERVICES[@]}"; do
        IFS=':' read -r name port language <<< "$bff_config"

        if [ ! -d "bff-services/$name" ]; then
            print_step "Creating $name BFF service..."
            if [ -f "scripts/create-bff-service.sh" ]; then
                ./scripts/create-bff-service.sh "${name%-bff}" "$language" "$port"
            else
                print_error "create-bff-service.sh script not found"
            fi
        else
            print_warning "$name BFF service already exists"
        fi
    done

    print_success "All BFF services created"
}

# Function to setup monitoring directory
setup_monitoring() {
    print_step "Setting up monitoring infrastructure..."

    mkdir -p monitoring/{dashboards,alerts,logs}

    # Create basic monitoring config
    cat > "monitoring/README.md" << EOF
# ADX CORE Monitoring

This directory contains monitoring and observability configurations for the micro-frontend architecture.

## Structure

- \`dashboards/\` - Monitoring dashboard configurations
- \`alerts/\` - Alert rules and configurations
- \`logs/\` - Log collection and analysis configs

## Components

- Performance monitoring for each micro-frontend
- Error tracking and alerting
- Business metrics and analytics
- Infrastructure monitoring

## Getting Started

1. Install monitoring dependencies in each micro-frontend
2. Configure monitoring endpoints in BFF services
3. Set up dashboards for visualization
4. Configure alerts for critical issues

## Endpoints

- \`/api/monitoring/metrics\` - Performance metrics
- \`/api/monitoring/errors\` - Error tracking
- \`/api/monitoring/health\` - Health checks
EOF

    print_success "Monitoring infrastructure created"
}

# Function to create workspace package.json
setup_workspace() {
    print_step "Setting up workspace configuration..."

    # Update root package.json with workspace configuration
    if [ -f "package.json" ]; then
        # Check if workspaces already configured
        if ! grep -q "workspaces" package.json; then
            print_step "Adding workspace configuration to package.json..."

            # Create a backup
            cp package.json package.json.backup

            # Add workspaces configuration
            cat package.json | jq '. + {
              "workspaces": [
                "micro-frontends/shell",
                "micro-frontends/*-micro-app",
                "micro-frontends/shared/*",
                "bff-services/*-bff"
              ]
            }' > package.json.tmp && mv package.json.tmp package.json

            print_success "Workspace configuration added"
        else
            print_warning "Workspace already configured"
        fi
    fi
}

# Main function
main() {
    local component_type=${1:-"all"}

    print_step "Setting up remaining migration components: $component_type"
    echo

    case $component_type in
        "shared"|"packages")
            setup_shared_packages
            ;;
        "micro-frontends"|"microfrontends")
            setup_micro_frontends
            ;;
        "bff"|"bff-services")
            setup_bff_services
            ;;
        "monitoring")
            setup_monitoring
            ;;
        "workspace")
            setup_workspace
            ;;
        "all")
            setup_shared_packages
            setup_micro_frontends
            setup_bff_services
            setup_monitoring
            setup_workspace
            ;;
        *)
            print_error "Unknown component type: $component_type"
            echo
            echo "Usage: $0 [component_type]"
            echo "  all              - Setup everything (default)"
            echo "  shared           - Setup shared packages only"
            echo "  micro-frontends  - Setup micro-frontends only"
            echo "  bff-services     - Setup BFF services only"
            echo "  monitoring       - Setup monitoring only"
            echo "  workspace        - Setup workspace config only"
            exit 1
            ;;
    esac

    echo
    print_success "Migration setup complete for: $component_type"
    echo
    print_step "Next steps:"
    echo "1. Run: npm install (to install workspace dependencies)"
    echo "2. Run: ./scripts/migration-status.sh (to check status)"
    echo "3. Run: ./scripts/dev-start-frontend.sh (to start development)"
    echo
}

# Run main function
main "$@"
