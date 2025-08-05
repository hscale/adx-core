import React from 'react'

export const HomePage: React.FC = () => {
  return (
    <div className="container mx-auto px-4 py-8">
      <h1 className="text-3xl font-bold text-gray-900 mb-6">
        Dashboard Micro-Frontend
      </h1>
      <p className="text-gray-600">
        Welcome to the dashboard micro-frontend. This is running on port 3006.
      </p>
      <div className="mt-8 p-4 bg-blue-50 border border-blue-200 rounded-md">
        <h2 className="text-lg font-semibold text-blue-900 mb-2">
          Development Status
        </h2>
        <ul className="text-blue-800 space-y-1">
          <li>✅ Micro-frontend structure created</li>
          <li>✅ Module Federation configured</li>
          <li>✅ TypeScript setup complete</li>
          <li>🔄 Ready for feature development</li>
        </ul>
      </div>
    </div>
  )
}
