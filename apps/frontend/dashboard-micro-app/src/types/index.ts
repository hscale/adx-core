// Dashboard Micro-Frontend Types

export interface DashboardState {
  isLoading: boolean
  error: string | null
}

export interface DashboardConfig {
  apiUrl: string
  features: {
    [key: string]: boolean
  }
}

// Add your domain-specific types here
