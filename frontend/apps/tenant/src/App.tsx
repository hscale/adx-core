/**
 * ADX CORE - Tenant App
 * Main application component for the tenant management micro-frontend
 */

import React from 'react'
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import SettingsPage from './pages/SettingsPage'
import UsersPage from './pages/UsersPage'
import BillingPage from './pages/BillingPage'

// Create a client
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5 * 60 * 1000, // 5 minutes
      retry: 3,
      retryDelay: (attemptIndex) => Math.min(1000 * 2 ** attemptIndex, 30000),
    },
    mutations: {
      retry: 1,
    },
  },
})

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <div className="min-h-screen bg-gray-50">
        <Router>
          <div className="container mx-auto px-4 py-6">
            <Routes>
              {/* Default route redirects to settings */}
              <Route path="/" element={<Navigate to="/settings" replace />} />

              {/* Main settings page */}
              <Route path="/settings" element={<SettingsPage />} />

              {/* User management page */}
              <Route path="/users" element={<UsersPage />} />

              {/* Billing management page */}
              <Route path="/billing" element={<BillingPage />} />

              {/* Catch-all route */}
              <Route path="*" element={<Navigate to="/settings" replace />} />
            </Routes>
          </div>
        </Router>
      </div>

      {/* React Query Devtools */}
      {process.env.NODE_ENV === 'development' && (
        <ReactQueryDevtools initialIsOpen={false} />
      )}
    </QueryClientProvider>
  )
}

export default App
