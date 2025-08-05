import React from 'react'
import ReactDOM from 'react-dom/client'
import { BrowserRouter } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import App from './App.simple'
import { ErrorBoundary } from './components/ErrorBoundary'
import { ThemeProvider } from './components/ThemeProvider'
// import { GlobalStateProvider } from '@adx-core/global-state'
// import { EventBusProvider } from '@adx-core/event-bus'
// import { MonitoringProvider } from '@adx-core/monitoring'
import './index.css'

// Create QueryClient with optimized settings
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5 * 60 * 1000, // 5 minutes
      gcTime: 10 * 60 * 1000, // 10 minutes (formerly cacheTime)
      retry: (failureCount, error: any) => {
        // Don't retry on 4xx errors except 408, 429
        if (error?.status >= 400 && error?.status < 500 && ![408, 429].includes(error?.status)) {
          return false
        }
        return failureCount < 3
      },
      refetchOnWindowFocus: false,
      refetchOnMount: true,
    },
    mutations: {
      retry: 1,
    },
  },
})

// Initialize performance monitoring
const initializeMonitoring = () => {
  // Track micro-frontend loading
  const trackMicroFrontendLoad = (name: string, loadTime: number) => {
    console.log('Micro-frontend loaded:', { name, loadTime })
  }

  // Listen for micro-frontend events
  window.addEventListener('microfrontend-loaded', (event: any) => {
    trackMicroFrontendLoad(event.detail.name, event.detail.loadTime)
  })

  window.addEventListener('microfrontend-error', (event: any) => {
    console.error(`Micro-frontend error: ${event.detail.microfrontend}`, event.detail.error)
  })
}

// Initialize application
const initializeApp = async () => {
  try {
    // Initialize monitoring
    initializeMonitoring()

    // Hide loading overlay
    const loadingOverlay = document.getElementById('loading-overlay')
    const root = document.getElementById('root')

    if (loadingOverlay) {
      loadingOverlay.style.opacity = '0'
      setTimeout(() => {
        loadingOverlay.style.display = 'none'
        document.body.classList.remove('loading')
      }, 300)
    }

    // Show root container
    if (root) {
      root.style.display = 'block'
    }

    // Log app initialization
    console.log('App initialized successfully')

  } catch (error) {
    console.error('Failed to initialize app:', error)

    // Show error fallback
    const loadingOverlay = document.getElementById('loading-overlay')
    const errorFallback = document.getElementById('error-fallback')
    const root = document.getElementById('root')

    if (loadingOverlay) loadingOverlay.style.display = 'none'
    if (root) root.style.display = 'none'
    if (errorFallback) errorFallback.style.display = 'block'

    document.body.classList.remove('loading')
  }
}

// Render application
const rootElement = document.getElementById('root')
if (!rootElement) {
  throw new Error('Root element not found')
}

const root = ReactDOM.createRoot(rootElement)

root.render(
  <React.StrictMode>
    <ErrorBoundary>
      <BrowserRouter>
        <QueryClientProvider client={queryClient}>
          <ThemeProvider>
            <App />
            {process.env.NODE_ENV === 'development' && (
              <ReactQueryDevtools
                initialIsOpen={false}
                position="bottom-right"
              />
            )}
          </ThemeProvider>
        </QueryClientProvider>
      </BrowserRouter>
    </ErrorBoundary>
  </React.StrictMode>
)

// Initialize the app
initializeApp()

// Hot module replacement
if (import.meta.hot) {
  import.meta.hot.accept()
}
