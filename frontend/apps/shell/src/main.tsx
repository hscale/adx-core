import React from 'react'
import ReactDOM from 'react-dom/client'
import App from './App'
import './index.css'

/**
 * ADX CORE - Shell Application Entry Point
 *
 * This is the main entry point for the shell application that serves as the
 * Module Federation host for all micro-frontends in the ADX CORE platform.
 */

// Get the root element
const rootElement = document.getElementById('root')

if (!rootElement) {
  throw new Error('Root element not found. Make sure there is an element with id="root" in your HTML.')
}

// Create React root and render the app
const root = ReactDOM.createRoot(rootElement)

root.render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
)

// Enable hot module replacement in development
if (import.meta.hot) {
  import.meta.hot.accept()
}

// Service worker registration for PWA capabilities (optional)
if ('serviceWorker' in navigator && import.meta.env.PROD) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js')
      .then((registration) => {
        console.log('SW registered: ', registration)
      })
      .catch((registrationError) => {
        console.log('SW registration failed: ', registrationError)
      })
  })
}

// Global error handlers for better error reporting
window.addEventListener('error', (event) => {
  console.error('Global error:', event.error)
  // In production, you might want to send this to an error reporting service
})

window.addEventListener('unhandledrejection', (event) => {
  console.error('Unhandled promise rejection:', event.reason)
  // In production, you might want to send this to an error reporting service
})

// Performance monitoring (development only)
if (import.meta.env.DEV) {
  // Log initial load performance
  window.addEventListener('load', () => {
    const navigation = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming
    console.log('Performance metrics:', {
      loadTime: navigation.loadEventEnd - navigation.loadEventStart,
      domContentLoaded: navigation.domContentLoadedEventEnd - navigation.domContentLoadedEventStart,
      networkTime: navigation.responseEnd - navigation.requestStart,
    })
  })
}
