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
