import React from 'react'
import { Link } from 'react-router-dom'
import { cn, Button } from '@adx-core/ui-components'
import { useAuth } from '../../stores/authStore'
import { UserMenu } from './UserMenu'
import { TenantSwitcher } from './TenantSwitcher'
import { Menu, Bell, Search } from 'lucide-react'

interface HeaderProps {
  onMenuClick: () => void
  className?: string
}

/**
 * Application header component
 * Contains branding, navigation, search, notifications, and user controls
 */
export const Header: React.FC<HeaderProps> = ({ onMenuClick, className }) => {
  const { user, currentTenant, isAuthenticated } = useAuth()

  if (!isAuthenticated) {
    return null
  }

  return (
    <header className={cn('bg-white border-b border-gray-200 shadow-sm', className)}>
      <div className="flex items-center justify-between h-16 px-4 sm:px-6 lg:px-8">
        {/* Left section - Logo and menu */}
        <div className="flex items-center space-x-4">
          {/* Mobile menu button */}
          <Button
            variant="ghost"
            size="icon"
            onClick={onMenuClick}
            className="lg:hidden"
            aria-label="Open menu"
          >
            <Menu className="h-5 w-5" />
          </Button>

          {/* Logo */}
          <Link to="/" className="flex items-center space-x-2">
            <div className="w-8 h-8 bg-blue-600 rounded-lg flex items-center justify-center">
              <span className="text-white font-bold text-sm">ADX</span>
            </div>
            <span className="hidden sm:block text-xl font-semibold text-gray-900">
              ADX CORE
            </span>
          </Link>

          {/* Tenant switcher */}
          {currentTenant && (
            <div className="hidden md:block">
              <TenantSwitcher />
            </div>
          )}
        </div>

        {/* Center section - Search */}
        <div className="flex-1 max-w-lg mx-4">
          <div className="relative">
            <div className="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none">
              <Search className="h-4 w-4 text-gray-400" />
            </div>
            <input
              type="text"
              placeholder="Search workflows, files, or users..."
              className="block w-full pl-10 pr-3 py-2 border border-gray-300 rounded-md leading-5 bg-white placeholder-gray-500 focus:outline-none focus:placeholder-gray-400 focus:ring-1 focus:ring-blue-500 focus:border-blue-500 sm:text-sm"
            />
          </div>
        </div>

        {/* Right section - Notifications and user menu */}
        <div className="flex items-center space-x-3">
          {/* Notifications */}
          <Button
            variant="ghost"
            size="icon"
            className="relative"
            aria-label="Notifications"
          >
            <Bell className="h-5 w-5" />
            {/* Notification badge */}
            <span className="absolute -top-1 -right-1 h-4 w-4 bg-red-500 text-white text-xs rounded-full flex items-center justify-center">
              3
            </span>
          </Button>

          {/* User menu */}
          {user && <UserMenu user={user} />}
        </div>
      </div>

      {/* Mobile tenant switcher */}
      {currentTenant && (
        <div className="md:hidden border-t border-gray-200 px-4 py-2">
          <TenantSwitcher />
        </div>
      )}
    </header>
  )
}

export default Header
