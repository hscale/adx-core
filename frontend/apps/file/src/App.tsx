/**
 * ADX CORE - File App
 * Main application component for the file management micro-frontend
 */

import React from 'react'
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import FilesPage from './pages/FilesPage'
import UploadsPage from './pages/UploadsPage'
import SharedPage from './pages/SharedPage'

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
              {/* Default route redirects to files */}
              <Route path="/" element={<Navigate to="/files" replace />} />

              {/* Main files page */}
              <Route path="/files" element={<FilesPage />} />

              {/* Uploads monitoring page */}
              <Route path="/uploads" element={<UploadsPage />} />

              {/* Shared files page */}
              <Route path="/shared" element={<SharedPage />} />

              {/* Catch-all route */}
              <Route path="*" element={<Navigate to="/files" replace />} />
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
