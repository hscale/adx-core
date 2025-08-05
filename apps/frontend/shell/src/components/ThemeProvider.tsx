import React, { createContext, useContext, useEffect, useState, ReactNode } from 'react'

type Theme = 'light' | 'dark' | 'system'

interface ThemeContextType {
  theme: Theme
  setTheme: (theme: Theme) => void
  isDark: boolean
  toggleTheme: () => void
}

const ThemeContext = createContext<ThemeContextType | undefined>(undefined)

interface ThemeProviderProps {
  children: ReactNode
  defaultTheme?: Theme
}

export const ThemeProvider: React.FC<ThemeProviderProps> = ({
  children,
  defaultTheme = 'system',
}) => {
  const [theme, setThemeState] = useState<Theme>(() => {
    // Get theme from localStorage or use default
    const savedTheme = localStorage.getItem('adx-theme') as Theme
    return savedTheme || defaultTheme
  })

  const [isDark, setIsDark] = useState(false)

  // Calculate if dark theme should be applied
  const calculateIsDark = (currentTheme: Theme): boolean => {
    if (currentTheme === 'dark') return true
    if (currentTheme === 'light') return false
    // System theme - check user preference
    return window.matchMedia('(prefers-color-scheme: dark)').matches
  }

  // Update theme
  const setTheme = (newTheme: Theme) => {
    setThemeState(newTheme)
    localStorage.setItem('adx-theme', newTheme)

    const willBeDark = calculateIsDark(newTheme)
    setIsDark(willBeDark)

    // Update DOM
    updateDOM(willBeDark)

    // Log theme change
    console.log('Theme changed:', { theme: newTheme, isDark: willBeDark })
  }

  // Toggle between light and dark
  const toggleTheme = () => {
    const newTheme = isDark ? 'light' : 'dark'
    setTheme(newTheme)
  }

  // Update DOM classes and CSS variables
  const updateDOM = (dark: boolean) => {
    const root = document.documentElement

    if (dark) {
      root.classList.add('dark')
      root.setAttribute('data-theme', 'dark')
    } else {
      root.classList.remove('dark')
      root.setAttribute('data-theme', 'light')
    }

    // Update meta theme-color for mobile browsers
    const metaThemeColor = document.querySelector('meta[name="theme-color"]')
    if (metaThemeColor) {
      metaThemeColor.setAttribute('content', dark ? '#0f172a' : '#ffffff')
    } else {
      const meta = document.createElement('meta')
      meta.name = 'theme-color'
      meta.content = dark ? '#0f172a' : '#ffffff'
      document.head.appendChild(meta)
    }

    // Broadcast theme change to micro-frontends
    window.dispatchEvent(new CustomEvent('theme-changed', {
      detail: { theme, isDark: dark }
    }))
  }

  // Initialize theme on mount
  useEffect(() => {
    const initialIsDark = calculateIsDark(theme)
    setIsDark(initialIsDark)
    updateDOM(initialIsDark)
  }, [])

  // Listen for system theme changes
  useEffect(() => {
    if (theme !== 'system') return

    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')

    const handleChange = (e: MediaQueryListEvent) => {
      if (theme === 'system') {
        setIsDark(e.matches)
        updateDOM(e.matches)
      }
    }

    mediaQuery.addEventListener('change', handleChange)

    return () => {
      mediaQuery.removeEventListener('change', handleChange)
    }
  }, [theme])

  // Listen for storage changes (theme changed in another tab)
  useEffect(() => {
    const handleStorageChange = (e: StorageEvent) => {
      if (e.key === 'adx-theme' && e.newValue) {
        const newTheme = e.newValue as Theme
        setThemeState(newTheme)
        const willBeDark = calculateIsDark(newTheme)
        setIsDark(willBeDark)
        updateDOM(willBeDark)
      }
    }

    window.addEventListener('storage', handleStorageChange)

    return () => {
      window.removeEventListener('storage', handleStorageChange)
    }
  }, [])

  // Listen for theme changes from micro-frontends
  useEffect(() => {
    const handleThemeRequest = (event: CustomEvent) => {
      const { theme: requestedTheme } = event.detail
      if (requestedTheme && ['light', 'dark', 'system'].includes(requestedTheme)) {
        setTheme(requestedTheme)
      }
    }

    window.addEventListener('request-theme-change', handleThemeRequest as EventListener)

    return () => {
      window.removeEventListener('request-theme-change', handleThemeRequest as EventListener)
    }
  }, [])

  const value: ThemeContextType = {
    theme,
    setTheme,
    isDark,
    toggleTheme,
  }

  return (
    <ThemeContext.Provider value={value}>
      {children}
    </ThemeContext.Provider>
  )
}

export const useTheme = (): ThemeContextType => {
  const context = useContext(ThemeContext)
  if (context === undefined) {
    throw new Error('useTheme must be used within a ThemeProvider')
  }
  return context
}

// Theme toggle button component
export const ThemeToggle: React.FC<{ className?: string }> = ({ className = '' }) => {
  const { theme, setTheme, isDark } = useTheme()

  const handleThemeChange = () => {
    if (theme === 'system') {
      setTheme(isDark ? 'light' : 'dark')
    } else {
      setTheme(isDark ? 'light' : 'dark')
    }
  }

  return (
    <button
      onClick={handleThemeChange}
      className={`p-2 rounded-lg border border-gray-200 dark:border-gray-700 hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors ${className}`}
      title={`Switch to ${isDark ? 'light' : 'dark'} mode`}
      aria-label={`Switch to ${isDark ? 'light' : 'dark'} mode`}
    >
      {isDark ? (
        <svg
          className="w-5 h-5 text-yellow-500"
          fill="currentColor"
          viewBox="0 0 24 24"
        >
          <path d="M12 2.25a.75.75 0 01.75.75v2.25a.75.75 0 01-1.5 0V3a.75.75 0 01.75-.75zM7.5 12a4.5 4.5 0 119 0 4.5 4.5 0 01-9 0zM18.894 6.166a.75.75 0 00-1.06-1.06l-1.591 1.59a.75.75 0 101.06 1.061l1.591-1.59zM21.75 12a.75.75 0 01-.75.75h-2.25a.75.75 0 010-1.5H21a.75.75 0 01.75.75zM17.834 18.894a.75.75 0 001.06-1.06l-1.59-1.591a.75.75 0 10-1.061 1.06l1.59 1.591zM12 18a.75.75 0 01.75.75V21a.75.75 0 01-1.5 0v-2.25A.75.75 0 0112 18zM7.758 17.303a.75.75 0 00-1.061-1.06l-1.591 1.59a.75.75 0 001.06 1.061l1.591-1.59zM6 12a.75.75 0 01-.75.75H3a.75.75 0 010-1.5h2.25A.75.75 0 016 12zM6.697 7.757a.75.75 0 001.06-1.06l-1.59-1.591a.75.75 0 00-1.061 1.06l1.59 1.591z" />
        </svg>
      ) : (
        <svg
          className="w-5 h-5 text-gray-700 dark:text-gray-300"
          fill="currentColor"
          viewBox="0 0 24 24"
        >
          <path
            fillRule="evenodd"
            d="M9.528 1.718a.75.75 0 01.162.819A8.97 8.97 0 009 6a9 9 0 009 9 8.97 8.97 0 003.463-.69.75.75 0 01.981.98 10.503 10.503 0 01-9.694 6.46c-5.799 0-10.5-4.701-10.5-10.5 0-4.368 2.667-8.112 6.46-9.694a.75.75 0 01.818.162z"
            clipRule="evenodd"
          />
        </svg>
      )}
    </button>
  )
}

// System theme indicator
export const ThemeIndicator: React.FC = () => {
  const { theme, isDark } = useTheme()

  if (theme !== 'system') return null

  return (
    <span className="text-xs text-gray-500 dark:text-gray-400">
      System ({isDark ? 'Dark' : 'Light'})
    </span>
  )
}

export default ThemeProvider
