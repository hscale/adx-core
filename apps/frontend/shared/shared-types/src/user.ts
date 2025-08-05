export interface User {
  id: string
  email: string
  firstName: string
  lastName: string
  roles: string[]
  tenantId: string
  preferences: UserPreferences
  createdAt: string
  updatedAt: string
}

export interface UserPreferences {
  theme: 'light' | 'dark' | 'system'
  language: string
  timezone: string
  notifications: NotificationPreferences
}

export interface NotificationPreferences {
  email: boolean
  push: boolean
  inApp: boolean
  frequency: 'immediate' | 'hourly' | 'daily' | 'weekly'
}
