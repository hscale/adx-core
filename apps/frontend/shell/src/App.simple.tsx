import React, { Suspense } from 'react'
import { Routes, Route, Navigate, useLocation } from 'react-router-dom'
import { LoadingSpinner } from './components/LoadingSpinner'

// Simple fallback components for testing
const SimpleDashboard = () => (
  <div className="p-8">
    <h1 className="text-2xl font-bold text-gray-900 dark:text-white mb-4">
      Dashboard
    </h1>
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
      <div className="card">
        <div className="card-content">
          <h2 className="text-lg font-semibold mb-2">Welcome to ADX CORE</h2>
          <p className="text-gray-600 dark:text-gray-300">
            Shell micro-frontend is running successfully!
          </p>
        </div>
      </div>
      <div className="card">
        <div className="card-content">
          <h2 className="text-lg font-semibold mb-2">System Status</h2>
          <div className="flex items-center space-x-2">
            <div className="w-3 h-3 bg-green-500 rounded-full"></div>
            <span className="text-sm text-gray-600 dark:text-gray-300">
              All systems operational
            </span>
          </div>
        </div>
      </div>
      <div className="card">
        <div className="card-content">
          <h2 className="text-lg font-semibold mb-2">Quick Stats</h2>
          <div className="space-y-2">
            <div className="flex justify-between">
              <span className="text-sm text-gray-600 dark:text-gray-300">Active Users</span>
              <span className="text-sm font-medium">42</span>
            </div>
            <div className="flex justify-between">
              <span className="text-sm text-gray-600 dark:text-gray-300">Micro-frontends</span>
              <span className="text-sm font-medium">8</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
)

const SimpleAuth = () => (
  <div className="min-h-screen flex items-center justify-center bg-gray-50 dark:bg-gray-900">
    <div className="max-w-md w-full space-y-8">
      <div>
        <h2 className="mt-6 text-center text-3xl font-extrabold text-gray-900 dark:text-white">
          Sign in to ADX CORE
        </h2>
      </div>
      <div className="mt-8 space-y-6">
        <div className="rounded-md shadow-sm -space-y-px">
          <input
            type="email"
            placeholder="Email address"
            className="form-input rounded-t-md"
          />
          <input
            type="password"
            placeholder="Password"
            className="form-input rounded-b-md"
          />
        </div>
        <div>
          <button
            onClick={() => window.location.href = '/dashboard'}
            className="btn btn-primary w-full"
          >
            Sign in
          </button>
        </div>
      </div>
    </div>
  </div>
)

const SimpleLayout: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const location = useLocation()

  return (
    <div className="flex h-screen bg-gray-50 dark:bg-gray-900">
      {/* Sidebar */}
      <div className="hidden lg:flex lg:w-64 lg:flex-col lg:fixed lg:inset-y-0">
        <div className="flex-1 flex flex-col min-h-0 bg-white dark:bg-gray-800 border-r border-gray-200 dark:border-gray-700">
          {/* Logo */}
          <div className="flex items-center h-16 flex-shrink-0 px-4 bg-blue-600">
            <div className="flex items-center space-x-2">
              <div className="w-8 h-8 bg-white rounded-lg flex items-center justify-center">
                <span className="text-blue-600 font-bold text-lg">A</span>
              </div>
              <span className="text-white font-semibold text-lg">ADX CORE</span>
            </div>
          </div>

          {/* Navigation */}
          <nav className="mt-5 flex-1 px-2 py-4 space-y-1">
            <a
              href="/dashboard"
              className={`nav-link ${location.pathname.startsWith('/dashboard') ? 'active' : ''}`}
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2H5a2 2 0 00-2-2z" />
              </svg>
              <span className="ml-3">Dashboard</span>
            </a>
            <a
              href="#"
              className="nav-link"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197m13.5-9a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0z" />
              </svg>
              <span className="ml-3">Users</span>
            </a>
            <a
              href="#"
              className="nav-link"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
              </svg>
              <span className="ml-3">Files</span>
            </a>
          </nav>
        </div>
      </div>

      {/* Main content */}
      <div className="lg:pl-64 flex flex-col flex-1">
        {/* Top bar */}
        <div className="sticky top-0 z-10 flex-shrink-0 flex h-16 bg-white dark:bg-gray-800 shadow border-b border-gray-200 dark:border-gray-700">
          <div className="flex-1 px-4 flex justify-between">
            <div className="flex-1 flex">
              <div className="flex items-center">
                <h1 className="text-lg font-semibold text-gray-900 dark:text-white">
                  {location.pathname === '/dashboard' && 'Dashboard'}
                  {location.pathname === '/' && 'Home'}
                </h1>
              </div>
            </div>
            <div className="ml-4 flex items-center md:ml-6">
              <button className="bg-white dark:bg-gray-800 p-1 rounded-full text-gray-400 hover:text-gray-500 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500">
                <svg className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 17h5l-5 5v-5zM10.007 2.104a3 3 0 00-3.595 2.143L5.09 9.484a1 1 0 01-.48.832L2 12l2.61 1.684a1 1 0 01.48.832l1.322 5.237a3 3 0 003.595 2.143M13.5 9H21l-7.5 7.5V9z" />
                </svg>
              </button>
              <div className="ml-3 relative">
                <div className="flex items-center">
                  <div className="w-8 h-8 bg-blue-500 rounded-full flex items-center justify-center">
                    <span className="text-white text-sm font-medium">U</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        {/* Page content */}
        <main className="flex-1 overflow-y-auto">
          {children}
        </main>
      </div>
    </div>
  )
}

const App: React.FC = () => {
  const location = useLocation()

  // Check if on auth route
  if (location.pathname.startsWith('/auth')) {
    return <SimpleAuth />
  }

  // Redirect root to dashboard
  if (location.pathname === '/') {
    return <Navigate to="/dashboard" replace />
  }

  return (
    <SimpleLayout>
      <Routes>
        <Route path="/dashboard/*" element={<SimpleDashboard />} />
        <Route path="/auth/*" element={<SimpleAuth />} />
        <Route path="*" element={
          <div className="min-h-screen flex items-center justify-center">
            <div className="text-center">
              <h1 className="text-4xl font-bold text-gray-900 dark:text-white mb-4">404</h1>
              <p className="text-gray-600 dark:text-gray-300 mb-8">Page not found</p>
              <button
                onClick={() => window.location.href = '/dashboard'}
                className="btn btn-primary"
              >
                Go to Dashboard
              </button>
            </div>
          </div>
        } />
      </Routes>
    </SimpleLayout>
  )
}

export default App
