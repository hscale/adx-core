/**
 * ADX CORE - Workflow App
 * Main application component for the workflow micro-frontend
 */

import React from 'react'
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import WorkflowsPage from './pages/WorkflowsPage'
import ExecutionsPage from './pages/ExecutionsPage'
import TemplatesPage from './pages/TemplatesPage'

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
              {/* Default route redirects to workflows */}
              <Route path="/" element={<Navigate to="/workflows" replace />} />

              {/* Main workflows page */}
              <Route path="/workflows" element={<WorkflowsPage />} />

              {/* Executions monitoring page */}
              <Route path="/executions" element={<ExecutionsPage />} />

              {/* Templates management page */}
              <Route path="/templates" element={<TemplatesPage />} />

              {/* Catch-all route */}
              <Route path="*" element={<Navigate to="/workflows" replace />} />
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
