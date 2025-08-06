/**
 * ADX CORE - Tenant Settings Page
 * Main page for tenant configuration and settings management
 */

import React, { useState } from 'react'
import { Save, Settings, Users, CreditCard, Zap, Shield, Globe, Database } from 'lucide-react'
import { Button, Card, Input } from '@adx-core/ui-components'
import * as Tabs from '@radix-ui/react-tabs'
import * as Switch from '@radix-ui/react-switch'

export function SettingsPage() {
  const [activeTab, setActiveTab] = useState('general')
  const [settings, setSettings] = useState({
    tenantName: 'Acme Corporation',
    subdomain: 'acme',
    timezone: 'UTC',
    language: 'en',
    dateFormat: 'MM/DD/YYYY',
    currency: 'USD',
    enableNotifications: true,
    enableAuditLog: true,
    enableSSO: false,
    enableMFA: true,
    dataRetention: 365,
    maxUsers: 100,
    maxStorage: 1000
  })

  const handleSettingChange = (key: string, value: any) => {
    setSettings(prev => ({
      ...prev,
      [key]: value
    }))
  }

  const handleSave = () => {
    console.log('Saving settings:', settings)
  }

  return (
    <div className="space-y-6">
      {/* Page Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Tenant Settings</h1>
          <p className="text-gray-600">Manage your organization settings and configuration</p>
        </div>
        <Button onClick={handleSave}>
          <Save className="h-4 w-4 mr-2" />
          Save Changes
        </Button>
      </div>

      {/* Settings Overview Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Active Users</p>
              <p className="text-2xl font-semibold">45</p>
            </div>
            <Users className="h-8 w-8 text-blue-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Storage Used</p>
              <p className="text-2xl font-semibold">67%</p>
            </div>
            <Database className="h-8 w-8 text-green-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">API Calls</p>
              <p className="text-2xl font-semibold">12.3K</p>
            </div>
            <Zap className="h-8 w-8 text-purple-500" />
          </div>
        </Card>

        <Card className="p-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm text-gray-600">Plan</p>
              <p className="text-2xl font-semibold">Pro</p>
            </div>
            <CreditCard className="h-8 w-8 text-orange-500" />
          </div>
        </Card>
      </div>

      {/* Settings Tabs */}
      <Tabs.Root value={activeTab} onValueChange={setActiveTab}>
        <Tabs.List className="flex border-b">
          <Tabs.Trigger
            value="general"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            <Settings className="h-4 w-4 mr-2" />
            General
          </Tabs.Trigger>
          <Tabs.Trigger
            value="security"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            <Shield className="h-4 w-4 mr-2" />
            Security
          </Tabs.Trigger>
          <Tabs.Trigger
            value="integrations"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            <Globe className="h-4 w-4 mr-2" />
            Integrations
          </Tabs.Trigger>
        </Tabs.List>

        {/* General Settings */}
        <Tabs.Content value="general" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">Organization Details</h3>
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Tenant Name
                  </label>
                  <Input
                    value={settings.tenantName}
                    onChange={(e) => handleSettingChange('tenantName', e.target.value)}
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Subdomain
                  </label>
                  <Input
                    value={settings.subdomain}
                    onChange={(e) => handleSettingChange('subdomain', e.target.value)}
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Timezone
                  </label>
                  <select
                    className="w-full p-2 border rounded-md"
                    value={settings.timezone}
                    onChange={(e) => handleSettingChange('timezone', e.target.value)}
                  >
                    <option value="UTC">UTC</option>
                    <option value="EST">Eastern Time</option>
                    <option value="PST">Pacific Time</option>
                    <option value="CET">Central European Time</option>
                  </select>
                </div>
              </div>
            </Card>

            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">Localization</h3>
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Language
                  </label>
                  <select
                    className="w-full p-2 border rounded-md"
                    value={settings.language}
                    onChange={(e) => handleSettingChange('language', e.target.value)}
                  >
                    <option value="en">English</option>
                    <option value="es">Spanish</option>
                    <option value="fr">French</option>
                    <option value="de">German</option>
                  </select>
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Date Format
                  </label>
                  <select
                    className="w-full p-2 border rounded-md"
                    value={settings.dateFormat}
                    onChange={(e) => handleSettingChange('dateFormat', e.target.value)}
                  >
                    <option value="MM/DD/YYYY">MM/DD/YYYY</option>
                    <option value="DD/MM/YYYY">DD/MM/YYYY</option>
                    <option value="YYYY-MM-DD">YYYY-MM-DD</option>
                  </select>
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Currency
                  </label>
                  <select
                    className="w-full p-2 border rounded-md"
                    value={settings.currency}
                    onChange={(e) => handleSettingChange('currency', e.target.value)}
                  >
                    <option value="USD">USD - US Dollar</option>
                    <option value="EUR">EUR - Euro</option>
                    <option value="GBP">GBP - British Pound</option>
                    <option value="JPY">JPY - Japanese Yen</option>
                  </select>
                </div>
              </div>
            </Card>
          </div>
        </Tabs.Content>

        {/* Security Settings */}
        <Tabs.Content value="security" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">Authentication</h3>
              <div className="space-y-6">
                <div className="flex items-center justify-between">
                  <div>
                    <h4 className="text-sm font-medium text-gray-900">Multi-Factor Authentication</h4>
                    <p className="text-sm text-gray-500">Require MFA for all users</p>
                  </div>
                  <Switch.Root
                    checked={settings.enableMFA}
                    onCheckedChange={(checked) => handleSettingChange('enableMFA', checked)}
                    className="w-11 h-6 bg-gray-200 rounded-full data-[state=checked]:bg-blue-600"
                  >
                    <Switch.Thumb className="block w-5 h-5 bg-white rounded-full transition-transform data-[state=checked]:translate-x-5" />
                  </Switch.Root>
                </div>

                <div className="flex items-center justify-between">
                  <div>
                    <h4 className="text-sm font-medium text-gray-900">Single Sign-On</h4>
                    <p className="text-sm text-gray-500">Enable SSO authentication</p>
                  </div>
                  <Switch.Root
                    checked={settings.enableSSO}
                    onCheckedChange={(checked) => handleSettingChange('enableSSO', checked)}
                    className="w-11 h-6 bg-gray-200 rounded-full data-[state=checked]:bg-blue-600"
                  >
                    <Switch.Thumb className="block w-5 h-5 bg-white rounded-full transition-transform data-[state=checked]:translate-x-5" />
                  </Switch.Root>
                </div>

                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Password Policy
                  </label>
                  <select className="w-full p-2 border rounded-md">
                    <option>Standard (8+ characters)</option>
                    <option>Strong (12+ characters, mixed case, numbers, symbols)</option>
                    <option>Enterprise (16+ characters, complex requirements)</option>
                  </select>
                </div>
              </div>
            </Card>

            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">Data & Privacy</h3>
              <div className="space-y-6">
                <div className="flex items-center justify-between">
                  <div>
                    <h4 className="text-sm font-medium text-gray-900">Audit Logging</h4>
                    <p className="text-sm text-gray-500">Track all user activities</p>
                  </div>
                  <Switch.Root
                    checked={settings.enableAuditLog}
                    onCheckedChange={(checked) => handleSettingChange('enableAuditLog', checked)}
                    className="w-11 h-6 bg-gray-200 rounded-full data-[state=checked]:bg-blue-600"
                  >
                    <Switch.Thumb className="block w-5 h-5 bg-white rounded-full transition-transform data-[state=checked]:translate-x-5" />
                  </Switch.Root>
                </div>

                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Data Retention (days)
                  </label>
                  <Input
                    type="number"
                    value={settings.dataRetention}
                    onChange={(e) => handleSettingChange('dataRetention', parseInt(e.target.value))}
                  />
                </div>

                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Data Location
                  </label>
                  <select className="w-full p-2 border rounded-md">
                    <option>United States</option>
                    <option>European Union</option>
                    <option>Asia Pacific</option>
                    <option>Custom</option>
                  </select>
                </div>
              </div>
            </Card>
          </div>
        </Tabs.Content>

        {/* Integrations */}
        <Tabs.Content value="integrations" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">External Services</h3>
              <div className="space-y-4">
                <div className="flex items-center justify-between p-3 border rounded-lg">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 bg-blue-100 rounded-lg flex items-center justify-center">
                      <Globe className="h-5 w-5 text-blue-600" />
                    </div>
                    <div>
                      <h4 className="font-medium">Slack Integration</h4>
                      <p className="text-sm text-gray-500">Send notifications to Slack</p>
                    </div>
                  </div>
                  <Button variant="outline" size="sm">Configure</Button>
                </div>

                <div className="flex items-center justify-between p-3 border rounded-lg">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 bg-green-100 rounded-lg flex items-center justify-center">
                      <Database className="h-5 w-5 text-green-600" />
                    </div>
                    <div>
                      <h4 className="font-medium">Database Backup</h4>
                      <p className="text-sm text-gray-500">Automated backup to cloud storage</p>
                    </div>
                  </div>
                  <Button variant="outline" size="sm">Configure</Button>
                </div>

                <div className="flex items-center justify-between p-3 border rounded-lg">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 bg-purple-100 rounded-lg flex items-center justify-center">
                      <Zap className="h-5 w-5 text-purple-600" />
                    </div>
                    <div>
                      <h4 className="font-medium">Webhooks</h4>
                      <p className="text-sm text-gray-500">Real-time event notifications</p>
                    </div>
                  </div>
                  <Button variant="outline" size="sm">Configure</Button>
                </div>
              </div>
            </Card>

            <Card className="p-6">
              <h3 className="text-lg font-medium mb-4">API Configuration</h3>
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    API Rate Limit (requests/hour)
                  </label>
                  <Input type="number" defaultValue="1000" />
                </div>

                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Webhook URL
                  </label>
                  <Input placeholder="https://your-domain.com/webhook" />
                </div>

                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    API Key
                  </label>
                  <div className="flex gap-2">
                    <Input
                      type="password"
                      value="••••••••••••••••"
                      readOnly
                      className="flex-1"
                    />
                    <Button variant="outline">Regenerate</Button>
                  </div>
                </div>

                <div className="flex items-center justify-between">
                  <div>
                    <h4 className="text-sm font-medium text-gray-900">API Access</h4>
                    <p className="text-sm text-gray-500">Enable external API access</p>
                  </div>
                  <Switch.Root
                    defaultChecked
                    className="w-11 h-6 bg-gray-200 rounded-full data-[state=checked]:bg-blue-600"
                  >
                    <Switch.Thumb className="block w-5 h-5 bg-white rounded-full transition-transform data-[state=checked]:translate-x-5" />
                  </Switch.Root>
                </div>
              </div>
            </Card>
          </div>
        </Tabs.Content>
      </Tabs.Root>
    </div>
  )
}

export default SettingsPage
