import React from 'react'
import { RouteObject } from 'react-router-dom'
import { HomePage } from './pages/HomePage'

export const dashboardRoutes: RouteObject[] = [
  {
    path: '/',
    element: <HomePage />,
  },
]

export default dashboardRoutes
