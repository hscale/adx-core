# ADX CORE Project Structure

## Root Directory Layout
```
adx-core/                    # Main project root
├── adx-core/               # Core platform services (Rust backend)
├── frontend/               # Universal frontend (React/TypeScript/Tauri)
├── scripts/                # Root-level development scripts
├── rules/                  # Development rules and guidelines
├── .kiro/                  # Kiro IDE configuration and specs
└── src/                    # Legacy/additional source (minimal usage)
```

## Backend Structure (adx-core/)
```
adx-core/
├── services/               # Microservices directory
│   ├── shared/            # Shared libraries and utilities
│   ├── api-gateway/       # API Gateway service (port 8080)
│   ├── auth-service/      # Authentication service (port 8081)
│   ├── user-service/      # User management service (port 8082)
│   ├── file-service/      # File management service (port 8083)
│   ├── workflow-service/  # Workflow orchestration (port 8084)
│   └── tenant-service/    # Tenant management (port 8085)
├── infrastructure/        # Infrastructure as code
│   └── docker/           # Docker configurations
│       ├── docker-compose.dev.yml
│       ├── init.sql
│       └── temporal-config/
├── scripts/              # Development scripts
│   └── dev-start.sh      # Main development startup script
├── tests/                # Integration tests
└── target/               # Rust build artifacts (gitignored)
```

## Frontend Structure (frontend/)
```
frontend/
├── src/
│   ├── components/       # Reusable UI components
│   │   └── ui/          # Base UI components (Button, LoadingSpinner)
│   ├── pages/           # Page components
│   │   └── auth/        # Authentication pages
│   ├── layouts/         # Layout components (AuthLayout, DashboardLayout)
│   ├── contexts/        # React contexts (Auth, Platform, Tenant, Theme)
│   ├── hooks/           # Custom React hooks
│   ├── services/        # API services and external integrations
│   ├── types/           # TypeScript type definitions
│   ├── utils/           # Utility functions
│   └── i18n/            # Internationalization
│       └── locales/     # Translation files (en.json, es.json)
├── index.html           # HTML entry point
├── package.json         # Dependencies and scripts
├── vite.config.ts       # Vite configuration
├── tailwind.config.js   # TailwindCSS configuration
└── tsconfig.json        # TypeScript configuration
```

## Service Structure Pattern
Each microservice follows this consistent structure:
```
services/{service-name}/
├── Cargo.toml           # Service dependencies
└── src/
    ├── main.rs          # Service entry point
    ├── service.rs       # Core service logic
    ├── types.rs         # Service-specific types
    ├── activities.rs    # Temporal activities
    └── workflows.rs     # Temporal workflows
```

## Shared Library Structure (adx-core/services/shared/)
```
shared/src/
├── lib.rs               # Library entry point
├── database.rs          # Database abstractions and connections
├── temporal.rs          # Temporal client and utilities
├── types.rs             # Common types (UserId, TenantId, etc.)
├── events.rs            # Event definitions and handling
└── observability.rs     # Logging, tracing, and metrics
```

## Configuration and Rules (rules/)
```
rules/
├── core/                # Core development rules
│   ├── architecture.md  # Architecture guidelines
│   ├── coding-standards.md
│   ├── performance.md
│   └── security.md
├── services/            # Service-specific rules
├── workflows/           # Workflow patterns
├── hooks/               # Git hooks and automation
└── specs/               # Specification templates
```

## Kiro Configuration (.kiro/)
```
.kiro/
├── steering/            # AI assistant steering rules
│   ├── product.md       # Product overview
│   ├── tech.md          # Technology stack
│   └── structure.md     # Project structure (this file)
└── specs/               # Development specifications
    └── adx-core/        # Core platform specs
```

## Naming Conventions

### Rust Services
- **Crate names**: `adx-{service-name}` (e.g., `adx-shared`, `adx-auth`)
- **Binary names**: `{service-name}` (e.g., `api-gateway`, `auth-service`)
- **Module files**: Snake case (e.g., `user_service.rs`, `auth_middleware.rs`)

### Frontend
- **Components**: PascalCase (e.g., `LoginPage.tsx`, `DashboardLayout.tsx`)
- **Hooks**: camelCase with `use` prefix (e.g., `useAuth.ts`, `usePlatform.ts`)
- **Services**: camelCase (e.g., `api.ts`, `auth.ts`)
- **Types**: PascalCase interfaces (e.g., `User`, `AuthContext`)

### Directories
- **Backend**: kebab-case (e.g., `auth-service`, `api-gateway`)
- **Frontend**: camelCase (e.g., `components`, `contexts`, `services`)

## File Organization Principles

1. **Service Independence**: Each service is self-contained with its own dependencies
2. **Shared Code**: Common functionality goes in `adx-shared` crate
3. **Clear Separation**: Frontend and backend are completely separate with API boundaries
4. **Configuration Co-location**: Service-specific configs stay with the service
5. **Test Proximity**: Tests are organized near the code they test
6. **Documentation**: README files at each major directory level

## Import/Module Patterns

### Rust
```rust
// External crates first
use axum::{routing::get, Router};
use serde::{Deserialize, Serialize};

// Workspace crates
use adx_shared::{RequestContext, TenantId};

// Local modules
use crate::service::UserService;
```

### TypeScript
```typescript
// External libraries
import React from 'react'
import { useQuery } from '@tanstack/react-query'

// Internal modules with @ alias
import { Button } from '@/components/ui/Button'
import { useAuth } from '@/hooks/useAuth'
import type { User } from '@/types'
```