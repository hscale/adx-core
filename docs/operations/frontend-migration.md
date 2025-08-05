# Frontend Microservices Migration Guide

This guide provides a comprehensive strategy for migrating from the monolithic frontend to the microservices architecture incrementally, safely, and with advanced automation.

## Overview

The migration strategy follows these principles:
- **Incremental**: Migrate one domain at a time with feature flags
- **Safe**: Maintain backward compatibility during transition
- **Testable**: Each step can be validated independently with automated testing
- **Reversible**: Easy rollback with gradual traffic switching
- **Automated**: Scripted creation, deployment, and monitoring
- **Observable**: Real-time monitoring and performance tracking

## Current State Analysis

### Existing Frontend Structure
```
frontend/src/
├── pages/
│   ├── auth/           # → auth-micro-app (Port 3001)
│   ├── tenants/        # → tenant-micro-app (Port 3002)
│   ├── files/          # → file-micro-app (Port 3003)
│   ├── users/          # → user-micro-app (Port 3004)
│   ├── workflows/      # → workflow-micro-app (Port 3005)
│   ├── dashboard/      # → dashboard-micro-app (Port 3006)
│   ├── profile/        # → user-micro-app (Port 3004)
│   └── settings/       # → settings-micro-app (Port 3007)
├── components/         # → shared design system
├── contexts/           # → distributed across micro-frontends
├── hooks/              # → shared hooks + domain-specific
├── services/           # → BFF services
└── types/              # → shared types + domain-specific
```

### Target Micro-Frontend Architecture
```
micro-frontends/
├── shell/              # Host application (Port 3000)
├── auth-micro-app/     # Authentication (Port 3001)
├── tenant-micro-app/   # Tenant management (Port 3002)
├── file-micro-app/     # File management (Port 3003)
├── user-micro-app/     # User/Profile management (Port 3004)
├── workflow-micro-app/ # Workflow management (Port 3005)
├── dashboard-micro-app/# Dashboard & Analytics (Port 3006)
├── settings-micro-app/ # Settings & Configuration (Port 3007)
└── shared/            # Design system & utilities
```

## Migration Phases

### Phase 0: Pre-Migration Setup (Week 1)

#### 0.1 Automated Analysis and Planning
```bash
# Create migration analysis tool
./scripts/create-migration-analyzer.sh

# Analyze current codebase
npm run analyze:migration

# Generate migration plan
npm run generate:migration-plan
```

#### 0.2 Enhanced Development Scripts
```bash
# Create comprehensive development scripts
./scripts/setup-migration-tools.sh

# Available scripts after setup:
# - create-micro-frontend.sh (enhanced)
# - create-bff-service.sh (new)
# - migrate-components.sh (new)
# - setup-feature-flags.sh (new)
# - deploy-micro-frontend.sh (new)
# - rollback-micro-frontend.sh (new)
```

#### 0.3 Infrastructure Preparation
```bash
# Setup monitoring and observability
./scripts/setup-monitoring.sh

# Configure feature flag system
./scripts/setup-feature-flags.sh

# Setup automated testing pipeline
./scripts/setup-testing-pipeline.sh
```

### Phase 1: Shell Application & Infrastructure (Week 2)

#### 1.1 Enhanced Shell Application
```typescript
// micro-frontends/shell/src/config/microFrontends.ts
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

export const microFrontends: MicroFrontendConfig[] = [
  {
    name: 'auth',
    url: 'http://localhost:3001/assets/remoteEntry.js',
    scope: 'authMicroApp',
    module: './App',
    route: '/auth',
    port: 3001,
    fallback: LegacyAuthFallback,
    preload: true,
    featureFlag: 'USE_AUTH_MICRO_FRONTEND',
    healthCheck: '/health'
  },
  // ... other micro-frontends
]
```

#### 1.2 Advanced Module Federation Setup
```typescript
// micro-frontends/shell/vite.config.ts
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { federation } from '@originjs/vite-plugin-federation'

export default defineConfig({
  plugins: [
    react(),
    federation({
      name: 'shell',
      remotes: {
        // Dynamic remotes based on feature flags
        authMicroApp: {
          external: `Promise.resolve('${process.env.AUTH_MICRO_URL || 'http://localhost:3001/assets/remoteEntry.js'}')`,
          externalType: 'promise',
        },
        tenantMicroApp: {
          external: `Promise.resolve('${process.env.TENANT_MICRO_URL || 'http://localhost:3002/assets/remoteEntry.js'}')`,
          externalType: 'promise',
        },
        // ... other remotes
      },
      shared: {
        react: { singleton: true, requiredVersion: '^18.2.0' },
        'react-dom': { singleton: true },
        'react-router-dom': { singleton: true },
        '@tanstack/react-query': { singleton: true },
        'zustand': { singleton: true },
        '@adx-core/design-system': { singleton: true },
        '@adx-core/shared-types': { singleton: true },
        '@adx-core/event-bus': { singleton: true },
      },
    }),
  ],
  
  build: {
    target: 'esnext',
    minify: true,
    cssCodeSplit: false,
    rollupOptions: {
      external: ['@tauri-apps/api'],
    },
  },
})
```

#### 1.3 Feature Flag System
```typescript
// micro-frontends/shared/feature-flags/src/FeatureFlagProvider.tsx
export interface FeatureFlags {
  USE_AUTH_MICRO_FRONTEND: boolean
  USE_TENANT_MICRO_FRONTEND: boolean
  USE_FILE_MICRO_FRONTEND: boolean
  GRADUAL_ROLLOUT_PERCENTAGE: number
  PERFORMANCE_MONITORING: boolean
}

export const FeatureFlagProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [flags, setFlags] = useState<FeatureFlags>(() => loadFeatureFlags())
  
  // Real-time feature flag updates
  useEffect(() => {
    const eventSource = new EventSource('/api/feature-flags/stream')
    eventSource.onmessage = (event) => {
      const updatedFlags = JSON.parse(event.data)
      setFlags(updatedFlags)
    }
    
    return () => eventSource.close()
  }, [])
  
  return (
    <FeatureFlagContext.Provider value={{ flags, setFlags }}>
      {children}
    </FeatureFlagContext.Provider>
  )
}
```

#### 1.4 Advanced Error Boundary and Fallbacks
```typescript
// micro-frontends/shell/src/components/MicroFrontendErrorBoundary.tsx
export class MicroFrontendErrorBoundary extends React.Component<Props, State> {
  constructor(props: Props) {
    super(props)
    this.state = { hasError: false, error: null, errorInfo: null }
  }

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error, errorInfo: null }
  }

  componentDidCatch(error: Error, errorInfo: React.ErrorInfo) {
    // Log to monitoring service
    this.logErrorToService(error, errorInfo, this.props.microFrontendName)
    
    // Trigger automatic fallback
    this.props.onError?.(error, this.props.microFrontendName)
    
    this.setState({ errorInfo })
  }

  private logErrorToService = (error: Error, errorInfo: React.ErrorInfo, microFrontend: string) => {
    fetch('/api/monitoring/errors', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        error: error.message,
        stack: error.stack,
        componentStack: errorInfo.componentStack,
        microFrontend,
        timestamp: new Date().toISOString(),
        userAgent: navigator.userAgent,
        url: window.location.href,
      }),
    })
  }

  render() {
    if (this.state.hasError) {
      return this.props.fallback || <DefaultErrorFallback />
    }

    return this.props.children
  }
}
```

### Phase 2: Auth Micro-Frontend (Week 3-4)

#### 2.1 Automated Migration Script
```bash
# Enhanced migration script
./scripts/migrate-auth-micro-frontend.sh

# This script will:
# 1. Create auth micro-frontend structure
# 2. Migrate components with dependency analysis
# 3. Create Auth BFF service
# 4. Setup feature flags
# 5. Configure routing
# 6. Setup monitoring
# 7. Create automated tests
```

#### 2.2 Component Migration Strategy
```typescript
// scripts/migrate-components.ts
interface MigrationPlan {
  sourceFiles: string[]
  targetDirectory: string
  dependencies: string[]
  tests: string[]
  types: string[]
}

const authMigrationPlan: MigrationPlan = {
  sourceFiles: [
    'frontend/src/pages/auth/LoginPage.tsx',
    'frontend/src/pages/auth/RegisterPage.tsx',
    'frontend/src/pages/auth/ForgotPasswordPage.tsx',
    'frontend/src/contexts/AuthContext.tsx',
    'frontend/src/hooks/useAuth.ts',
    'frontend/src/services/auth.ts',
  ],
  targetDirectory: 'micro-frontends/auth-micro-app/src',
  dependencies: [
    '@adx-core/design-system',
    '@tanstack/react-query',
    'react-hook-form',
    'zod',
  ],
  tests: [
    'frontend/src/pages/auth/__tests__/',
    'frontend/src/hooks/__tests__/useAuth.test.ts',
  ],
  types: [
    'frontend/src/types/auth.ts',
    'frontend/src/types/user.ts',
  ],
}
```

#### 2.3 Auth BFF Service with Advanced Features
```typescript
// bff-services/auth-bff/src/server.ts
import express from 'express'
import { createProxyMiddleware } from 'http-proxy-middleware'
import { authMiddleware } from './middleware/auth'
import { rateLimitMiddleware } from './middleware/rateLimit'
import { cachingMiddleware } from './middleware/caching'
import { monitoringMiddleware } from './middleware/monitoring'

const app = express()

// Middleware stack
app.use(monitoringMiddleware)
app.use(rateLimitMiddleware)
app.use(authMiddleware)

// Health check
app.get('/health', (req, res) => {
  res.json({ 
    status: 'healthy', 
    timestamp: new Date().toISOString(),
    version: process.env.npm_package_version,
    uptime: process.uptime(),
  })
})

// Proxy to auth service with caching
app.use('/api/auth', 
  cachingMiddleware({ ttl: 300 }), // 5 minutes cache
  createProxyMiddleware({
    target: 'http://localhost:8081',
    changeOrigin: true,
    pathRewrite: { '^/api/auth': '' },
    onError: (err, req, res) => {
      console.error('Auth proxy error:', err)
      res.status(503).json({ error: 'Auth service unavailable' })
    },
  })
)

// Aggregated endpoints for micro-frontend
app.get('/api/user-profile', async (req, res) => {
  try {
    // Aggregate data from multiple services
    const [userProfile, permissions, preferences] = await Promise.all([
      fetch(`http://localhost:8082/users/${req.user.id}`),
      fetch(`http://localhost:8081/permissions/${req.user.id}`),
      fetch(`http://localhost:8082/preferences/${req.user.id}`),
    ])

    res.json({
      profile: await userProfile.json(),
      permissions: await permissions.json(),
      preferences: await preferences.json(),
    })
  } catch (error) {
    res.status(500).json({ error: 'Failed to fetch user profile' })
  }
})

app.listen(4001, () => {
  console.log('Auth BFF running on port 4001')
})
```

#### 2.4 Gradual Rollout with A/B Testing
```typescript
// micro-frontends/shell/src/components/AuthRouter.tsx
export const AuthRouter: React.FC = () => {
  const { flags } = useFeatureFlags()
  const userId = useAuth().user?.id
  
  // Gradual rollout based on user ID hash
  const useNewAuth = useMemo(() => {
    if (!flags.USE_AUTH_MICRO_FRONTEND) return false
    
    // Gradual rollout percentage
    const rolloutPercentage = flags.GRADUAL_ROLLOUT_PERCENTAGE || 0
    if (rolloutPercentage === 100) return true
    if (rolloutPercentage === 0) return false
    
    // Hash user ID to determine rollout group
    const hash = userId ? hashCode(userId) : Math.random()
    return (Math.abs(hash) % 100) < rolloutPercentage
  }, [flags, userId])

  return (
    <Route path="/auth/*" element={
      <MicroFrontendErrorBoundary
        microFrontendName="auth"
        fallback={<LegacyAuthRouter />}
      >
        <Suspense fallback={<AuthLoadingSpinner />}>
          {useNewAuth ? <AuthMicroApp /> : <LegacyAuthRouter />}
        </Suspense>
      </MicroFrontendErrorBoundary>
    } />
  )
}
```

### Phase 3-7: Remaining Micro-Frontends (Weeks 5-14)

#### 3.1 Automated Sequential Migration
```bash
# Create remaining micro-frontends in parallel
./scripts/create-remaining-micro-frontends.sh

# This creates:
# - file-micro-app (Port 3003) with Rust BFF (Port 4003)
# - user-micro-app (Port 3004) with Rust BFF (Port 4004)
# - tenant-micro-app (Port 3002) with Node.js BFF (Port 4002)
# - workflow-micro-app (Port 3005) with Rust BFF (Port 4005)
# - dashboard-micro-app (Port 3006) with Node.js BFF (Port 4006)
# - settings-micro-app (Port 3007) with Node.js BFF (Port 4007)
```

#### 3.2 Cross-Micro-Frontend Communication
```typescript
// micro-frontends/shared/event-bus/src/EventBus.ts
export enum EventTypes {
  AUTH_STATE_CHANGED = 'auth.state.changed',
  TENANT_SWITCHED = 'tenant.switched',
  FILE_UPLOADED = 'file.uploaded',
  USER_UPDATED = 'user.updated',
  WORKFLOW_COMPLETED = 'workflow.completed',
}

export interface EventBus {
  emit<T>(event: EventTypes, payload: T): void
  on<T>(event: EventTypes, handler: (payload: T) => void): () => void
  off(event: EventTypes, handler: Function): void
}

class EventBusImpl implements EventBus {
  private listeners: Map<EventTypes, Set<Function>> = new Map()

  emit<T>(event: EventTypes, payload: T): void {
    const handlers = this.listeners.get(event)
    if (handlers) {
      handlers.forEach(handler => {
        try {
          handler(payload)
        } catch (error) {
          console.error(`Error in event handler for ${event}:`, error)
        }
      })
    }
    
    // Also emit to monitoring
    this.logEvent(event, payload)
  }

  on<T>(event: EventTypes, handler: (payload: T) => void): () => void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set())
    }
    
    this.listeners.get(event)!.add(handler)
    
    // Return unsubscribe function
    return () => this.off(event, handler)
  }

  off(event: EventTypes, handler: Function): void {
    const handlers = this.listeners.get(event)
    if (handlers) {
      handlers.delete(handler)
    }
  }

  private logEvent(event: EventTypes, payload: any): void {
    if (process.env.NODE_ENV === 'development') {
      console.log(`[EventBus] ${event}:`, payload)
    }
    
    // Send to monitoring service
    fetch('/api/monitoring/events', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        event,
        payload,
        timestamp: new Date().toISOString(),
        source: window.location.hostname,
      }),
    }).catch(console.error)
  }
}

export const eventBus = new EventBusImpl()
```

#### 3.3 Advanced State Management
```typescript
// micro-frontends/shared/state/src/GlobalStateProvider.tsx
interface GlobalState {
  user: User | null
  tenant: Tenant | null
  theme: Theme
  notifications: Notification[]
  preferences: UserPreferences
}

export const useGlobalState = create<GlobalState>((set, get) => ({
  user: null,
  tenant: null,
  theme: 'light',
  notifications: [],
  preferences: {},

  // Actions
  setUser: (user: User | null) => {
    set({ user })
    eventBus.emit(EventTypes.AUTH_STATE_CHANGED, { user })
  },

  setTenant: (tenant: Tenant | null) => {
    set({ tenant })
    eventBus.emit(EventTypes.TENANT_SWITCHED, { tenant })
    
    // Update all micro-frontends
    window.postMessage({
      type: 'TENANT_CHANGED',
      payload: { tenant }
    }, '*')
  },

  addNotification: (notification: Notification) => {
    set(state => ({
      notifications: [...state.notifications, notification]
    }))
  },

  removeNotification: (id: string) => {
    set(state => ({
      notifications: state.notifications.filter(n => n.id !== id)
    }))
  },
}))
```

## Advanced Migration Features

### 1. Automated Component Migration
```bash
# scripts/migrate-components.sh
#!/bin/bash

DOMAIN=$1
SOURCE_DIR="frontend/src"
TARGET_DIR="micro-frontends/${DOMAIN}-micro-app/src"

# Analyze dependencies
echo "Analyzing dependencies for $DOMAIN..."
npx dependency-cruiser --output-type json $SOURCE_DIR > /tmp/deps.json

# Extract domain-specific files
echo "Extracting domain-specific files..."
find $SOURCE_DIR -name "*${DOMAIN}*" -type f > /tmp/files.txt

# Copy files with dependency resolution
while read -r file; do
  relative_path=${file#$SOURCE_DIR/}
  target_path="$TARGET_DIR/$relative_path"
  
  mkdir -p "$(dirname "$target_path")"
  cp "$file" "$target_path"
  
  # Update imports
  sed -i "s|@/|@/|g" "$target_path"
  sed -i "s|../../|../|g" "$target_path"
done < /tmp/files.txt

echo "Migration complete for $DOMAIN"
```

### 2. Performance Monitoring
```typescript
// micro-frontends/shared/monitoring/src/PerformanceMonitor.tsx
export const PerformanceMonitor: React.FC<{ microFrontendName: string }> = ({ 
  microFrontendName, 
  children 
}) => {
  useEffect(() => {
    // Monitor Core Web Vitals
    import('web-vitals').then(({ getCLS, getFID, getFCP, getLCP, getTTFB }) => {
      getCLS(metric => sendMetric('CLS', metric.value, microFrontendName))
      getFID(metric => sendMetric('FID', metric.value, microFrontendName))
      getFCP(metric => sendMetric('FCP', metric.value, microFrontendName))
      getLCP(metric => sendMetric('LCP', metric.value, microFrontendName))
      getTTFB(metric => sendMetric('TTFB', metric.value, microFrontendName))
    })

    // Monitor bundle loading times
    const startTime = performance.now()
    
    return () => {
      const loadTime = performance.now() - startTime
      sendMetric('LOAD_TIME', loadTime, microFrontendName)
    }
  }, [microFrontendName])

  return <>{children}</>
}

const sendMetric = (name: string, value: number, microFrontend: string) => {
  fetch('/api/monitoring/metrics', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      name,
      value,
      microFrontend,
      timestamp: Date.now(),
      url: window.location.href,
    }),
  }).catch(console.error)
}
```

### 3. Automated Testing Pipeline
```typescript
// tests/integration/micro-frontend.test.ts
import { test, expect } from '@playwright/test'

test.describe('Micro-Frontend Integration', () => {
  test('should load auth micro-frontend correctly', async ({ page }) => {
    await page.goto('http://localhost:3000')
    
    // Test micro-frontend loading
    await page.click('[data-testid="auth-link"]')
    await expect(page).toHaveURL(/.*\/auth/)
    
    // Test micro-frontend functionality
    await page.fill('[data-testid="email-input"]', 'test@example.com')
    await page.fill('[data-testid="password-input"]', 'password123')
    await page.click('[data-testid="login-button"]')
    
    // Verify cross-micro-frontend communication
    await expect(page.locator('[data-testid="user-menu"]')).toBeVisible()
  })

  test('should fallback gracefully on micro-frontend error', async ({ page }) => {
    // Simulate micro-frontend failure
    await page.route('**/3001/assets/remoteEntry.js', route => {
      route.abort()
    })
    
    await page.goto('http://localhost:3000/auth')
    
    // Should show fallback UI
    await expect(page.locator('[data-testid="legacy-auth"]')).toBeVisible()
  })

  test('should handle feature flag changes', async ({ page }) => {
    await page.goto('http://localhost:3000')
    
    // Disable auth micro-frontend via feature flag
    await page.evaluate(() => {
      localStorage.setItem('feature-flags', JSON.stringify({
        USE_AUTH_MICRO_FRONTEND: false
      }))
    })
    
    await page.reload()
    await page.click('[data-testid="auth-link"]')
    
    // Should use legacy auth
    await expect(page.locator('[data-testid="legacy-auth"]')).toBeVisible()
  })
})
```

### 4. Deployment Automation
```bash
# scripts/deploy-micro-frontend.sh
#!/bin/bash

MICRO_FRONTEND=$1
ENVIRONMENT=${2:-staging}
VERSION=$(date +%Y%m%d-%H%M%S)

echo "Deploying $MICRO_FRONTEND to $ENVIRONMENT..."

# Build micro-frontend
cd "micro-frontends/$MICRO_FRONTEND"
npm run build

# Create deployment package
tar -czf "../$MICRO_FRONTEND-$VERSION.tar.gz" dist/

# Deploy with blue-green strategy
kubectl apply -f - <<EOF
apiVersion: apps/v1
kind: Deployment
metadata:
  name: $MICRO_FRONTEND-$VERSION
  namespace: adx-$ENVIRONMENT
spec:
  replicas: 2
  selector:
    matchLabels:
      app: $MICRO_FRONTEND
      version: $VERSION
  template:
    metadata:
      labels:
        app: $MICRO_FRONTEND
        version: $VERSION
    spec:
      containers:
      - name: $MICRO_FRONTEND
        image: adx-core/$MICRO_FRONTEND:$VERSION
        ports:
        - containerPort: 80
        env:
        - name: NODE_ENV
          value: $ENVIRONMENT
        readinessProbe:
          httpGet:
            path: /health
            port: 80
          initialDelaySeconds: 10
          periodSeconds: 5
EOF

# Wait for deployment
kubectl rollout status deployment/$MICRO_FRONTEND-$VERSION -n adx-$ENVIRONMENT

# Update service to point to new version
kubectl patch service $MICRO_FRONTEND -n adx-$ENVIRONMENT -p '{"spec":{"selector":{"version":"'$VERSION'"}}}'

echo "Deployment complete: $MICRO_FRONTEND:$VERSION"
```

## Migration Checklist

### Pre-Migration
- [ ] Analyze current frontend structure
- [ ] Identify domain boundaries
- [ ] Setup monitoring infrastructure
- [ ] Create feature flag system
- [ ] Setup automated testing pipeline
- [ ] Train team on micro-frontend concepts

### For Each Micro-Frontend
- [ ] Run automated migration script
- [ ] Review generated code structure
- [ ] Create corresponding BFF service
- [ ] Setup domain-specific monitoring
- [ ] Write integration tests
- [ ] Configure feature flags
- [ ] Deploy to staging environment
- [ ] Run performance tests
- [ ] Gradual rollout (10% → 50% → 100%)
- [ ] Monitor metrics and errors
- [ ] Full production deployment

### Post-Migration
- [ ] Remove legacy components
- [ ] Clean up unused dependencies
- [ ] Optimize bundle sizes
- [ ] Update documentation
- [ ] Setup production monitoring
- [ ] Performance optimization
- [ ] Team training on new architecture

## Monitoring and Observability

### Key Metrics
```typescript
interface MetricsDashboard {
  microFrontends: {
    [name: string]: {
      loadTime: number
      errorRate: number
      bundleSize: number
      activeUsers: number
      deploymentFrequency: number
    }
  }
  performance: {
    coreWebVitals: CoreWebVitals
    networkRequests: NetworkMetrics
    memoryUsage: MemoryMetrics
  }
  business: {
    conversionRate: number
    userSatisfaction: number
    featureAdoption: number
  }
}
```

### Alerting Rules
```yaml
# monitoring/alerts.yml
alerts:
  - name: MicroFrontendLoadTimeHigh
    condition: avg(load_time) > 3000ms
    severity: warning
    actions:
      - slack: "#frontend-team"
      - email: "frontend-team@adx.com"

  - name: MicroFrontendErrorRateHigh
    condition: error_rate > 5%
    severity: critical
    actions:
      - pagerduty: "frontend-oncall"
      - auto_rollback: true

  - name: BundleSizeIncreased
    condition: bundle_size > previous_deploy * 1.2
    severity: warning
    actions:
      - github_comment: true
      - block_deployment: true
```

## Rollback Strategies

### 1. Immediate Rollback (Feature Flags)
```typescript
// Emergency rollback via feature flags
const emergencyRollback = async (microFrontend: string) => {
  await fetch('/api/feature-flags/emergency-disable', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      flag: `USE_${microFrontend.toUpperCase()}_MICRO_FRONTEND`,
      reason: 'Emergency rollback',
      timestamp: new Date().toISOString(),
    }),
  })
}
```

### 2. Gradual Rollback
```bash
# scripts/gradual-rollback.sh
#!/bin/bash

MICRO_FRONTEND=$1
STEPS=(100 75 50 25 10 0)

for percentage in "${STEPS[@]}"; do
  echo "Rolling back $MICRO_FRONTEND to $percentage%..."
  
  curl -X POST /api/feature-flags/update \
    -H "Content-Type: application/json" \
    -d "{\"flag\":\"GRADUAL_ROLLOUT_PERCENTAGE\",\"value\":$percentage}"
  
  # Wait and monitor
  sleep 300
  
  # Check error rates
  error_rate=$(curl -s /api/monitoring/error-rate/$MICRO_FRONTEND | jq '.rate')
  if (( $(echo "$error_rate > 2" | bc -l) )); then
    echo "Error rate still high, continuing rollback..."
  else
    echo "Error rate normalized, stopping rollback at $percentage%"
    break
  fi
done
```

### 3. Complete Infrastructure Rollback
```bash
# scripts/complete-rollback.sh
#!/bin/bash

echo "Performing complete rollback to legacy frontend..."

# 1. Disable all micro-frontends
kubectl scale deployment shell --replicas=0 -n adx-production

# 2. Enable legacy frontend
kubectl scale deployment legacy-frontend --replicas=3 -n adx-production

# 3. Update load balancer
kubectl patch service frontend-service -n adx-production \
  -p '{"spec":{"selector":{"app":"legacy-frontend"}}}'

# 4. Notify team
curl -X POST "$SLACK_WEBHOOK" \
  -H 'Content-Type: application/json' \
  -d '{"text":"🚨 Complete rollback to legacy frontend initiated"}'

echo "Rollback complete. Legacy frontend is now serving traffic."
```

## Performance Optimization

### Bundle Optimization
```typescript
// micro-frontends/shared/webpack-optimizer/src/optimizer.ts
export const optimizeBundle = (config: any) => {
  return {
    ...config,
    optimization: {
      splitChunks: {
        chunks: 'all',
        cacheGroups: {
          vendor: {
            test: /[\\/]node_modules[\\/]/,
            name: 'vendors',
            chunks: 'all',
          },
          shared: {
            test: /[\\/]shared[\\/]/,
            name: 'shared',
            chunks: 'all',
            minChunks: 2,
          },
        },
      },
      usedExports: true,
      sideEffects: false,
    },
    resolve: {
      alias: {
        // Tree-shake unused design system components
        '@adx-core/design-system': path.resolve(__dirname, '../design-system/src/index.ts'),
      },
    },
  }
}
```

### Preloading Strategy
```typescript
// micro-frontends/shell/src/preloader/MicroFrontendPreloader.tsx
export const MicroFrontendPreloader: React.FC = () => {
  const { user } = useAuth()
  
  useEffect(() => {
    if (user) {
      // Preload likely micro-frontends based on user behavior
      const userRoles = user.roles
      const preloadTargets = []
      
      if (userRoles.includes('admin')) {
        preloadTargets.push('user', 'tenant', 'settings')
      }
      
      if (userRoles.includes('content-manager')) {
        preloadTargets.push('file', 'workflow')
      }
      
      preloadTargets.forEach(target => {
        const link = document.createElement('link')
        link.rel = 'preload'
        link.as = 'script'
        link.href = `http://localhost:300${getMicroFrontendPort(target)}/assets/remoteEntry.js`
        document.head.appendChild(link)
      })
    }
  }, [user])
  
  return null
}
```

## Team Development Workflow

### 1. Development Environment
```bash
# scripts/dev-environment.sh
#!/bin/bash

echo "Setting up micro-frontend development environment..."

# Start infrastructure
docker-compose -f adx-core/infrastructure/docker/docker-compose.dev.yml up -d

# Start shell application
cd micro-frontends/shell && npm run dev &

# Start micro-frontends based on team assignment
if [[ "$TEAM" == "auth" ]]; then
  cd micro-frontends/auth-micro-app && npm run dev &
  cd bff-services/auth-bff && npm run dev &
fi

if [[ "$TEAM" == "files" ]]; then
  cd micro-frontends/file-micro-app && npm run dev &
  cd bff-services/file-bff && cargo run &
fi

# Start monitoring
cd monitoring && npm run dev &

echo "Development environment ready!"
echo "Shell: http://localhost:3000"
echo "Monitoring: http://localhost:9000"
```

### 2. Testing Strategy
```typescript
// tests/helpers/micro-frontend-testing.ts
export const createMicroFrontendTest = (name: string) => {
  return {
    async setup() {
      // Start micro-frontend in test mode
      this.process = spawn('npm', ['run', 'dev'], {
        cwd: `micro-frontends/${name}-micro-app`,
        env: { ...process.env, NODE_ENV: 'test' }
      })
      
      // Wait for startup
      await waitForPort(this.getPort())
    },
    
    async teardown() {
      this.process?.kill()
    },
    
    getPort() {
      return portMapping[name]
    },
    
    async health() {
      const response = await fetch(`http://localhost:${this.getPort()}/health`)
      return response.ok
    }
  }
}
```

## Success Metrics and KPIs

### Technical KPIs
- **Deployment Frequency**: Target 5+ deployments per week per team
- **Lead Time**: < 2 hours from commit to production
- **Bundle Size**: < 500KB per micro-frontend
- **Load Time**: < 2 seconds initial load, < 500ms subsequent
- **Error Rate**: < 1% in production
- **Availability**: 99.9% uptime

### Business KPIs
- **Developer Velocity**: 30% increase in feature delivery
- **Team Autonomy**: Independent deployments for each domain
- **User Experience**: No degradation in user satisfaction scores
- **Maintenance Cost**: 25% reduction in maintenance overhead

### Migration KPIs
- **Migration Velocity**: 1 micro-frontend per 2 weeks
- **Rollback Rate**: < 5% of deployments
- **Team Productivity**: Maintained during migration
- **Technical Debt**: Reduced by 40% post-migration

## Conclusion

This enhanced migration guide provides a comprehensive, automated, and observable approach to migrating from a monolithic frontend to a microservices architecture. The strategy emphasizes safety, automation, and continuous monitoring to ensure a successful migration with minimal risk and maximum team productivity.

Key benefits of this approach:
- **Reduced Risk**: Feature flags and gradual rollouts
- **Improved Observability**: Real-time monitoring and alerting
- **Team Autonomy**: Independent development and deployment
- **Automated Operations**: Scripted deployment and rollback
- **Performance Optimization**: Advanced bundling and loading strategies
- **Future-Proof Architecture**: Scalable and maintainable structure

The migration can be executed incrementally, allowing teams to learn and adapt the process as they progress through each micro-frontend domain.