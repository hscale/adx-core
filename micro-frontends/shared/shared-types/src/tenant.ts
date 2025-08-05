export interface Tenant {
  id: string
  name: string
  domain: string
  settings: TenantSettings
  createdAt: string
  updatedAt: string
}

export interface TenantSettings {
  branding: BrandingSettings
  features: FeatureSettings
  security: SecuritySettings
}

export interface BrandingSettings {
  logo?: string
  primaryColor: string
  secondaryColor: string
  favicon?: string
}

export interface FeatureSettings {
  fileManagement: boolean
  workflowEngine: boolean
  analytics: boolean
  apiAccess: boolean
}

export interface SecuritySettings {
  mfaRequired: boolean
  passwordPolicy: PasswordPolicy
  sessionTimeout: number
}

export interface PasswordPolicy {
  minLength: number
  requireUppercase: boolean
  requireLowercase: boolean
  requireNumbers: boolean
  requireSymbols: boolean
}
