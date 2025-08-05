# ADX CORE - Development Folder Structure

This document outlines the MVP Foundation folder structure for the ADX CORE platform, designed with Temporal-First Architecture principles for local development with Docker Desktop and cloud deployment readiness.

## MVP Foundation Structure Overview

```
adx-core-ai/
├── backend/                    # Backend services with Temporal-First Architecture
├── frontend/                   # React micro-frontends with Module Federation
├── shared/                     # Shared libraries and type definitions
├── infrastructure/             # Local Docker and cloud deployment configs
├── docs/                       # Documentation and team manuals
├── tests/                      # Integration and E2E tests
├── scripts/                    # Development, build, and deployment scripts
├── .kiro/                      # Project steering and automation
├── docker-compose.yml          # Local development environment
├── Makefile                    # Common development tasks
└── README.md                   # Quick start guide
```

## Backend Structure (Temporal-First MVP)

```
backend/
├── services/                   # Core MVP services with Temporal workflows
│   ├── auth-service/           # Authentication & authorization service
│   │   ├── src/
│   │   │   ├── handlers/       # HTTP request handlers
│   │   │   ├── models/         # Data models and DTOs
│   │   │   ├── services/       # Business logic services
│   │   │   ├── repositories/   # Database access layer
│   │   │   ├── workflows/      # Temporal workflow definitions
│   │   │   │   ├── user_onboarding.rs     # User onboarding workflow
│   │   │   │   ├── password_reset.rs      # Password reset workflow
│   │   │   │   └── session_management.rs  # Session management
│   │   │   ├── activities/     # Temporal activity implementations
│   │   │   │   ├── email.rs    # Email notification activities
│   │   │   │   ├── validation.rs # User validation activities
│   │   │   │   └── database.rs # Database operation activities
│   │   │   ├── middleware/     # Authentication, logging, CORS
│   │   │   ├── config/         # Configuration management
│   │   │   └── main.rs         # Service entry point
│   │   ├── migrations/         # Database schema migrations
│   │   ├── tests/              # Unit and integration tests
│   │   │   ├── workflows/      # Workflow-specific tests
│   │   │   ├── handlers/       # Handler tests
│   │   │   └── integration/    # Integration tests
│   │   ├── Cargo.toml          # Rust dependencies
│   │   ├── Dockerfile          # Multi-stage container build
│   │   └── .env.example        # Environment variables template
│   │
│   ├── workflow-service/       # Central Temporal workflow orchestrator
│   │   ├── src/
│   │   │   ├── handlers/       # Workflow management API
│   │   │   ├── models/         # Workflow definition models
│   │   │   ├── services/       # Workflow execution services
│   │   │   ├── repositories/   # Workflow state persistence
│   │   │   ├── workflows/      # Core business workflows
│   │   │   │   ├── user_management/    # User lifecycle workflows
│   │   │   │   ├── file_processing/    # File operation workflows
│   │   │   │   ├── tenant_operations/  # Tenant management workflows
│   │   │   │   └── system_maintenance/ # System operation workflows
│   │   │   ├── activities/     # Reusable workflow activities
│   │   │   │   ├── database/   # Database operations
│   │   │   │   ├── external/   # External service calls
│   │   │   │   ├── notification/ # Notification activities
│   │   │   │   └── validation/ # Data validation activities
│   │   │   ├── templates/      # Workflow templates for users
│   │   │   ├── temporal/       # Temporal client configuration
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   │   ├── workflows/      # End-to-end workflow tests
│   │   │   ├── activities/     # Activity unit tests
│   │   │   └── temporal/       # Temporal integration tests
│   │   ├── Cargo.toml
│   │   ├── Dockerfile
│   │   └── temporal-config.yml # Temporal worker configuration
│   │
│   ├── file-service/           # File management with workflow integration
│   │   ├── src/
│   │   │   ├── handlers/       # File CRUD and upload endpoints
│   │   │   ├── models/         # File metadata models
│   │   │   ├── services/       # File business logic
│   │   │   ├── repositories/   # File metadata persistence
│   │   │   ├── workflows/      # File processing workflows
│   │   │   │   ├── upload_processing.rs   # File upload workflow
│   │   │   │   ├── virus_scanning.rs      # Security scanning
│   │   │   │   └── thumbnail_generation.rs # Media processing
│   │   │   ├── activities/     # File operation activities
│   │   │   │   ├── storage.rs  # Storage provider operations
│   │   │   │   ├── processing.rs # File processing tasks
│   │   │   │   └── security.rs # Security validation
│   │   │   ├── storage/        # Storage provider abstractions
│   │   │   │   ├── local.rs    # Local filesystem (dev)
│   │   │   │   ├── s3.rs       # AWS S3 implementation
│   │   │   │   └── provider.rs # Storage provider trait
│   │   │   ├── processors/     # File processing pipelines
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   ├── tenant-service/         # Multi-tenant management
│   │   ├── src/
│   │   │   ├── handlers/       # Tenant CRUD operations
│   │   │   ├── models/         # Tenant and membership models
│   │   │   ├── services/       # Tenant business logic
│   │   │   ├── repositories/   # Tenant data persistence
│   │   │   ├── workflows/      # Tenant lifecycle workflows
│   │   │   │   ├── tenant_provisioning.rs  # New tenant setup
│   │   │   │   ├── user_invitation.rs      # User invitations
│   │   │   │   └── billing_management.rs   # Billing workflows
│   │   │   ├── activities/     # Tenant operation activities
│   │   │   │   ├── provisioning.rs # Resource provisioning
│   │   │   │   ├── billing.rs  # Billing operations
│   │   │   │   └── cleanup.rs  # Resource cleanup
│   │   │   ├── provisioning/   # Automated tenant setup
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   └── api-gateway/            # Request routing and rate limiting
│       ├── src/
│       │   ├── handlers/       # Proxy and routing handlers
│       │   ├── middleware/     # Auth, rate limiting, CORS
│       │   ├── routing/        # Service discovery and routing
│       │   ├── config/         # Gateway configuration
│       │   └── main.rs
│       ├── configs/            # Route configurations
│       ├── tests/
│       ├── Cargo.toml
│       └── Dockerfile
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   ├── analytics-service/
│   │   ├── src/
│   │   │   ├── handlers/
│   │   │   ├── models/
│   │   │   ├── services/
│   │   │   ├── repositories/
│   │   │   ├── collectors/     # Metrics collection
│   │   │   ├── aggregators/    # Data aggregation
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   ├── plugin-service/
│   │   ├── src/
│   │   │   ├── handlers/
│   │   │   ├── models/
│   │   │   ├── services/
│   │   │   ├── repositories/
│   │   │   ├── runtime/        # Plugin execution environment
│   │   │   ├── marketplace/    # Marketplace functionality
│   │   │   ├── security/       # Plugin security scanning
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   ├── audit-service/
│   │   ├── src/
│   │   │   ├── handlers/
│   │   │   ├── models/
│   │   │   ├── services/
│   │   │   ├── repositories/
│   │   │   ├── collectors/     # Audit event collection
│   │   │   └── main.rs
│   │   ├── migrations/
│   │   ├── tests/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   │
│   └── api-gateway/
│       ├── src/
│       │   ├── handlers/
│       │   ├── middleware/
│       │   ├── routing/        # Service routing logic
│       │   ├── load_balancer/  # Load balancing
│       │   ├── rate_limiter/   # Rate limiting
│       │   └── main.rs
│       ├── config/
│       ├── tests/
│       ├── Cargo.toml
│       └── Dockerfile
│
├── shared/                     # Shared libraries across services
│   ├── types/                  # Common type definitions and DTOs
│   │   ├── src/
│   │   │   ├── auth.rs         # Authentication types
│   │   │   ├── tenant.rs       # Tenant types
│   │   │   ├── file.rs         # File metadata types
│   │   │   ├── workflow.rs     # Workflow types
│   │   │   └── lib.rs          # Library exports
│   │   └── Cargo.toml
│   ├── temporal/               # Temporal workflow utilities
│   │   ├── src/
│   │   │   ├── client.rs       # Temporal client setup
│   │   │   ├── activities.rs   # Common activity traits
│   │   │   ├── workflows.rs    # Common workflow patterns
│   │   │   ├── serialization.rs # Data serialization
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   ├── database/               # Database utilities and patterns
│   │   ├── src/
│   │   │   ├── connection.rs   # Connection pool management
│   │   │   ├── migrations.rs   # Migration utilities
│   │   │   ├── tenant_aware.rs # Multi-tenant query patterns
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   ├── auth/                   # Authentication utilities
│   │   ├── src/
│   │   │   ├── jwt.rs          # JWT token handling
│   │   │   ├── middleware.rs   # Auth middleware
│   │   │   ├── context.rs      # Security context
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   └── config/                 # Configuration management
│       ├── src/
│       │   ├── environment.rs  # Environment detection
│       │   ├── secrets.rs      # Secret management
│       │   ├── database.rs     # Database configuration
│       │   └── lib.rs
│       └── Cargo.toml
│
└── database/                   # Database schemas and migrations
    ├── migrations/             # Schema migrations (ordered)
    │   ├── 001_initial_setup.sql           # Basic setup and extensions
    │   ├── 002_tenants_and_users.sql       # Core tenant/user tables
    │   ├── 003_auth_system.sql             # Authentication tables
    │   ├── 004_workflow_system.sql         # Temporal workflow tables
    │   ├── 005_file_management.sql         # File metadata tables
    │   ├── 006_audit_logging.sql           # Audit and compliance
    │   └── 007_performance_indexes.sql     # Performance optimization
    ├── seeds/                  # Development seed data
    │   ├── 001_default_tenant.sql          # Default tenant setup
    │   ├── 002_admin_user.sql              # Admin user creation
    │   └── 003_sample_workflows.sql        # Sample workflow templates
    └── scripts/                # Database utility scripts
        ├── backup.sh           # Database backup
        ├── restore.sh          # Database restore
        └── reset-dev.sh        # Development reset
```

## Frontend Structure (MVP Micro-frontends)

```
frontend/
├── apps/                       # MVP micro-frontend applications
│   ├── shell/                  # Main application shell (Module Federation host)
│   │   ├── src/
│   │   │   ├── components/     # Shell-specific components
│   │   │   │   ├── Layout/     # Main layout components
│   │   │   │   ├── Navigation/ # Global navigation
│   │   │   │   ├── Auth/       # Authentication guards
│   │   │   │   └── Loader/     # Micro-frontend loaders
│   │   │   ├── hooks/          # Shell-specific hooks
│   │   │   │   ├── useAuth.ts  # Authentication state
│   │   │   │   ├── useTenant.ts # Tenant context
│   │   │   │   └── useFeatureFlags.ts # Feature flags
│   │   │   ├── services/       # Shell services
│   │   │   │   ├── api/        # API client configuration
│   │   │   │   ├── auth.ts     # Authentication service
│   │   │   │   └── eventBus.ts # Cross-app communication
│   │   │   ├── stores/         # Global state management
│   │   │   │   ├── authStore.ts    # User authentication
│   │   │   │   ├── tenantStore.ts  # Tenant context
│   │   │   │   └── themeStore.ts   # Theme preferences
│   │   │   ├── routes/         # Routing configuration
│   │   │   ├── utils/          # Shell utilities
│   │   │   ├── types/          # Shell TypeScript types
│   │   │   ├── App.tsx         # Main shell component
│   │   │   └── main.tsx        # Application entry point
│   │   ├── public/             # Static assets
│   │   ├── tests/              # Shell-specific tests
│   │   ├── package.json        # Dependencies and scripts
│   │   ├── vite.config.ts      # Module Federation configuration
│   │   ├── tailwind.config.js  # Tailwind CSS config
│   │   └── Dockerfile          # Container build
│   │
│   ├── auth/                   # Authentication micro-frontend
│   │   ├── src/
│   │   │   ├── components/     # Auth components
│   │   │   │   ├── LoginForm/  # Login functionality
│   │   │   │   ├── RegisterForm/ # User registration
│   │   │   │   ├── PasswordReset/ # Password reset flow
│   │   │   │   └── TenantSetup/ # Tenant onboarding
│   │   │   ├── pages/          # Auth pages
│   │   │   │   ├── LoginPage.tsx
│   │   │   │   ├── RegisterPage.tsx
│   │   │   │   └── ResetPage.tsx
│   │   │   ├── hooks/          # Auth-specific hooks
│   │   │   ├── services/       # Authentication services
│   │   │   ├── types/          # Auth type definitions
│   │   │   └── App.tsx         # Auth app component
│   │   ├── tests/
│   │   ├── package.json
│   │   ├── vite.config.ts      # Module Federation remote
│   │   └── Dockerfile
│   │
│   ├── workflow/               # Workflow management micro-frontend
│   │   ├── src/
│   │   │   ├── components/     # Workflow components
│   │   │   │   ├── WorkflowList/    # Workflow listing
│   │   │   │   ├── ExecutionViewer/ # Execution monitoring
│   │   │   │   ├── TemplateManager/ # Template management
│   │   │   │   └── ActivityTracker/ # Activity monitoring
│   │   │   ├── pages/          # Workflow pages
│   │   │   │   ├── WorkflowsPage.tsx
│   │   │   │   ├── ExecutionsPage.tsx
│   │   │   │   └── TemplatesPage.tsx
│   │   │   ├── hooks/          # Workflow hooks
│   │   │   │   ├── useWorkflows.ts
│   │   │   │   └── useExecutions.ts
│   │   │   ├── services/       # Workflow API services
│   │   │   ├── types/          # Workflow types
│   │   │   └── App.tsx
│   │   ├── tests/
│   │   ├── package.json
│   │   ├── vite.config.ts
│   │   └── Dockerfile
│   │
│   ├── file/                   # File management micro-frontend
│   │   ├── src/
│   │   │   ├── components/     # File components
│   │   │   │   ├── FileBrowser/ # File browser interface
│   │   │   │   ├── FileUploader/ # Upload functionality
│   │   │   │   ├── FilePreview/ # File preview modal
│   │   │   │   └── ShareManager/ # File sharing
│   │   │   ├── pages/          # File pages
│   │   │   │   ├── FilesPage.tsx
│   │   │   │   ├── UploadsPage.tsx
│   │   │   │   └── SharedPage.tsx
│   │   │   ├── hooks/          # File management hooks
│   │   │   │   ├── useFiles.ts
│   │   │   │   └── useUpload.ts
│   │   │   ├── services/       # File API services
│   │   │   ├── types/          # File type definitions
│   │   │   └── App.tsx
│   │   ├── tests/
│   │   ├── package.json
│   │   ├── vite.config.ts
│   │   └── Dockerfile
│   │
│   └── tenant/                 # Tenant management micro-frontend
│       ├── src/
│       │   ├── components/     # Tenant components
│       │   │   ├── TenantSettings/ # Tenant configuration
│       │   │   ├── UserManagement/ # User management
│       │   │   ├── Billing/    # Billing management
│       │   │   └── Integrations/ # External integrations
│       │   ├── pages/          # Tenant pages
│       │   │   ├── SettingsPage.tsx
│       │   │   ├── UsersPage.tsx
│       │   │   └── BillingPage.tsx
│       │   ├── hooks/          # Tenant hooks
│       │   ├── services/       # Tenant services
│       │   ├── types/          # Tenant types
│       │   └── App.tsx
│       ├── tests/
│       ├── package.json
│       ├── vite.config.ts
│       └── Dockerfile
│
└── shared/                     # Shared frontend libraries (MVP)
    ├── ui-components/          # Core design system (MVP components)
    │   ├── src/
    │   │   ├── components/     # Essential UI components
    │   │   │   ├── Button/     # Button variants
    │   │   │   ├── Input/      # Form inputs
    │   │   │   ├── Modal/      # Modal dialogs
    │   │   │   ├── Card/       # Content cards
    │   │   │   ├── Table/      # Data tables
    │   │   │   ├── Spinner/    # Loading indicators
    │   │   │   └── Alert/      # Notification alerts
    │   │   ├── tokens/         # Design tokens (colors, spacing, typography)
    │   │   │   ├── colors.ts   # Color palette
    │   │   │   ├── spacing.ts  # Spacing scale
    │   │   │   └── typography.ts # Typography scale
    │   │   ├── utils/          # Component utilities
    │   │   │   ├── cn.ts       # Class name utility
    │   │   │   └── theme.ts    # Theme utilities
    │   │   ├── types/          # Component prop types
    │   │   └── index.ts        # Component exports
    │   ├── stories/            # Storybook documentation
    │   ├── tests/              # Component tests
    │   ├── package.json
    │   ├── tailwind.config.js  # Tailwind configuration
    │   └── tsconfig.json
    │
    ├── api-client/             # Type-safe API client library
    │   ├── src/
    │   │   ├── clients/        # Service-specific API clients
    │   │   │   ├── auth.ts     # Authentication API
    │   │   │   ├── workflow.ts # Workflow API
    │   │   │   ├── file.ts     # File API
    │   │   │   └── tenant.ts   # Tenant API
    │   │   ├── types/          # API type definitions
    │   │   │   ├── auth.ts     # Auth types
    │   │   │   ├── workflow.ts # Workflow types
    │   │   │   ├── file.ts     # File types
    │   │   │   └── common.ts   # Common API types
    │   │   ├── utils/          # HTTP utilities
    │   │   │   ├── http.ts     # HTTP client setup
    │   │   │   ├── auth.ts     # Auth interceptors
    │   │   │   └── errors.ts   # Error handling
    │   │   └── index.ts        # Client exports
    │   ├── tests/
    │   ├── package.json
    │   └── tsconfig.json
    │
    ├── state/                  # Global state management
    │   ├── src/
    │   │   ├── stores/         # Zustand stores
    │   │   │   ├── auth.ts     # Authentication state
    │   │   │   ├── tenant.ts   # Tenant context state
    │   │   │   └── theme.ts    # Theme preferences
    │   │   ├── hooks/          # React Query hooks
    │   │   │   ├── useAuth.ts  # Auth queries/mutations
    │   │   │   ├── useWorkflows.ts # Workflow queries
    │   │   │   └── useFiles.ts # File queries
    │   │   ├── providers/      # Context providers
    │   │   │   ├── AuthProvider.tsx
    │   │   │   └── TenantProvider.tsx
    │   │   └── index.ts
    │   ├── tests/
    │   ├── package.json
    │   └── tsconfig.json
    │
    ├── event-bus/              # Micro-frontend communication
    │   ├── src/
    │   │   ├── events/         # Event type definitions
    │   │   │   ├── auth.ts     # Auth events
    │   │   │   ├── navigation.ts # Navigation events
    │   │   │   └── workflow.ts # Workflow events
    │   │   ├── bus.ts          # Event bus implementation
    │   │   ├── hooks.ts        # Event bus hooks
    │   │   └── index.ts
    │   ├── tests/
    │   ├── package.json
    │   └── tsconfig.json
    │
    └── types/                  # Shared TypeScript types
        ├── src/
        │   ├── api/            # API contract types
        │   ├── domain/         # Business domain types
        │   ├── ui/             # UI component types
        │   └── index.ts        # Type exports
        ├── package.json
        └── tsconfig.json
```

## Infrastructure Structure (Local + Cloud Ready)

```
infrastructure/
├── local/                     # Local development with Docker Desktop
│   ├── docker-compose.yml     # Local services orchestration
│   ├── temporal/              # Temporal cluster configuration
│   │   ├── temporal.yml       # Temporal server config
│   │   └── namespace.yml      # Development namespace
│   ├── postgres/              # PostgreSQL configuration
│   │   ├── init.sql           # Database initialization
│   │   └── pg_hba.conf        # Access configuration
│   ├── redis/                 # Redis configuration
│   │   └── redis.conf         # Redis settings
│   ├── minio/                 # Local S3-compatible storage
│   │   └── config.json        # MinIO configuration
│   ├── nginx/                 # Local API gateway
│   │   ├── nginx.conf         # Nginx configuration
│   │   └── upstreams.conf     # Service routing
│   └── monitoring/            # Local monitoring stack
│       ├── prometheus.yml     # Prometheus config
│       ├── grafana/           # Grafana setup
│       │   ├── datasources/   # Data source configs
│       │   └── dashboards/    # MVP dashboards
│       └── jaeger.yml         # Distributed tracing
│
├── cloud/                     # Cloud deployment (future)
│   ├── terraform/             # Infrastructure as Code
│   │   ├── modules/           # Reusable Terraform modules
│   │   │   ├── database/      # PostgreSQL cluster
│   │   │   ├── kubernetes/    # EKS/GKE/AKS setup
│   │   │   ├── temporal/      # Temporal cloud setup
│   │   │   └── storage/       # Object storage
│   │   ├── environments/      # Environment-specific configs
│   │   │   ├── staging/       # Staging environment
│   │   │   └── production/    # Production environment
│   │   └── shared/            # Shared resources
│   ├── kubernetes/            # Kubernetes manifests
│   │   ├── base/              # Base configurations
│   │   ├── overlays/          # Environment overlays
│   │   │   ├── staging/
│   │   │   └── production/
│   │   └── helm-charts/       # Helm charts
│   │       ├── adx-core/      # Main application chart
│   │       └── temporal/      # Temporal deployment
│   └── monitoring/            # Production monitoring
│       ├── prometheus/        # Production metrics
│       ├── grafana/           # Production dashboards
│       ├── jaeger/            # Production tracing
│       └── alerts/            # Production alerting
│
└── scripts/                   # Infrastructure automation
    ├── local/                 # Local development scripts
    │   ├── start.sh           # Start local environment
    │   ├── stop.sh            # Stop local environment
    │   ├── reset.sh           # Reset local environment
    │   └── backup.sh          # Backup local data
    ├── build/                 # Build automation
    │   ├── build-all.sh       # Build all services
    │   ├── build-frontend.sh  # Build frontend apps
    │   └── build-backend.sh   # Build backend services
    └── deploy/                # Deployment scripts
        ├── staging.sh         # Deploy to staging
        ├── production.sh      # Deploy to production
        └── rollback.sh        # Rollback deployment
```

## Documentation Structure (MVP Focus)

```
docs/
├── development/               # Development documentation
│   ├── mvp-foundation-guide.md        # MVP setup and development guide
│   ├── folder-structure.md            # This document
│   ├── temporal-workflows.md          # Workflow development guide
│   ├── api-guidelines.md              # API design standards
│   ├── database-design.md             # Database patterns and migrations
│   ├── testing-strategy.md            # Testing approaches and tools
│   ├── troubleshooting.md             # Common issues and solutions
│   └── team-manuals/                  # Team-specific implementation guides
│       ├── authentication-security-team.md
│       ├── workflow-orchestration-team.md
│       ├── file-management-team.md
│       ├── frontend-core-platform-team.md
│       ├── database-infrastructure-team.md
│       └── devops-infrastructure-team.md
│
├── operations/                # Operations documentation
│   ├── local-development.md   # Local development setup
│   ├── docker-guide.md        # Docker Desktop configuration
│   ├── monitoring.md          # Observability and monitoring
│   ├── backup-restore.md      # Data backup and recovery
│   └── reports/               # Development and analysis reports
│
├── api/                       # API documentation
│   ├── auth-service.md        # Authentication API
│   ├── workflow-service.md    # Workflow orchestration API
│   ├── file-service.md        # File management API
│   ├── tenant-service.md      # Tenant management API
│   └── openapi/               # OpenAPI specifications
│       ├── auth.yml
│       ├── workflow.yml
│       ├── file.yml
│       └── tenant.yml
│
└── architecture/              # System architecture
    ├── mvp-overview.md        # MVP system overview
    ├── temporal-architecture.md # Temporal integration patterns
    ├── data-flow.md           # Data flow and state management
    ├── security-model.md      # Security and access control
    └── deployment-strategy.md # Deployment and scaling approach
```

## Tests Structure (MVP Testing Strategy)

```
tests/
├── integration/               # Cross-service integration tests
│   ├── auth-workflows/        # Authentication workflow tests
│   │   ├── user_onboarding_test.rs
│   │   └── password_reset_test.rs
│   ├── file-workflows/        # File processing workflow tests
│   │   ├── upload_processing_test.rs
│   │   └── virus_scanning_test.rs
│   ├── api/                   # API integration tests
│   │   ├── auth_api_test.rs
│   │   ├── workflow_api_test.rs
│   │   └── file_api_test.rs
│   ├── database/              # Database integration tests
│   │   ├── tenant_isolation_test.rs
│   │   ├── migration_test.rs
│   │   └── backup_restore_test.rs
│   └── temporal/              # Temporal workflow integration
│       ├── workflow_execution_test.rs
│       ├── activity_retry_test.rs
│       └── state_persistence_test.rs
│
├── e2e/                       # End-to-end user journey tests
│   ├── cypress/               # Cypress E2E test setup
│   │   ├── integration/
│   │   │   ├── auth-flow.spec.ts      # Login/registration flow
│   │   │   ├── file-upload.spec.ts    # File upload and processing
│   │   │   ├── workflow-execution.spec.ts # Workflow creation and execution
│   │   │   └── tenant-setup.spec.ts   # Tenant onboarding
│   │   ├── fixtures/          # Test data and fixtures
│   │   ├── plugins/           # Cypress plugins
│   │   └── support/           # Helper functions
│   ├── playwright/            # Playwright E2E tests (alternative)
│   │   ├── tests/
│   │   ├── fixtures/
│   │   └── config/
│   └── docker-compose.test.yml # Test environment setup
│
├── performance/               # Performance and load testing
│   ├── k6/                    # K6 load testing scripts
│   │   ├── auth-load.js       # Authentication load tests
│   │   ├── workflow-load.js   # Workflow execution load tests
│   │   └── file-upload-load.js # File upload performance
│   ├── artillery/             # Artillery load testing (alternative)
│   └── benchmarks/            # Performance benchmarks
│       ├── temporal-performance.rs
│       ├── database-performance.rs
│       └── api-response-times.rs
│
└── security/                  # Security and compliance testing
    ├── owasp-zap/             # OWASP ZAP security scans
    ├── bandit/                # Security vulnerability scans
    ├── compliance/            # Compliance validation tests
    │   ├── gdpr-compliance.rs
    │   ├── tenant-isolation.rs
    │   └── audit-logging.rs
    └── penetration/           # Basic penetration tests
        ├── auth-security.rs
        ├── api-security.rs
        └── data-access.rs
```

## Scripts Structure (MVP Development & Operations)

```
scripts/
├── dev/                       # Development automation
│   ├── setup/                 # Initial environment setup
│   │   ├── install-deps.sh    # Install all dependencies
│   │   ├── setup-docker.sh    # Configure Docker Desktop
│   │   ├── init-database.sh   # Initialize PostgreSQL
│   │   └── setup-temporal.sh  # Configure Temporal cluster
│   ├── start/                 # Service startup scripts
│   │   ├── start-all.sh       # Start all services
│   │   ├── start-backend.sh   # Start backend services
│   │   ├── start-frontend.sh  # Start frontend apps
│   │   └── start-infra.sh     # Start infrastructure
│   ├── database/              # Database operations
│   │   ├── migrate.sh         # Run migrations
│   │   ├── seed.sh            # Seed development data
│   │   ├── reset.sh           # Reset database
│   │   └── backup-local.sh    # Backup local data
│   ├── testing/               # Test automation
│   │   ├── test-all.sh        # Run all tests
│   │   ├── test-unit.sh       # Run unit tests
│   │   ├── test-integration.sh # Run integration tests
│   │   └── test-e2e.sh        # Run E2E tests
│   ├── generators/            # Code generation
│   │   ├── generate-workflow.sh    # Generate workflow template
│   │   ├── generate-service.sh     # Generate service scaffold
│   │   ├── generate-frontend.sh    # Generate frontend app
│   │   └── generate-migration.sh   # Generate DB migration
│   └── utils/                 # Development utilities
│       ├── wait-for-services.sh    # Wait for services to be ready
│       ├── check-health.sh         # Health check all services
│       ├── logs.sh                 # Aggregate logs
│       └── clean.sh                # Clean build artifacts
│
├── build/                     # Build automation
│   ├── build-all.sh           # Build all components
│   ├── build-backend.sh       # Build backend services
│   ├── build-frontend.sh      # Build frontend apps
│   ├── build-docker.sh        # Build Docker images
│   ├── lint.sh                # Code linting
│   ├── format.sh              # Code formatting
│   └── validate.sh            # Code validation
│
├── deploy/                    # Deployment automation
│   ├── local/                 # Local deployment
│   │   ├── deploy-local.sh    # Deploy to local Docker
│   │   └── undeploy-local.sh  # Remove local deployment
│   ├── cloud/                 # Cloud deployment (future)
│   │   ├── deploy-staging.sh  # Deploy to staging
│   │   ├── deploy-prod.sh     # Deploy to production
│   │   ├── rollback.sh        # Rollback deployment
│   │   └── promote.sh         # Promote staging to prod
│   └── utils/                 # Deployment utilities
│       ├── version.sh         # Version management
│       ├── tag.sh             # Git tagging
│       └── release-notes.sh   # Generate release notes
│
├── monitoring/                # Monitoring and observability
│   ├── health-check.sh        # System health monitoring
│   ├── metrics.sh             # Collect metrics
│   ├── logs/                  # Log management
│   │   ├── collect-logs.sh    # Aggregate logs
│   │   ├── analyze-logs.sh    # Log analysis
│   │   └── rotate-logs.sh     # Log rotation
│   └── alerts/                # Alert management
│       ├── test-alerts.sh     # Test alert rules
│       └── validate-alerts.sh # Validate alert config
│
└── maintenance/               # System maintenance
    ├── backup/                # Data backup operations
    │   ├── backup-database.sh # Database backup
    │   ├── backup-files.sh    # File storage backup
    │   └── backup-config.sh   # Configuration backup
    ├── cleanup/               # Resource cleanup
    │   ├── clean-docker.sh    # Clean Docker resources
    │   ├── clean-logs.sh      # Clean old logs
    │   └── clean-temp.sh      # Clean temporary files
    ├── security/              # Security operations
    │   ├── scan-vulnerabilities.sh # Security scanning
    │   ├── update-deps.sh     # Update dependencies
    │   └── rotate-secrets.sh  # Secret rotation
    └── optimization/          # Performance optimization
        ├── analyze-performance.sh # Performance analysis
        ├── optimize-database.sh   # Database optimization
        └── tune-system.sh         # System tuning

## MVP Foundation Goals

This folder structure is designed to support the MVP Foundation with:

1. **Temporal-First Architecture**: All business logic implemented as durable workflows
2. **Local Development**: Full stack running on macOS with Docker Desktop
3. **Cloud Readiness**: Infrastructure code prepared for cloud deployment
4. **Developer Experience**: Comprehensive tooling and automation
5. **Team Collaboration**: Clear separation of concerns and responsibilities
6. **Testing Coverage**: Comprehensive testing strategy from unit to E2E
7. **Operational Excellence**: Monitoring, alerting, and maintenance automation

The structure prioritizes the essential components needed for a functional MVP while maintaining the flexibility to scale and extend as the platform grows.