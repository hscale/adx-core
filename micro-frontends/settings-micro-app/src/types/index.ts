// Settings Micro-Frontend Types

export interface SettingsState {
  isLoading: boolean
  error: string | null
}

export interface SettingsConfig {
  apiUrl: string
  features: {
    [key: string]: boolean
  }
}

// Add your domain-specific types here
