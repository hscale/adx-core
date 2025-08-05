import express from 'express'
import cors from 'cors'
import helmet from 'helmet'
import compression from 'compression'
import rateLimit from 'express-rate-limit'
import cookieParser from 'cookie-parser'
import morgan from 'morgan'
import dotenv from 'dotenv'
import { createProxyMiddleware } from 'http-proxy-middleware'

import { logger } from './utils/logger.js'
import { errorHandler } from './middleware/errorHandler.js'
import { authMiddleware } from './middleware/authMiddleware.js'
import { validationMiddleware } from './middleware/validationMiddleware.js'
import authRoutes from './routes/auth.js'
import { RedisClient } from './services/redis.js'

// Load environment variables
dotenv.config()

const app = express()
const PORT = process.env.PORT || 4001
const NODE_ENV = process.env.NODE_ENV || 'development'

// Security middleware
app.use(helmet({
  contentSecurityPolicy: NODE_ENV === 'production' ? undefined : false,
  crossOriginEmbedderPolicy: false
}))

// CORS configuration
app.use(cors({
  origin: process.env.FRONTEND_URLS?.split(',') || [
    'http://localhost:3000', // Shell app
    'http://localhost:3001', // Auth micro-frontend
  ],
  credentials: true,
  methods: ['GET', 'POST', 'PUT', 'DELETE', 'PATCH', 'OPTIONS'],
  allowedHeaders: ['Content-Type', 'Authorization', 'X-Requested-With', 'Accept']
}))

// Rate limiting
const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // limit each IP to 100 requests per windowMs
  message: 'Too many requests from this IP, please try again later.',
  standardHeaders: true,
  legacyHeaders: false,
})
app.use('/api', limiter)

// Body parsing middleware
app.use(express.json({ limit: '10mb' }))
app.use(express.urlencoded({ extended: true, limit: '10mb' }))
app.use(cookieParser())
app.use(compression())

// Logging middleware
if (NODE_ENV !== 'test') {
  app.use(morgan('combined', {
    stream: {
      write: (message: string) => logger.info(message.trim())
    }
  }))
}

// Health check endpoint
app.get('/health', (req, res) => {
  res.status(200).json({
    status: 'healthy',
    service: 'auth-bff',
    timestamp: new Date().toISOString(),
    uptime: process.uptime(),
    environment: NODE_ENV,
    version: process.env.npm_package_version || '1.0.0'
  })
})

// API routes
app.use('/api/auth', authRoutes)

// Proxy to backend auth service
const authServiceProxy = createProxyMiddleware({
  target: process.env.AUTH_SERVICE_URL || 'http://localhost:8081',
  changeOrigin: true,
  pathRewrite: {
    '^/api/backend': ''
  },
  onProxyReq: (proxyReq, req) => {
    // Add correlation ID for tracing
    const correlationId = req.headers['x-correlation-id'] ||
                         req.headers['x-request-id'] ||
                         Math.random().toString(36).substring(7)
    proxyReq.setHeader('X-Correlation-ID', correlationId)

    // Forward auth headers
    if (req.headers.authorization) {
      proxyReq.setHeader('Authorization', req.headers.authorization)
    }
  },
  onProxyRes: (proxyRes, req, res) => {
    // Add CORS headers to proxied responses
    proxyRes.headers['Access-Control-Allow-Origin'] = req.headers.origin || '*'
    proxyRes.headers['Access-Control-Allow-Credentials'] = 'true'
  },
  onError: (err, req, res) => {
    logger.error('Proxy error:', err)
    res.status(503).json({
      error: 'Service temporarily unavailable',
      message: 'Auth service is not responding'
    })
  }
})

app.use('/api/backend', authServiceProxy)

// 404 handler
app.use('*', (req, res) => {
  res.status(404).json({
    error: 'Not Found',
    message: `Route ${req.method} ${req.originalUrl} not found`,
    timestamp: new Date().toISOString()
  })
})

// Global error handler (must be last)
app.use(errorHandler)

// Graceful shutdown handler
const gracefulShutdown = async (signal: string) => {
  logger.info(`${signal} received, shutting down gracefully`)

  try {
    // Close Redis connection
    await RedisClient.quit()

    // Close server
    server.close(() => {
      logger.info('Server closed')
      process.exit(0)
    })

    // Force close after 10 seconds
    setTimeout(() => {
      logger.error('Could not close connections in time, forcefully shutting down')
      process.exit(1)
    }, 10000)
  } catch (error) {
    logger.error('Error during shutdown:', error)
    process.exit(1)
  }
}

// Start server
const server = app.listen(PORT, () => {
  logger.info(`Auth BFF server running on port ${PORT}`)
  logger.info(`Environment: ${NODE_ENV}`)
  logger.info(`Health check: http://localhost:${PORT}/health`)
})

// Handle unhandled promise rejections
process.on('unhandledRejection', (reason, promise) => {
  logger.error('Unhandled Rejection at:', promise, 'reason:', reason)
})

// Handle uncaught exceptions
process.on('uncaughtException', (error) => {
  logger.error('Uncaught Exception:', error)
  process.exit(1)
})

// Graceful shutdown
process.on('SIGTERM', () => gracefulShutdown('SIGTERM'))
process.on('SIGINT', () => gracefulShutdown('SIGINT'))

export default app
