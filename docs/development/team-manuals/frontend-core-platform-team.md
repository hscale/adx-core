# Frontend Core Platform Team Manual

## Team Objective

**Primary Goal**: Implement the foundational frontend architecture including the shell application, shared UI component library, module federation system, and core platform services that enable seamless micro-frontend integration and consistent user experience across the ADX CORE platform.

## Required Components

### Shell Application
- **Module federation host**: Main application shell with micro-frontend loading capabilities
- **Global navigation**: Unified navigation system with role-based menu visibility
- **Global state management**: Shared state for user context, tenant context, and feature flags
- **Event bus system**: Cross-micro-frontend communication infrastructure
- **Error boundaries**: Graceful error handling with user-friendly fallbacks
- **Loading system**: Consistent loading states and progress indicators

### UI Component Library
- **Design system**: Complete component library with design tokens and theming
- **Data components**: Advanced data tables, charts, and visualization components
- **Form components**: Dynamic form builder with validation and conditional logic
- **Layout components**: Responsive layouts, grids, and container systems
- **Interactive components**: Modals, tooltips, notifications, and overlays
- **Accessibility**: WCAG 2.1 compliant components with screen reader support

### Shared Services
- **API client library**: Type-safe API clients with error handling and caching
- **Authentication hooks**: Shared authentication state and utilities
- **Theme system**: Dark/light mode with tenant branding support
- **Monitoring integration**: User experience tracking and performance monitoring
- **Internationalization**: Multi-language support infrastructure

## Code Guidelines

### Architecture Principles
- **Module Federation**: Use Webpack Module Federation for micro-frontend architecture
- **Component-driven development**: Build reusable, composable components
- **Type safety**: Comprehensive TypeScript usage with strict type checking
- **Performance first**: Optimize for Core Web Vitals and user experience
- **Accessibility first**: WCAG 2.1 AA compliance for all components
- **Mobile responsive**: Mobile-first responsive design approach

### Technology Stack
- **Framework**: React 18 with TypeScript and strict mode
- **Build Tool**: Vite with Module Federation plugin
- **State Management**: Zustand for global state, React Query for server state
- **Styling**: Tailwind CSS with CSS-in-JS for component-specific styles
- **Testing**: Vitest, React Testing Library, Storybook for component testing
- **Bundler**: Webpack Module Federation for micro-frontend orchestration

### Coding Standards
```tsx
// Component structure pattern
interface ButtonProps {
  variant?: 'primary' | 'secondary' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  disabled?: boolean;
  loading?: boolean;
  children: React.ReactNode;
  onClick?: (event: React.MouseEvent<HTMLButtonElement>) => void;
  'aria-label'?: string;
}

export const Button: React.FC<ButtonProps> = ({
  variant = 'primary',
  size = 'md',
  disabled = false,
  loading = false,
  children,
  onClick,
  'aria-label': ariaLabel,
  ...props
}) => {
  const baseClasses = 'inline-flex items-center justify-center font-medium rounded-md transition-colors focus:outline-none focus:ring-2 focus:ring-offset-2';
  const variantClasses = {
    primary: 'bg-blue-600 text-white hover:bg-blue-700 focus:ring-blue-500',
    secondary: 'bg-gray-200 text-gray-900 hover:bg-gray-300 focus:ring-gray-500',
    danger: 'bg-red-600 text-white hover:bg-red-700 focus:ring-red-500',
  };
  const sizeClasses = {
    sm: 'px-3 py-2 text-sm',
    md: 'px-4 py-2 text-base',
    lg: 'px-6 py-3 text-lg',
  };

  return (
    <button
      className={cn(
        baseClasses,
        variantClasses[variant],
        sizeClasses[size],
        disabled && 'opacity-50 cursor-not-allowed',
        loading && 'cursor-wait'
      )}
      disabled={disabled || loading}
      onClick={onClick}
      aria-label={ariaLabel}
      {...props}
    >
      {loading && <LoadingSpinner size="sm" className="mr-2" />}
      {children}
    </button>
  );
};

// Export with proper types
export type { ButtonProps };
```

### State Management Patterns
```tsx
// Zustand store pattern
interface UserStore {
  user: User | null;
  tenant: Tenant | null;
  permissions: string[];
  setUser: (user: User) => void;
  setTenant: (tenant: Tenant) => void;
  clearUser: () => void;
  hasPermission: (permission: string) => boolean;
}

export const useUserStore = create<UserStore>((set, get) => ({
  user: null,
  tenant: null,
  permissions: [],
  
  setUser: (user) => set({ user, permissions: user.permissions }),
  setTenant: (tenant) => set({ tenant }),
  clearUser: () => set({ user: null, tenant: null, permissions: [] }),
  
  hasPermission: (permission) => {
    const { permissions } = get();
    return permissions.includes(permission) || permissions.includes('admin');
  },
}));

// React Query pattern for server state
export const useUserProfile = (userId: string) => {
  return useQuery({
    queryKey: ['user', 'profile', userId],
    queryFn: () => userApi.getProfile(userId),
    staleTime: 5 * 60 * 1000, // 5 minutes
    retry: 3,
    retryDelay: (attemptIndex) => Math.min(1000 * 2 ** attemptIndex, 30000),
  });
};
```

## File Paths

### Shell Application Structure
```
frontend/apps/shell/
├── src/
│   ├── components/
│   │   ├── Layout/
│   │   │   ├── ShellLayout.tsx          # Main shell layout component
│   │   │   ├── Navigation.tsx           # Global navigation component
│   │   │   ├── Sidebar.tsx              # Collapsible sidebar navigation
│   │   │   ├── Header.tsx               # Application header with user menu
│   │   │   └── Footer.tsx               # Application footer
│   │   ├── MicroFrontend/
│   │   │   ├── MicroFrontendLoader.tsx  # Dynamic micro-frontend loader
│   │   │   ├── ErrorBoundary.tsx        # Micro-frontend error boundary
│   │   │   ├── LoadingFallback.tsx      # Loading state component
│   │   │   └── MicroFrontendRouter.tsx  # Routing for micro-frontends
│   │   ├── Common/
│   │   │   ├── LoadingSpinner.tsx       # Global loading spinner
│   │   │   ├── ErrorFallback.tsx        # Global error fallback
│   │   │   ├── NotificationCenter.tsx   # Global notifications
│   │   │   └── ThemeProvider.tsx        # Theme context provider
│   │   └── ProtectedRoute.tsx           # Authentication guard component
│   ├── hooks/
│   │   ├── useAuth.ts                   # Authentication hook
│   │   ├── useFeatureFlags.ts           # Feature flag hook
│   │   ├── useTheme.ts                  # Theme management hook
│   │   ├── useNotifications.ts          # Notification hook
│   │   ├── usePermissions.ts            # Permission checking hook
│   │   └── useEventBus.ts               # Event bus communication hook
│   ├── services/
│   │   ├── api/
│   │   │   ├── client.ts                # Base API client configuration
│   │   │   ├── auth.ts                  # Authentication API client
│   │   │   ├── user.ts                  # User management API client
│   │   │   └── tenant.ts                # Tenant management API client
│   │   ├── eventBus.ts                  # Cross-app event bus service
│   │   ├── monitoring.ts                # User experience monitoring
│   │   ├── storage.ts                   # Local storage utilities
│   │   └── notifications.ts             # Notification service
│   ├── stores/
│   │   ├── userStore.ts                 # User state management
│   │   ├── tenantStore.ts               # Tenant state management
│   │   ├── themeStore.ts                # Theme state management
│   │   ├── notificationStore.ts         # Notification state management
│   │   └── featureFlagStore.ts          # Feature flag state management
│   ├── types/
│   │   ├── user.ts                      # User type definitions
│   │   ├── tenant.ts                    # Tenant type definitions
│   │   ├── navigation.ts                # Navigation type definitions
│   │   ├── microfrontend.ts             # Micro-frontend type definitions
│   │   └── common.ts                    # Common type definitions
│   ├── utils/
│   │   ├── cn.ts                        # Class name utility
│   │   ├── formatters.ts                # Data formatting utilities
│   │   ├── validators.ts                # Input validation utilities
│   │   ├── constants.ts                 # Application constants
│   │   └── helpers.ts                   # General helper functions
│   ├── App.tsx                          # Main application component
│   ├── main.tsx                         # Application entry point
│   └── vite-env.d.ts                    # Vite type definitions
├── public/
│   ├── index.html                       # HTML template
│   ├── favicon.ico                      # Application favicon
│   └── manifest.json                    # Web app manifest
├── tests/
│   ├── components/                      # Component tests
│   ├── hooks/                           # Hook tests
│   ├── services/                        # Service tests
│   ├── utils/                           # Utility tests
│   └── setup.ts                         # Test setup configuration
├── package.json                         # Dependencies and scripts
├── vite.config.ts                       # Vite configuration
├── tailwind.config.js                   # Tailwind CSS configuration
├── tsconfig.json                        # TypeScript configuration
└── Dockerfile                           # Container configuration
```

### UI Component Library Structure
```
frontend/shared/ui-components/
├── src/
│   ├── components/
│   │   ├── Button/
│   │   │   ├── Button.tsx               # Button component
│   │   │   ├── Button.stories.tsx       # Storybook stories
│   │   │   ├── Button.test.tsx          # Component tests
│   │   │   └── index.ts                 # Export barrel
│   │   ├── Input/
│   │   │   ├── Input.tsx                # Input component
│   │   │   ├── TextArea.tsx             # Text area component
│   │   │   ├── Select.tsx               # Select component
│   │   │   ├── Checkbox.tsx             # Checkbox component
│   │   │   ├── Radio.tsx                # Radio component
│   │   │   └── index.ts                 # Export barrel
│   │   ├── DataTable/
│   │   │   ├── DataTable.tsx            # Main data table component
│   │   │   ├── TableHeader.tsx          # Table header component
│   │   │   ├── TableRow.tsx             # Table row component
│   │   │   ├── TableCell.tsx            # Table cell component
│   │   │   ├── TablePagination.tsx      # Pagination component
│   │   │   ├── TableFilters.tsx         # Filter component
│   │   │   └── index.ts                 # Export barrel
│   │   ├── Charts/
│   │   │   ├── LineChart.tsx            # Line chart component
│   │   │   ├── BarChart.tsx             # Bar chart component
│   │   │   ├── PieChart.tsx             # Pie chart component
│   │   │   ├── AreaChart.tsx            # Area chart component
│   │   │   └── index.ts                 # Export barrel
│   │   ├── Modal/
│   │   │   ├── Modal.tsx                # Modal component
│   │   │   ├── ModalHeader.tsx          # Modal header component
│   │   │   ├── ModalBody.tsx            # Modal body component
│   │   │   ├── ModalFooter.tsx          # Modal footer component
│   │   │   └── index.ts                 # Export barrel
│   │   ├── FormBuilder/
│   │   │   ├── FormBuilder.tsx          # Dynamic form builder
│   │   │   ├── FormField.tsx            # Form field component
│   │   │   ├── FormValidation.tsx       # Validation logic
│   │   │   ├── FormSchema.ts            # Form schema types
│   │   │   └── index.ts                 # Export barrel
│   │   ├── Navigation/
│   │   │   ├── Tabs.tsx                 # Tab navigation component
│   │   │   ├── Breadcrumb.tsx           # Breadcrumb component
│   │   │   ├── Pagination.tsx           # Pagination component
│   │   │   └── index.ts                 # Export barrel
│   │   ├── Feedback/
│   │   │   ├── Toast.tsx                # Toast notification component
│   │   │   ├── Alert.tsx                # Alert component
│   │   │   ├── Tooltip.tsx              # Tooltip component
│   │   │   ├── ProgressBar.tsx          # Progress bar component
│   │   │   └── index.ts                 # Export barrel
│   │   └── Layout/
│   │       ├── Container.tsx            # Container component
│   │       ├── Grid.tsx                 # Grid layout component
│   │       ├── Stack.tsx                # Stack layout component
│   │       ├── Card.tsx                 # Card component
│   │       └── index.ts                 # Export barrel
│   ├── tokens/
│   │   ├── colors.ts                    # Color design tokens
│   │   ├── typography.ts                # Typography tokens
│   │   ├── spacing.ts                   # Spacing tokens
│   │   ├── shadows.ts                   # Shadow tokens
│   │   ├── borders.ts                   # Border tokens
│   │   └── index.ts                     # Export all tokens
│   ├── utils/
│   │   ├── cn.ts                        # Class name utility
│   │   ├── theme.ts                     # Theme utilities
│   │   ├── accessibility.ts             # Accessibility utilities
│   │   ├── validation.ts                # Validation utilities
│   │   └── index.ts                     # Export utilities
│   ├── types/
│   │   ├── components.ts                # Component type definitions
│   │   ├── theme.ts                     # Theme type definitions
│   │   └── index.ts                     # Export types
│   └── index.ts                         # Main library export
├── stories/
│   ├── Button.stories.tsx               # Button stories
│   ├── DataTable.stories.tsx            # Data table stories
│   ├── Charts.stories.tsx               # Chart stories
│   └── FormBuilder.stories.tsx          # Form builder stories
├── tests/
│   ├── components/                      # Component tests
│   ├── utils/                           # Utility tests
│   └── setup.ts                         # Test setup
├── package.json                         # Library dependencies
├── vite.config.ts                       # Build configuration
├── tailwind.config.js                   # Tailwind configuration
├── tsconfig.json                        # TypeScript configuration
└── .storybook/                          # Storybook configuration
    ├── main.ts                          # Storybook main config
    ├── preview.ts                       # Storybook preview config
    └── theme.ts                         # Storybook theme config
```

### Shared Services Structure
```
frontend/shared/
├── api-client/
│   ├── src/
│   │   ├── clients/
│   │   │   ├── auth.ts                  # Authentication API client
│   │   │   ├── user.ts                  # User API client
│   │   │   ├── tenant.ts                # Tenant API client
│   │   │   ├── workflow.ts              # Workflow API client
│   │   │   ├── file.ts                  # File API client
│   │   │   └── analytics.ts             # Analytics API client
│   │   ├── types/
│   │   │   ├── api.ts                   # API response types
│   │   │   ├── auth.ts                  # Authentication types
│   │   │   ├── user.ts                  # User types
│   │   │   └── common.ts                # Common API types
│   │   ├── utils/
│   │   │   ├── http.ts                  # HTTP utilities
│   │   │   ├── errors.ts                # Error handling
│   │   │   ├── cache.ts                 # Response caching
│   │   │   └── interceptors.ts          # Request/response interceptors
│   │   └── index.ts                     # API client exports
│   └── package.json                     # Client dependencies
├── state-management/
│   ├── src/
│   │   ├── stores/
│   │   │   ├── auth.ts                  # Authentication store
│   │   │   ├── user.ts                  # User state store
│   │   │   ├── tenant.ts                # Tenant state store
│   │   │   ├── theme.ts                 # Theme state store
│   │   │   └── notifications.ts         # Notification store
│   │   ├── hooks/
│   │   │   ├── useAuth.ts               # Authentication hooks
│   │   │   ├── useUser.ts               # User state hooks
│   │   │   ├── useTenant.ts             # Tenant state hooks
│   │   │   └── useTheme.ts              # Theme hooks
│   │   ├── selectors/
│   │   │   ├── auth.ts                  # Authentication selectors
│   │   │   ├── user.ts                  # User selectors
│   │   │   └── permissions.ts           # Permission selectors
│   │   └── index.ts                     # State management exports
│   └── package.json                     # State dependencies
└── event-bus/
    ├── src/
    │   ├── events/
    │   │   ├── auth.ts                  # Authentication events
    │   │   ├── navigation.ts            # Navigation events
    │   │   ├── user.ts                  # User events
    │   │   └── workflow.ts              # Workflow events
    │   ├── handlers/
    │   │   ├── auth.ts                  # Authentication handlers
    │   │   ├── navigation.ts            # Navigation handlers
    │   │   └── notifications.ts         # Notification handlers
    │   ├── utils/
    │   │   ├── eventBus.ts              # Event bus implementation
    │   │   ├── types.ts                 # Event type definitions
    │   │   └── constants.ts             # Event constants
    │   └── index.ts                     # Event bus exports
    └── package.json                     # Event bus dependencies
```

## Implementation Priorities

### Phase 1: Foundation (Week 1-2)
1. **Shell application setup**: Basic routing and layout structure
2. **Module federation**: Micro-frontend loading infrastructure
3. **UI component foundation**: Basic design system components
4. **Global state management**: User and tenant state management
5. **Authentication integration**: Login/logout flows and guards

### Phase 2: Core Components (Week 3-4)
1. **Advanced UI components**: Data tables, charts, form builder
2. **Event bus system**: Cross-micro-frontend communication
3. **API client library**: Type-safe API clients with caching
4. **Theme system**: Dark/light mode with tenant branding
5. **Error handling**: Comprehensive error boundaries and fallbacks

### Phase 3: Advanced Features (Week 5-6)
1. **Performance optimization**: Code splitting and lazy loading
2. **Accessibility compliance**: WCAG 2.1 AA implementation
3. **Mobile optimization**: Responsive design and touch interactions
4. **Monitoring integration**: User experience and performance tracking
5. **Documentation**: Storybook stories and component documentation

## Key Deliverables

### Shell Application
- Complete micro-frontend orchestration platform
- Unified navigation with role-based access control
- Global state management for user and tenant context
- Cross-application event bus for communication
- Comprehensive error handling and loading states

### UI Component Library
- Complete design system with 50+ reusable components
- Accessibility-compliant components with ARIA support
- Comprehensive Storybook documentation
- Responsive and mobile-optimized components
- Dark/light theme support with custom theming

### Shared Services
- Type-safe API client library with error handling
- Authentication state management and utilities
- Theme system with tenant customization support
- Performance monitoring and analytics integration
- Internationalization framework for multi-language support

## Testing Requirements

### Component Testing
```tsx
// Example component test
import { render, screen, fireEvent } from '@testing-library/react';
import { Button } from './Button';

describe('Button Component', () => {
  test('renders button with correct text', () => {
    render(<Button>Click me</Button>);
    expect(screen.getByRole('button', { name: /click me/i })).toBeInTheDocument();
  });

  test('handles click events', () => {
    const handleClick = vi.fn();
    render(<Button onClick={handleClick}>Click me</Button>);
    
    fireEvent.click(screen.getByRole('button'));
    expect(handleClick).toHaveBeenCalledTimes(1);
  });

  test('shows loading state', () => {
    render(<Button loading>Loading</Button>);
    expect(screen.getByRole('button')).toBeDisabled();
    expect(screen.getByTestId('loading-spinner')).toBeInTheDocument();
  });

  test('meets accessibility requirements', async () => {
    const { container } = render(<Button aria-label="Save document">Save</Button>);
    const results = await axe(container);
    expect(results).toHaveNoViolations();
  });
});
```

### Integration Testing
- Micro-frontend loading and communication testing
- API client integration with mock servers
- State management integration across components
- Theme switching and responsive behavior testing
- Authentication flow integration testing

### Performance Testing
- Component rendering performance benchmarks
- Bundle size analysis and optimization
- Lazy loading effectiveness testing
- Memory leak detection in long-running applications
- Core Web Vitals monitoring and optimization

## Accessibility Guidelines

### WCAG 2.1 AA Compliance
- Proper semantic HTML structure for all components
- Keyboard navigation support for interactive elements
- Screen reader compatibility with ARIA labels and descriptions
- Color contrast ratios meeting accessibility standards
- Focus management and visual focus indicators

### Implementation Example
```tsx
// Accessible button component
export const Button: React.FC<ButtonProps> = ({
  children,
  disabled,
  loading,
  onClick,
  'aria-label': ariaLabel,
  'aria-describedby': ariaDescribedBy,
  ...props
}) => {
  return (
    <button
      className={buttonClasses}
      disabled={disabled || loading}
      onClick={onClick}
      aria-label={ariaLabel}
      aria-describedby={ariaDescribedBy}
      aria-busy={loading}
      type="button"
      {...props}
    >
      {loading && (
        <span className="sr-only">Loading...</span>
      )}
      {children}
    </button>
  );
};
```

## Performance Guidelines

### Code Splitting
- Implement route-based code splitting for micro-frontends
- Use React.lazy() for component-level code splitting
- Optimize bundle sizes with tree shaking
- Implement proper loading states for code-split components

### Optimization Strategies
```tsx
// Lazy loading with Suspense
const WorkflowApp = React.lazy(() => import('workflowMicroApp/App'));

function App() {
  return (
    <Suspense fallback={<LoadingSpinner />}>
      <Routes>
        <Route
          path="/workflow/*"
          element={<WorkflowApp />}
        />
      </Routes>
    </Suspense>
  );
}

// Memoization for expensive computations
const ExpensiveComponent = React.memo(({ data }: { data: ComplexData }) => {
  const processedData = useMemo(() => {
    return expensiveProcessing(data);
  }, [data]);

  return <div>{processedData}</div>;
});
```

### Monitoring Integration
- Implement Core Web Vitals tracking
- Monitor component render performance
- Track micro-frontend loading times
- Measure user interaction response times
- Report performance metrics to analytics service

This manual provides comprehensive guidance for building a robust, scalable, and user-friendly frontend platform that serves as the foundation for the ADX CORE ecosystem.