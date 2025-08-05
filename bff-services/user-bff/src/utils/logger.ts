import winston from 'winston'

const { combine, timestamp, errors, json, printf, colorize } = winston.format

// Custom format for development
const devFormat = printf(({ level, message, timestamp, stack, ...meta }) => {
  const metaStr = Object.keys(meta).length ? JSON.stringify(meta, null, 2) : ''
  const stackStr = stack ? `\n${stack}` : ''
  return `${timestamp} [${level}]: ${message}${stackStr}${metaStr ? `\n${metaStr}` : ''}`
})

// Create logger instance
export const logger = winston.createLogger({
  level: process.env.LOG_LEVEL || 'info',
  format: combine(
    timestamp(),
    errors({ stack: true }),
    process.env.NODE_ENV === 'production' ? json() : combine(colorize(), devFormat)
  ),
  defaultMeta: {
    service: 'auth-bff',
    environment: process.env.NODE_ENV || 'development'
  },
  transports: [
    // Console transport
    new winston.transports.Console({
      handleExceptions: true,
      handleRejections: true
    })
  ]
})

// Add file transport in production
if (process.env.NODE_ENV === 'production') {
  logger.add(new winston.transports.File({
    filename: 'logs/auth-bff-error.log',
    level: 'error',
    maxsize: 5242880, // 5MB
    maxFiles: 5
  }))

  logger.add(new winston.transports.File({
    filename: 'logs/auth-bff-combined.log',
    maxsize: 5242880, // 5MB
    maxFiles: 5
  }))
}

// Helper functions for structured logging
export const logError = (message: string, error?: any, meta?: any) => {
  logger.error(message, { error: error?.message || error, stack: error?.stack, ...meta })
}

export const logInfo = (message: string, meta?: any) => {
  logger.info(message, meta)
}

export const logWarn = (message: string, meta?: any) => {
  logger.warn(message, meta)
}

export const logDebug = (message: string, meta?: any) => {
  logger.debug(message, meta)
}

// Request logging helper
export const logRequest = (req: any, message?: string) => {
  logger.info(message || 'Request received', {
    method: req.method,
    url: req.originalUrl,
    ip: req.ip,
    userAgent: req.get('User-Agent'),
    correlationId: req.headers['x-correlation-id']
  })
}

// Response logging helper
export const logResponse = (req: any, res: any, responseTime?: number) => {
  logger.info('Request completed', {
    method: req.method,
    url: req.originalUrl,
    statusCode: res.statusCode,
    responseTime: responseTime ? `${responseTime}ms` : undefined,
    correlationId: req.headers['x-correlation-id']
  })
}

export default logger
