#!/bin/bash

# ADX CORE - BFF Service Creation Script
# Usage: ./scripts/create-bff-service.sh <name> <language> <port>
# Example: ./scripts/create-bff-service.sh auth nodejs 4001
# Example: ./scripts/create-bff-service.sh file rust 4003

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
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



# Function to capitalize first letter
capitalize() {
    echo "$(tr '[:lower:]' '[:upper:]' <<< ${1:0:1})${1:1}"
}

print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

# Check arguments
if [ $# -lt 3 ]; then
    print_error "Usage: $0 <name> <language> <port>"
    print_error "Languages: nodejs, rust"
    print_error "Example: $0 auth nodejs 4001"
    print_error "Example: $0 file rust 4003"
    exit 1
fi

NAME=$1
LANGUAGE=$2
PORT=$3
BFF_DIR="bff-services/${NAME}-bff"

# Validate language
if [[ "$LANGUAGE" != "nodejs" && "$LANGUAGE" != "rust" ]]; then
    print_error "Language must be 'nodejs' or 'rust'"
    exit 1
fi

print_status "Creating BFF service: $NAME ($LANGUAGE) on port $PORT"

# Check if directory already exists
if [ -d "$BFF_DIR" ]; then
    print_error "Directory $BFF_DIR already exists"
    exit 1
fi

# Create directory structure
print_status "Creating directory structure..."
mkdir -p "$BFF_DIR"

if [ "$LANGUAGE" == "nodejs" ]; then
    create_nodejs_bff
else
    create_rust_bff
fi

print_status "BFF service '$NAME' created successfully!"
print_status "Location: $BFF_DIR"
print_status "Language: $LANGUAGE"
print_status "Port: $PORT"
print_status ""
print_status "Next steps:"
print_status "1. cd $BFF_DIR"
if [ "$LANGUAGE" == "nodejs" ]; then
    print_status "2. npm install"
    print_status "3. npm run dev"
else
    print_status "2. cargo run"
fi
print_status "4. Open http://localhost:$PORT/health"

# Function to create Node.js BFF
create_nodejs_bff() {
    print_info "Creating Node.js BFF service..."

    mkdir -p "$BFF_DIR/src"/{routes,services,middleware,types,utils}
    mkdir -p "$BFF_DIR"/{tests,docs}

    # Create package.json
    cat > "$BFF_DIR/package.json" << EOF
{
  "name": "@adx-core/${NAME}-bff",
  "version": "1.0.0",
  "description": "ADX CORE ${NAME^} Backend for Frontend Service",
  "main": "dist/server.js",
  "type": "module",
  "scripts": {
    "dev": "tsx watch src/server.ts",
    "build": "tsc",
    "start": "node dist/server.js",
    "test": "vitest",
    "test:watch": "vitest --watch",
    "test:coverage": "vitest --coverage",
    "lint": "eslint src --ext .ts",
    "lint:fix": "eslint src --ext .ts --fix",
    "type-check": "tsc --noEmit",
    "docker:build": "docker build -t adx-core/${NAME}-bff .",
    "docker:run": "docker run -p ${PORT}:${PORT} adx-core/${NAME}-bff"
  },
  "dependencies": {
    "express": "^4.18.2",
    "cors": "^2.8.5",
    "helmet": "^7.1.0",
    "compression": "^1.7.4",
    "express-rate-limit": "^7.1.5",
    "express-validator": "^7.0.1",
    "http-proxy-middleware": "^2.0.6",
    "axios": "^1.6.2",
    "jsonwebtoken": "^9.0.2",
    "cookie-parser": "^1.4.6",
    "morgan": "^1.10.0",
    "winston": "^3.11.0",
    "dotenv": "^16.3.1",
    "zod": "^3.22.4",
    "redis": "^4.6.11",
    "uuid": "^9.0.1",
    "prometheus-client": "^1.1.0",
    "opentelemetry-instrumentation-express": "^0.33.0"
  },
  "devDependencies": {
    "@types/express": "^4.17.21",
    "@types/cors": "^2.8.17",
    "@types/compression": "^1.7.5",
    "@types/cookie-parser": "^1.4.6",
    "@types/morgan": "^1.9.9",
    "@types/jsonwebtoken": "^9.0.5",
    "@types/uuid": "^9.0.7",
    "@typescript-eslint/eslint-plugin": "^6.13.1",
    "@typescript-eslint/parser": "^6.13.1",
    "eslint": "^8.54.0",
    "typescript": "^5.3.2",
    "tsx": "^4.6.0",
    "vitest": "^1.0.0",
    "supertest": "^6.3.3",
    "@types/supertest": "^2.0.16",
    "@vitest/coverage-v8": "^1.0.0"
  },
  "engines": {
    "node": ">=18.0.0"
  },
  "keywords": [
    "bff",
    "${NAME}",
    "microservices",
    "express",
    "typescript",
    "adx-core"
  ],
  "author": "ADX Core Team",
  "license": "MIT"
}
EOF

    # Create TypeScript config
    cat > "$BFF_DIR/tsconfig.json" << EOF
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "Node",
    "allowSyntheticDefaultImports": true,
    "esModuleInterop": true,
    "allowImportingTsExtensions": false,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": false,
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "declaration": true,
    "outDir": "./dist",
    "rootDir": "./src",
    "baseUrl": ".",
    "paths": {
      "@/*": ["./src/*"],
      "@/types/*": ["./src/types/*"],
      "@/services/*": ["./src/services/*"],
      "@/middleware/*": ["./src/middleware/*"],
      "@/utils/*": ["./src/utils/*"]
    }
  },
  "include": ["src/**/*"],
  "exclude": ["node_modules", "dist", "tests"]
}
EOF

    # Create main server file
    cat > "$BFF_DIR/src/server.ts" << EOF
import express from 'express'
import cors from 'cors'
import helmet from 'helmet'
import compression from 'compression'
import morgan from 'morgan'
import cookieParser from 'cookie-parser'
import { createProxyMiddleware } from 'http-proxy-middleware'
import dotenv from 'dotenv'

import { authMiddleware } from './middleware/auth.js'
import { rateLimitMiddleware } from './middleware/rateLimit.js'
import { cachingMiddleware } from './middleware/caching.js'
import { monitoringMiddleware } from './middleware/monitoring.js'
import { errorHandler } from './middleware/errorHandler.js'
import { logger } from './utils/logger.js'
import { ${NAME}Routes } from './routes/${NAME}.js'
import { healthRoutes } from './routes/health.js'

// Load environment variables
dotenv.config()

const app = express()
const PORT = process.env.PORT || ${PORT}
const NODE_ENV = process.env.NODE_ENV || 'development'

// Security middleware
app.use(helmet({
  contentSecurityPolicy: NODE_ENV === 'production',
  crossOriginEmbedderPolicy: NODE_ENV === 'production'
}))

// CORS configuration
app.use(cors({
  origin: process.env.ALLOWED_ORIGINS?.split(',') || [
    'http://localhost:3000',
    'http://localhost:300${PORT: -1}' // Corresponding micro-frontend port
  ],
  credentials: true,
  methods: ['GET', 'POST', 'PUT', 'DELETE', 'PATCH', 'OPTIONS'],
  allowedHeaders: ['Content-Type', 'Authorization', 'X-Tenant-ID']
}))

// General middleware
app.use(compression())
app.use(express.json({ limit: '10mb' }))
app.use(express.urlencoded({ extended: true, limit: '10mb' }))
app.use(cookieParser())

// Logging
app.use(morgan('combined', {
  stream: { write: (message) => logger.info(message.trim()) }
}))

// Custom middleware
app.use(monitoringMiddleware)
app.use(rateLimitMiddleware)

// Health check (before auth)
app.use('/health', healthRoutes)

// Authentication middleware (for protected routes)
app.use('/api', authMiddleware)

// API routes
app.use('/api/${NAME}', ${NAME}Routes)

// Proxy to core services with caching
app.use('/api/core',
  cachingMiddleware({ ttl: 300 }), // 5 minutes cache
  createProxyMiddleware({
    target: process.env.CORE_SERVICE_URL || 'http://localhost:808${PORT: -1}',
    changeOrigin: true,
    pathRewrite: { '^/api/core': '' },
    onError: (err, req, res) => {
      logger.error('Core service proxy error:', err)
      res.status(503).json({
        error: 'Core service unavailable',
        timestamp: new Date().toISOString(),
        requestId: req.headers['x-request-id']
      })
    },
    onProxyReq: (proxyReq, req) => {
      // Add tenant context
      if (req.headers['x-tenant-id']) {
        proxyReq.setHeader('X-Tenant-ID', req.headers['x-tenant-id'])
      }

      // Add user context
      if (req.user) {
        proxyReq.setHeader('X-User-ID', req.user.id)
        proxyReq.setHeader('X-User-Roles', JSON.stringify(req.user.roles))
      }
    }
  })
)

// Error handling
app.use(errorHandler)

// 404 handler
app.use('*', (req, res) => {
  res.status(404).json({
    error: 'Not Found',
    message: \`Route \${req.originalUrl} not found\`,
    timestamp: new Date().toISOString()
  })
})

// Start server
const server = app.listen(PORT, () => {
  logger.info(\`${NAME^} BFF service started on port \${PORT}\`)
  logger.info(\`Environment: \${NODE_ENV}\`)
  logger.info(\`Health check: http://localhost:\${PORT}/health\`)
})

// Graceful shutdown
process.on('SIGTERM', () => {
  logger.info('SIGTERM received, shutting down gracefully')
  server.close(() => {
    logger.info('Process terminated')
    process.exit(0)
  })
})

process.on('SIGINT', () => {
  logger.info('SIGINT received, shutting down gracefully')
  server.close(() => {
    logger.info('Process terminated')
    process.exit(0)
  })
})

export default app
EOF

    # Create middleware files
    create_nodejs_middleware

    # Create route files
    create_nodejs_routes

    # Create service files
    create_nodejs_services

    # Create utility files
    create_nodejs_utils

    # Create types
    create_nodejs_types

    # Create tests
    create_nodejs_tests

    # Create Docker files
    create_nodejs_docker

    # Create documentation
    create_nodejs_docs
}

# Function to create Rust BFF
create_rust_bff() {
    print_info "Creating Rust BFF service..."

    mkdir -p "$BFF_DIR/src"/{handlers,services,middleware,types}
    mkdir -p "$BFF_DIR"/{tests,docs}

    # Create Cargo.toml
    cat > "$BFF_DIR/Cargo.toml" << EOF
[package]
name = "${NAME}-bff"
version = "0.1.0"
edition = "2021"
description = "ADX CORE ${NAME^} Backend for Frontend Service"
authors = ["ADX Core Team"]
license = "MIT"

[[bin]]
name = "${NAME}-bff"
path = "src/main.rs"

[dependencies]
# Web framework
axum = { version = "0.7", features = ["macros", "query", "multipart"] }
tower = { version = "0.4", features = ["full"] }
tower-http = { version = "0.4", features = ["cors", "compression", "trace", "fs"] }
hyper = { version = "1.0", features = ["full"] }

# Async runtime
tokio = { version = "1.0", features = ["full"] }
futures = "0.3"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# HTTP client
reqwest = { version = "0.11", features = ["json", "stream"] }

# Database
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "chrono", "uuid"] }
redis = { version = "0.24", features = ["tokio-comp"] }

# Authentication & Security
jsonwebtoken = "9.0"
bcrypt = "0.15"
uuid = { version = "1.0", features = ["v4", "serde"] }

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
metrics = "0.21"
metrics-exporter-prometheus = "0.12"

# Configuration
config = "0.13"
dotenvy = "0.15"

# Time
chrono = { version = "0.4", features = ["serde"] }

# Error handling
anyhow = "1.0"
thiserror = "1.0"

[dev-dependencies]
tower-test = "0.4"
axum-test = "14.0"
mockall = "0.12"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
EOF

    # Create main.rs
    cat > "$BFF_DIR/src/main.rs" << EOF
use axum::{
    extract::Request,
    http::{HeaderValue, Method},
    middleware,
    response::Response,
    routing::{get, post},
    Router,
};
use std::{net::SocketAddr, time::Duration};
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    trace::TraceLayer,
    timeout::TimeoutLayer,
};
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod handlers;
mod services;
mod middleware;
mod types;

use handlers::{${NAME}, health};
use middleware::{auth, rate_limit, monitoring};
use services::app_state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "${NAME}_bff=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // Load configuration
    dotenvy::dotenv().ok();
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "${PORT}".to_string())
        .parse()
        .expect("PORT must be a valid number");

    // Initialize app state
    let app_state = AppState::new().await?;

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:3000".parse::<HeaderValue>()?,
            "http://localhost:300${PORT: -1}".parse::<HeaderValue>()?, // Corresponding micro-frontend
        ])
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
        .allow_headers(Any)
        .allow_credentials(true);

    // Build the application router
    let app = Router::new()
        // Health check (no auth required)
        .route("/health", get(health::health_check))
        .route("/health/ready", get(health::readiness_check))
        .route("/health/live", get(health::liveness_check))

        // API routes (auth required)
        .route("/api/${NAME}", get(${NAME}::list).post(${NAME}::create))
        .route("/api/${NAME}/:id", get(${NAME}::get).put(${NAME}::update).delete(${NAME}::delete))

        // Core service proxy
        .route("/api/core/*path", get(handlers::proxy::proxy_to_core).post(handlers::proxy::proxy_to_core))

        // Add middleware layers
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(cors)
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(middleware::from_fn_with_state(app_state.clone(), monitoring::monitoring_middleware))
                .layer(middleware::from_fn_with_state(app_state.clone(), rate_limit::rate_limit_middleware))
                .layer(middleware::from_fn_with_state(app_state.clone(), auth::auth_middleware))
        )
        .with_state(app_state);

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    info!("${NAME^} BFF service listening on {}", addr);
    info!("Health check: http://localhost:{}/health", port);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            warn!("Received Ctrl+C, shutting down gracefully");
        },
        _ = terminate => {
            warn!("Received SIGTERM, shutting down gracefully");
        },
    }
}
EOF

    # Create Rust modules
    create_rust_modules

    # Create Dockerfile
    create_rust_docker

    # Create documentation
    create_rust_docs
}

# Node.js helper functions
create_nodejs_middleware() {
    # Auth middleware
    cat > "$BFF_DIR/src/middleware/auth.ts" << EOF
import { Request, Response, NextFunction } from 'express'
import jwt from 'jsonwebtoken'
import { logger } from '../utils/logger.js'

export interface AuthenticatedRequest extends Request {
  user?: {
    id: string
    email: string
    roles: string[]
    tenantId: string
  }
}

export const authMiddleware = async (
  req: AuthenticatedRequest,
  res: Response,
  next: NextFunction
): Promise<void> => {
  try {
    const authHeader = req.headers.authorization
    const token = authHeader?.startsWith('Bearer ') ? authHeader.slice(7) : null

    if (!token) {
      res.status(401).json({ error: 'Authentication required' })
      return
    }

    const secret = process.env.JWT_SECRET || 'dev-secret'
    const decoded = jwt.verify(token, secret) as any

    req.user = {
      id: decoded.sub,
      email: decoded.email,
      roles: decoded.roles || [],
      tenantId: decoded.tenantId
    }

    next()
  } catch (error) {
    logger.error('Auth middleware error:', error)
    res.status(401).json({ error: 'Invalid token' })
  }
}
EOF

    # Rate limit middleware
    cat > "$BFF_DIR/src/middleware/rateLimit.ts" << EOF
import rateLimit from 'express-rate-limit'
import { Request } from 'express'

export const rateLimitMiddleware = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // limit each IP to 100 requests per windowMs
  message: {
    error: 'Too many requests from this IP, please try again later.',
    retryAfter: '15 minutes'
  },
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req: Request) => {
    // Use user ID if authenticated, otherwise IP
    return (req as any).user?.id || req.ip
  }
})
EOF

    # Monitoring middleware
    cat > "$BFF_DIR/src/middleware/monitoring.ts" << EOF
import { Request, Response, NextFunction } from 'express'
import { v4 as uuidv4 } from 'uuid'
import { logger } from '../utils/logger.js'

export const monitoringMiddleware = (
  req: Request,
  res: Response,
  next: NextFunction
): void => {
  const requestId = uuidv4()
  const startTime = Date.now()

  req.headers['x-request-id'] = requestId
  res.setHeader('X-Request-ID', requestId)

  // Log request
  logger.info('Request started', {
    requestId,
    method: req.method,
    url: req.url,
    userAgent: req.get('User-Agent'),
    ip: req.ip
  })

  // Override res.end to log response
  const originalEnd = res.end
  res.end = function(...args: any[]) {
    const duration = Date.now() - startTime

    logger.info('Request completed', {
      requestId,
      method: req.method,
      url: req.url,
      statusCode: res.statusCode,
      duration,
      contentLength: res.get('Content-Length')
    })

    originalEnd.apply(this, args)
  }

  next()
}
EOF

    # Caching middleware
    cat > "$BFF_DIR/src/middleware/caching.ts" << EOF
import { Request, Response, NextFunction } from 'express'
import { createClient } from 'redis'
import { logger } from '../utils/logger.js'

const redis = createClient({
  url: process.env.REDIS_URL || 'redis://localhost:6379'
})

redis.connect().catch(logger.error)

interface CacheOptions {
  ttl: number // Time to live in seconds
  keyPrefix?: string
}

export const cachingMiddleware = (options: CacheOptions) => {
  return async (req: Request, res: Response, next: NextFunction): Promise<void> => {
    if (req.method !== 'GET') {
      next()
      return
    }

    const cacheKey = \`\${options.keyPrefix || 'cache'}:\${req.originalUrl}\`

    try {
      const cached = await redis.get(cacheKey)

      if (cached) {
        res.setHeader('X-Cache', 'HIT')
        res.json(JSON.parse(cached))
        return
      }

      // Override res.json to cache the response
      const originalJson = res.json
      res.json = function(data: any) {
        res.setHeader('X-Cache', 'MISS')

        // Cache the response
        redis.setEx(cacheKey, options.ttl, JSON.stringify(data))
          .catch(error => logger.error('Cache set error:', error))

        return originalJson.call(this, data)
      }

      next()
    } catch (error) {
      logger.error('Cache middleware error:', error)
      next()
    }
  }
}
EOF

    # Error handler
    cat > "$BFF_DIR/src/middleware/errorHandler.ts" << EOF
import { Request, Response, NextFunction } from 'express'
import { logger } from '../utils/logger.js'

export const errorHandler = (
  error: Error,
  req: Request,
  res: Response,
  next: NextFunction
): void => {
  logger.error('Unhandled error:', {
    error: error.message,
    stack: error.stack,
    url: req.url,
    method: req.method,
    requestId: req.headers['x-request-id']
  })

  if (res.headersSent) {
    next(error)
    return
  }

  res.status(500).json({
    error: 'Internal Server Error',
    message: process.env.NODE_ENV === 'development' ? error.message : 'Something went wrong',
    requestId: req.headers['x-request-id'],
    timestamp: new Date().toISOString()
  })
}
EOF
}

create_nodejs_routes() {
    # Main routes
    cat > "$BFF_DIR/src/routes/${NAME}.ts" << EOF
import { Router } from 'express'
import { ${NAME}Service } from '../services/${NAME}Service.js'
import { AuthenticatedRequest } from '../middleware/auth.js'
import { body, param, validationResult } from 'express-validator'
import { logger } from '../utils/logger.js'

const router = Router()
const ${NAME}Service = new ${NAME^}Service()

// Validation middleware
const validate = (req: AuthenticatedRequest, res: any, next: any) => {
  const errors = validationResult(req)
  if (!errors.isEmpty()) {
    return res.status(400).json({ errors: errors.array() })
  }
  next()
}

// GET /api/${NAME} - List items
router.get('/', async (req: AuthenticatedRequest, res) => {
  try {
    const { page = 1, limit = 10, search } = req.query
    const tenantId = req.user!.tenantId

    const result = await ${NAME}Service.list(tenantId, {
      page: Number(page),
      limit: Number(limit),
      search: search as string
    })

    res.json(result)
  } catch (error) {
    logger.error('Error listing ${NAME}:', error)
    res.status(500).json({ error: 'Failed to list ${NAME}' })
  }
})

// GET /api/${NAME}/:id - Get single item
router.get('/:id',
  param('id').isUUID().withMessage('Invalid ID format'),
  validate,
  async (req: AuthenticatedRequest, res) => {
    try {
      const { id } = req.params
      const tenantId = req.user!.tenantId

      const item = await ${NAME}Service.getById(tenantId, id)

      if (!item) {
        return res.status(404).json({ error: '${NAME^} not found' })
      }

      res.json(item)
    } catch (error) {
      logger.error('Error getting ${NAME}:', error)
      res.status(500).json({ error: 'Failed to get ${NAME}' })
    }
  }
)

// POST /api/${NAME} - Create new item
router.post('/',
  body('name').notEmpty().withMessage('Name is required'),
  validate,
  async (req: AuthenticatedRequest, res) => {
    try {
      const data = req.body
      const tenantId = req.user!.tenantId
      const userId = req.user!.id

      const item = await ${NAME}Service.create(tenantId, { ...data, createdBy: userId })

      res.status(201).json(item)
    } catch (error) {
      logger.error('Error creating ${NAME}:', error)
      res.status(500).json({ error: 'Failed to create ${NAME}' })
    }
  }
)

// PUT /api/${NAME}/:id - Update item
router.put('/:id',
  param('id').isUUID().withMessage('Invalid ID format'),
  validate,
  async (req: AuthenticatedRequest, res) => {
    try {
      const { id } = req.params
      const data = req.body
      const tenantId = req.user!.tenantId
      const userId = req.user!.id

      const item = await ${NAME}Service.update(tenantId, id, { ...data, updatedBy: userId })

      if (!item) {
        return res.status(404).json({ error: '${NAME^} not found' })
      }

      res.json(item)
    } catch (error) {
      logger.error('Error updating ${NAME}:', error)
      res.status(500).json({ error: 'Failed to update ${NAME}' })
    }
  }
)

// DELETE /api/${NAME}/:id - Delete item
router.delete('/:id',
  param('id').isUUID().withMessage('Invalid ID format'),
  validate,
  async (req: AuthenticatedRequest, res) => {
    try {
      const { id } = req.params
      const tenantId = req.user!.tenantId

      const success = await ${NAME}Service.delete(tenantId, id)

      if (!success) {
        return res.status(404).json({ error: '${NAME^} not found' })
      }

      res.status(204).send()
    } catch (error) {
      logger.error('Error deleting ${NAME}:', error)
      res.status(500).json({ error: 'Failed to delete ${NAME}' })
    }
  }
)

export { router as ${NAME}Routes }
EOF

    # Health routes
    cat > "$BFF_DIR/src/routes/health.ts" << EOF
import { Router } from 'express'
import { healthService } from '../services/healthService.js'

const router = Router()

// Basic health check
router.get('/', async (req, res) => {
  try {
    const health = await healthService.check()

    if (health.status === 'healthy') {
      res.json(health)
    } else {
      res.status(503).json(health)
    }
  } catch (error) {
    res.status(503).json({
      status: 'unhealthy',
      error: 'Health check failed',
      timestamp: new Date().toISOString()
    })
  }
})

// Readiness check
router.get('/ready', async (req, res) => {
  try {
    const ready = await healthService.readiness()

    if (ready.ready) {
      res.json(ready)
    } else {
      res.status(503).json(ready)
    }
  } catch (error) {
    res.status(503).json({
      ready: false,
      error: 'Readiness check failed',
      timestamp: new Date().toISOString()
    })
  }
})

// Liveness check
router.get('/live', (req, res) => {
  res.json({
    alive: true,
    timestamp: new Date().toISOString(),
    uptime: process.uptime()
  })
})

export { router as healthRoutes }
EOF
}

create_nodejs_services() {
    # Main service
    cat > "$BFF_DIR/src/services/${NAME}Service.ts" << EOF
import axios from 'axios'
import { logger } from '../utils/logger.js'
import type { ${NAME^}Item, Create${NAME^}Data, Update${NAME^}Data, ListOptions, ListResult } from '../types/${NAME}.js'

export class ${NAME^}Service {
  private readonly baseUrl: string

  constructor() {
    this.baseUrl = process.env.CORE_SERVICE_URL || 'http://localhost:808${PORT: -1}'
  }

  async list(tenantId: string, options: ListOptions): Promise<ListResult<${NAME^}Item>> {
    try {
      const response = await axios.get(\`\${this.baseUrl}/${NAME}\`, {
        headers: {
          'X-Tenant-ID': tenantId
        },
        params: {
          page: options.page,
          limit: options.limit,
          search: options.search
        }
      })

      return response.data
    } catch (error) {
      logger.error('Error fetching ${NAME} list:', error)
      throw new Error('Failed to fetch ${NAME} list')
    }
  }

  async getById(tenantId: string, id: string): Promise<${NAME^}Item | null> {
    try {
      const response = await axios.get(\`\${this.baseUrl}/${NAME}/\${id}\`, {
        headers: {
          'X-Tenant-ID': tenantId
        }
      })

      return response.data
    } catch (error) {
      if (axios.isAxiosError(error) && error.response?.status === 404) {
        return null
      }

      logger.error('Error fetching ${NAME}:', error)
      throw new Error('Failed to fetch ${NAME}')
    }
  }

  async create(tenantId: string, data: Create${NAME^}Data): Promise<${NAME^}Item> {
    try {
      const response = await axios.post(\`\${this.baseUrl}/${NAME}\`, data, {
        headers: {
          'X-Tenant-ID': tenantId,
          'Content-Type': 'application/json'
        }
      })

      return response.data
    } catch (error) {
      logger.error('Error creating ${NAME}:', error)
      throw new Error('Failed to create ${NAME}')
    }
  }

  async update(tenantId: string, id: string, data: Update${NAME^}Data): Promise<${NAME^}Item | null> {
    try {
      const response = await axios.put(\`\${this.baseUrl}/${NAME}/\${id}\`, data, {
        headers: {
          'X-Tenant-ID': tenantId,
          'Content-Type': 'application/json'
        }
      })

      return response.data
    } catch (error) {
      if (axios.isAxiosError(error) && error.response?.status === 404) {
        return null
      }

      logger.error('Error updating ${NAME}:', error)
      throw new Error('Failed to update ${NAME}')
    }
  }

  async delete(tenantId: string, id: string): Promise<boolean> {
    try {
      await axios.delete(\`\${this.baseUrl}/${NAME}/\${id}\`, {
        headers: {
          'X-Tenant-ID': tenantId
        }
      })

      return true
    } catch (error) {
      if (axios.isAxiosError(error) && error.response?.status === 404) {
        return false
      }

      logger.error('Error deleting ${NAME}:', error)
      throw new Error('Failed to delete ${NAME}')
    }
  }
}
EOF

    # Health service
    cat > "$BFF_DIR/src/services/healthService.ts" << EOF
import axios from 'axios'
import { createClient } from 'redis'

const redis = createClient({
  url: process.env.REDIS_URL || 'redis://localhost:6379'
})

redis.connect().catch(console.error)

interface HealthCheck {
  status: 'healthy' | 'unhealthy'
  timestamp: string
  version: string
  uptime: number
  dependencies: {
    [key: string]: {
      status: 'up' | 'down'
      responseTime?: number
      error?: string
    }
  }
}

interface ReadinessCheck {
  ready: boolean
  timestamp: string
  checks: {
    [key: string]: boolean
  }
}

class HealthService {
  async check(): Promise<HealthCheck> {
    const startTime = Date.now()
    const dependencies: HealthCheck['dependencies'] = {}

    // Check core service
    try {
      const coreStartTime = Date.now()
      await axios.get(\`\${process.env.CORE_SERVICE_URL || 'http://localhost:808${PORT: -1}'}/health\`, {
        timeout: 5000
      })
      dependencies.core = {
        status: 'up',
        responseTime: Date.now() - coreStartTime
      }
    } catch (error) {
      dependencies.core = {
        status: 'down',
        error: error instanceof Error ? error.message : 'Unknown error'
      }
    }

    // Check Redis
    try {
      const redisStartTime = Date.now()
      await redis.ping()
      dependencies.redis = {
        status: 'up',
        responseTime: Date.now() - redisStartTime
      }
    } catch (error) {
      dependencies.redis = {
        status: 'down',
        error: error instanceof Error ? error.message : 'Unknown error'
      }
    }

    const allHealthy = Object.values(dependencies).every(dep => dep.status === 'up')

    return {
      status: allHealthy ? 'healthy' : 'unhealthy',
      timestamp: new Date().toISOString(),
      version: process.env.npm_package_version || '0.1.0',
      uptime: process.uptime(),
      dependencies
    }
  }

  async readiness(): Promise<ReadinessCheck> {
    const checks: ReadinessCheck['checks'] = {}

    // Check if we can connect to core service
    try {
      await axios.get(\`\${process.env.CORE_SERVICE_URL || 'http://localhost:808${PORT: -1}'}/health\`, {
        timeout: 2000
      })
      checks.coreService = true
    } catch {
      checks.coreService = false
    }

    // Check Redis connection
    try {
      await redis.ping()
      checks.redis = true
    } catch {
      checks.redis = false
    }

    const ready = Object.values(checks).every(check => check)

    return {
      ready,
      timestamp: new Date().toISOString(),
      checks
    }
  }
}

export const healthService = new HealthService()
EOF
}

create_nodejs_utils() {
    # Logger utility
    cat > "$BFF_DIR/src/utils/logger.ts" << EOF
import winston from 'winston'

const logger = winston.createLogger({
  level: process.env.LOG_LEVEL || 'info',
  format: winston.format.combine(
    winston.format.timestamp(),
    winston.format.errors({ stack: true }),
    winston.format.json()
  ),
  defaultMeta: {
    service: '${NAME}-bff',
    version: process.env.npm_package_version || '0.1.0'
  },
  transports: [
    new winston.transports.Console({
      format: winston.format.combine(
        winston.format.colorize(),
        winston.format.simple()
      )
    })
  ]
})

// Add file transport in production
if (process.env.NODE_ENV === 'production') {
  logger.add(new winston.transports.File({
    filename: 'logs/error.log',
    level: 'error'
  }))
  logger.add(new winston.transports.File({
    filename: 'logs/combined.log'
  }))
}

export { logger }
EOF
}

create_nodejs_types() {
    # Main types file
    cat > "$BFF_DIR/src/types/${NAME}.ts" << EOF
export interface ${NAME^}Item {
  id: string
  name: string
  description?: string
  createdAt: string
  updatedAt: string
  createdBy: string
  updatedBy?: string
  tenantId: string
}

export interface Create${NAME^}Data {
  name: string
  description?: string
  createdBy: string
}

export interface Update${NAME^}Data {
  name?: string
  description?: string
  updatedBy: string
}

export interface ListOptions {
  page: number
  limit: number
  search?: string
}

export interface ListResult<T> {
  items: T[]
  pagination: {
    page: number
    limit: number
    total: number
    totalPages: number
  }
}
EOF

    # Common types
    cat > "$BFF_DIR/src/types/common.ts" << EOF
export interface ApiResponse<T = any> {
  data?: T
  error?: string
  message?: string
  timestamp: string
  requestId?: string
}

export interface User {
  id: string
  email: string
  roles: string[]
  tenantId: string
}

export interface PaginationParams {
  page: number
  limit: number
  offset: number
}

export interface SortParams {
  field: string
  direction: 'asc' | 'desc'
}
EOF
}

create_nodejs_tests() {
    # Test setup
    cat > "$BFF_DIR/tests/setup.ts" << EOF
import { beforeAll, afterAll } from 'vitest'

beforeAll(async () => {
  // Setup test environment
  process.env.NODE_ENV = 'test'
  process.env.JWT_SECRET = 'test-secret'
  process.env.REDIS_URL = 'redis://localhost:6379/1' // Use test database
})

afterAll(async () => {
  // Cleanup
})
EOF

    # Example test
    cat > "$BFF_DIR/tests/${NAME}.test.ts" << EOF
import { describe, it, expect, beforeEach } from 'vitest'
import request from 'supertest'
import app from '../src/server.js'

describe('${NAME^} API', () => {
  const testToken = 'eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...' // Mock JWT token

  describe('GET /api/${NAME}', () => {
    it('should return 401 without auth token', async () => {
      const response = await request(app)
        .get('/api/${NAME}')
        .expect(401)

      expect(response.body).toHaveProperty('error')
    })

    it('should return ${NAME} list with valid token', async () => {
      const response = await request(app)
        .get('/api/${NAME}')
        .set('Authorization', \`Bearer \${testToken}\`)
        .expect(200)

      expect(response.body).toHaveProperty('items')
      expect(response.body).toHaveProperty('pagination')
    })
  })

  describe('POST /api/${NAME}', () => {
    it('should create new ${NAME} item', async () => {
      const newItem = {
        name: 'Test ${NAME^}',
        description: 'Test description'
      }

      const response = await request(app)
        .post('/api/${NAME}')
        .set('Authorization', \`Bearer \${testToken}\`)
        .send(newItem)
        .expect(201)

      expect(response.body).toHaveProperty('id')
      expect(response.body.name).toBe(newItem.name)
    })

    it('should validate required fields', async () => {
      const invalidItem = {
        description: 'Missing name field'
      }

      const response = await request(app)
        .post('/api/${NAME}')
        .set('Authorization', \`Bearer \${testToken}\`)
        .send(invalidItem)
        .expect(400)

      expect(response.body).toHaveProperty('errors')
    })
  })
})
EOF

    # Health test
    cat > "$BFF_DIR/tests/health.test.ts" << EOF
import { describe, it, expect } from 'vitest'
import request from 'supertest'
import app from '../src/server.js'

describe('Health Checks', () => {
  describe('GET /health', () => {
    it('should return health status', async () => {
      const response = await request(app)
        .get('/health')
        .expect(200)

      expect(response.body).toHaveProperty('status')
      expect(response.body).toHaveProperty('timestamp')
      expect(response.body).toHaveProperty('uptime')
    })
  })

  describe('GET /health/ready', () => {
    it('should return readiness status', async () => {
      const response = await request(app)
        .get('/health/ready')

      expect(response.body).toHaveProperty('ready')
      expect(response.body).toHaveProperty('checks')
    })
  })

  describe('GET /health/live', () => {
    it('should return liveness status', async () => {
      const response = await request(app)
        .get('/health/live')
        .expect(200)

      expect(response.body).toHaveProperty('alive')
      expect(response.body.alive).toBe(true)
    })
  })
})
EOF
}

create_nodejs_docker() {
    # Dockerfile
    cat > "$BFF_DIR/Dockerfile" << EOF
# Multi-stage build for production optimization
FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./
COPY tsconfig.json ./

# Install dependencies
RUN npm ci --only=production && npm cache clean --force

# Copy source code
COPY src/ ./src/

# Build the application
RUN npm run build

# Production stage
FROM node:18-alpine AS production

WORKDIR /app

# Create non-root user
RUN addgroup -g 1001 -S nodejs && \
    adduser -S nextjs -u 1001

# Copy built application
COPY --from=builder --chown=nextjs:nodejs /app/dist ./dist
COPY --from=builder --chown=nextjs:nodejs /app/node_modules ./node_modules
COPY --from=builder --chown=nextjs:nodejs /app/package.json ./

# Create logs directory
RUN mkdir -p logs && chown nextjs:nodejs logs

# Switch to non-root user
USER nextjs

# Expose port
EXPOSE ${PORT}

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD node -e "require('http').get('http://localhost:${PORT}/health', (res) => { process.exit(res.statusCode === 200 ? 0 : 1) })"

# Start the application
CMD ["npm", "start"]
EOF

    # Docker compose
    cat > "$BFF_DIR/docker-compose.yml" << EOF
version: '3.8'

services:
  ${NAME}-bff:
    build: .
    ports:
      - "${PORT}:${PORT}"
    environment:
      - NODE_ENV=production
      - PORT=${PORT}
      - CORE_SERVICE_URL=http://core-service:808${PORT: -1}
      - REDIS_URL=redis://redis:6379
      - JWT_SECRET=\${JWT_SECRET}
    depends_on:
      - redis
    volumes:
      - ./logs:/app/logs
    restart: unless-stopped
    networks:
      - adx-network

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"
    volumes:
      - redis-data:/data
    restart: unless-stopped
    networks:
      - adx-network

volumes:
  redis-data:

networks:
  adx-network:
    external: true
EOF

    # .dockerignore
    cat > "$BFF_DIR/.dockerignore" << EOF
node_modules
npm-debug.log
.git
.gitignore
README.md
.env
.nyc_output
coverage
.nyc_output
.vscode
.idea
tests
*.test.ts
*.test.js
.DS_Store
logs/*.log
EOF
}

create_nodejs_docs() {
    # README
    cat > "$BFF_DIR/README.md" << EOF
# ${NAME^} BFF Service

Backend for Frontend service for the ${NAME} domain in ADX CORE.

## Overview

This BFF service provides:
- API aggregation for the ${NAME} micro-frontend
- Authentication and authorization
- Caching layer
- Request/response transformation
- Monitoring and logging

## Architecture

\`\`\`
[${NAME^} Micro-Frontend] ←→ [${NAME^} BFF] ←→ [Core Services]
                                     ↓
                                [Redis Cache]
\`\`\`

## API Endpoints

### Health Checks
- \`GET /health\` - Overall health status
- \`GET /health/ready\` - Readiness check
- \`GET /health/live\` - Liveness check

### ${NAME^} API
- \`GET /api/${NAME}\` - List ${NAME} items
- \`GET /api/${NAME}/:id\` - Get specific item
- \`POST /api/${NAME}\` - Create new item
- \`PUT /api/${NAME}/:id\` - Update item
- \`DELETE /api/${NAME}/:id\` - Delete item

## Development

\`\`\`bash
# Install dependencies
npm install

# Start development server
npm run dev

# Run tests
npm run test

# Build for production
npm run build

# Start production server
npm start
\`\`\`

## Environment Variables

\`\`\`env
PORT=${PORT}
NODE_ENV=development
CORE_SERVICE_URL=http://localhost:808${PORT: -1}
REDIS_URL=redis://localhost:6379
JWT_SECRET=your-jwt-secret
LOG_LEVEL=info
ALLOWED_ORIGINS=http://localhost:3000,http://localhost:300${PORT: -1}
\`\`\`

## Docker

\`\`\`bash
# Build image
docker build -t adx-core/${NAME}-bff .

# Run container
docker run -p ${PORT}:${PORT} adx-core/${NAME}-bff

# Using docker-compose
docker-compose up
\`\`\`

## Testing

\`\`\`bash
# Unit tests
npm run test

# Watch mode
npm run test:watch

# Coverage
npm run test:coverage
\`\`\`

## Monitoring

The service includes:
- Structured logging with Winston
- Request/response monitoring
- Health checks
- Prometheus metrics (planned)
- Distributed tracing (planned)

## Security

- JWT token validation
- Rate limiting
- CORS protection
- Helmet security headers
- Input validation

## Performance

- Redis caching
- Compression middleware
- Connection pooling
- Request timeouts
- Response streaming

## Deployment

See the main project documentation for deployment instructions.
EOF

    # API documentation
    cat > "$BFF_DIR/docs/api.md" << EOF
# ${NAME^} BFF API Documentation

## Authentication

All API endpoints (except health checks) require a valid JWT token in the Authorization header:

\`\`\`
Authorization: Bearer <token>
\`\`\`

## Endpoints

### List ${NAME^} Items

\`\`\`http
GET /api/${NAME}?page=1&limit=10&search=query
\`\`\`

**Query Parameters:**
- \`page\` (optional): Page number (default: 1)
- \`limit\` (optional): Items per page (default: 10, max: 100)
- \`search\` (optional): Search query

**Response:**
\`\`\`json
{
  "items": [
    {
      "id": "uuid",
      "name": "Item name",
      "description": "Item description",
      "createdAt": "2024-01-01T00:00:00Z",
      "updatedAt": "2024-01-01T00:00:00Z",
      "createdBy": "user-uuid",
      "tenantId": "tenant-uuid"
    }
  ],
  "pagination": {
    "page": 1,
    "limit": 10,
    "total": 100,
    "totalPages": 10
  }
}
\`\`\`

### Get ${NAME^} Item

\`\`\`http
GET /api/${NAME}/:id
\`\`\`

**Response:**
\`\`\`json
{
  "id": "uuid",
  "name": "Item name",
  "description": "Item description",
  "createdAt": "2024-01-01T00:00:00Z",
  "updatedAt": "2024-01-01T00:00:00Z",
  "createdBy": "user-uuid",
  "tenantId": "tenant-uuid"
}
\`\`\`

### Create ${NAME^} Item

\`\`\`http
POST /api/${NAME}
Content-Type: application/json

{
  "name": "Item name",
  "description": "Item description"
}
\`\`\`

**Response:**
\`\`\`json
{
  "id": "uuid",
  "name": "Item name",
  "description": "Item description",
  "createdAt": "2024-01-01T00:00:00Z",
  "updatedAt": "2024-01-01T00:00:00Z",
  "createdBy": "user-uuid",
  "tenantId": "tenant-uuid"
}
\`\`\`

### Update ${NAME^} Item

\`\`\`http
PUT /api/${NAME}/:id
Content-Type: application/json

{
  "name": "Updated name",
  "description": "Updated description"
}
\`\`\`

### Delete ${NAME^} Item

\`\`\`http
DELETE /api/${NAME}/:id
\`\`\`

**Response:** 204 No Content

## Error Responses

All errors follow this format:

\`\`\`json
{
  "error": "Error type",
  "message": "Detailed error message",
  "requestId": "uuid",
  "timestamp": "2024-01-01T00:00:00Z"
}
\`\`\`

**Common Status Codes:**
- \`400\` - Bad Request (validation errors)
- \`401\` - Unauthorized (missing/invalid token)
- \`403\` - Forbidden (insufficient permissions)
- \`404\` - Not Found
- \`429\` - Too Many Requests (rate limit exceeded)
- \`500\` - Internal Server Error
- \`503\` - Service Unavailable
EOF
}

# Rust helper functions
create_rust_modules() {
    # App state
    mkdir -p "$BFF_DIR/src/services"
    cat > "$BFF_DIR/src/services/app_state.rs" << EOF
use std::sync::Arc;
use axum::extract::FromRef;
use sqlx::PgPool;
use redis::Client as RedisClient;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisClient,
    pub config: Arc<Config>,
}

#[derive(Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub core_service_url: String,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        let config = Arc::new(Config::from_env()?);

        // Database connection
        let db = PgPool::connect(&config.database_url).await?;

        // Redis connection
        let redis = RedisClient::open(config.redis_url.as_str())?;

        Ok(Self {
            db,
            redis,
            config,
        })
    }
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "${PORT}".to_string())
                .parse()?,
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgresql://localhost/adx_core".to_string()),
            redis_url: std::env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-secret".to_string()),
            core_service_url: std::env::var("CORE_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:808${PORT: -1}".to_string()),
        })
    }
}

impl FromRef<AppState> for PgPool {
    fn from_ref(state: &AppState) -> PgPool {
        state.db.clone()
    }
}

impl FromRef<AppState> for RedisClient {
    fn from_ref(state: &AppState) -> RedisClient {
        state.redis.clone()
    }
}

impl FromRef<AppState> for Arc<Config> {
    fn from_ref(state: &AppState) -> Arc<Config> {
        state.config.clone()
    }
}
EOF

    # Types
    cat > "$BFF_DIR/src/types.rs" << EOF
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct ${NAME^}Item {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Uuid,
    pub updated_by: Option<Uuid>,
    pub tenant_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct Create${NAME^}Data {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Update${NAME^}Data {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ListResult<T> {
    pub items: Vec<T>,
    pub pagination: Pagination,
}

#[derive(Debug, Serialize)]
pub struct Pagination {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
    pub search: Option<String>,
}

fn default_page() -> i64 { 1 }
fn default_limit() -> i64 { 10 }

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
    pub request_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthCheck {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub version: String,
    pub uptime: f64,
    pub dependencies: std::collections::HashMap<String, DependencyStatus>,
}

#[derive(Debug, Serialize)]
pub struct DependencyStatus {
    pub status: String,
    pub response_time: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub tenant_id: Uuid,
}
EOF

    # Health handlers
    mkdir -p "$BFF_DIR/src/handlers"
    cat > "$BFF_DIR/src/handlers/health.rs" << EOF
use axum::{extract::State, response::Json};
use chrono::Utc;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::services::app_state::AppState;
use crate::types::{HealthCheck, DependencyStatus};

pub async fn health_check(State(state): State<AppState>) -> Json<HealthCheck> {
    let start_time = Instant::now();
    let mut dependencies = HashMap::new();

    // Check database
    let db_start
