# ADX CORE Technology Stack

## Backend Architecture
- **Language**: Rust 1.88+ with async/await for high-performance concurrent processing
- **Framework**: Axum for HTTP services with middleware support
- **Workflow Engine**: Temporal.io for all multi-step processes, state management, and distributed workflows
- **Database**: PostgreSQL (primary) + Redis (caching/sessions) with database abstraction via Rust traits
- **Authentication**: JWT tokens with bcrypt password hashing
- **Observability**: Structured logging (serde_json), OpenTelemetry tracing, Prometheus metrics

## Frontend Architecture
- **Architecture**: Microservices with Module Federation (mirrors backend domain boundaries)
- **Shell Application**: React 18+ with TypeScript, Vite Module Federation
- **Micro-Frontends**: Domain-specific apps (Auth, Tenant, File, User, Workflow)
- **Framework Flexibility**: React, Vue, Svelte, Angular support per micro-frontend
- **Styling**: TailwindCSS with shared design system
- **Build Tool**: Vite with Module Federation for dynamic loading
- **Cross-Platform**: Tauri 2.0 for native desktop (Windows, macOS, Linux) and mobile (iOS, Android)
- **State Management**: Zustand, React Query (@tanstack/react-query)
- **UI Components**: Headless UI, Framer Motion, Lucide React icons
- **Internationalization**: react-i18next with browser language detection
- **Communication**: Event bus and BFF pattern for micro-frontend coordination

## Key Dependencies

### Rust Backend
```toml
tokio = "1.0"           # Async runtime
axum = "0.7"            # Web framework
sqlx = "0.8"            # Database toolkit
serde = "1.0"           # Serialization
uuid = "1.0"            # UUID generation
chrono = "0.4"          # Date/time handling
jsonwebtoken = "9.0"    # JWT handling
bcrypt = "0.15"         # Password hashing
redis = "0.24"          # Redis client
prometheus = "0.13"     # Metrics
tracing = "0.1"         # Logging/tracing
```

### Frontend (Shell + Micro-Frontends)
```json
"react": "^18.2.0"
"typescript": "^5.2.2"
"vite": "^5.0.0"
"@originjs/vite-plugin-federation": "^1.3.5"
"@tauri-apps/api": "^2.0.0-beta.0"
"tailwindcss": "^3.3.6"
"@tanstack/react-query": "^5.8.4"
"react-router-dom": "^6.20.1"
"react-i18next": "^13.5.0"
"zustand": "^4.4.7"
"@adx-core/design-system": "workspace:*"
```

### BFF Services
```json
// Node.js BFF
"express": "^4.18.2"
"cors": "^2.8.5"
"http-proxy-middleware": "^2.0.6"

// Rust BFF
"axum": "^0.7"
"reqwest": "^0.11"
"tower-http": "^0.4"
```

## Development Environment

### Infrastructure
- **Containerization**: Docker + Docker Compose for development
- **Database**: PostgreSQL 14+ with automated migrations
- **Cache**: Redis 6+ for sessions and caching
- **Workflow Engine**: Temporal Server with UI at http://localhost:8088

### Service Ports

#### Backend Services
- API Gateway: http://localhost:8080
- Auth Service: http://localhost:8081
- User Service: http://localhost:8082
- File Service: http://localhost:8083
- Workflow Service: http://localhost:8084
- Tenant Service: http://localhost:8085

#### Frontend Micro-Services
- Shell Application: http://localhost:3000
- Auth Micro-App: http://localhost:3001
- Tenant Micro-App: http://localhost:3002
- File Micro-App: http://localhost:3003
- User Micro-App: http://localhost:3004
- Workflow Micro-App: http://localhost:3005

#### BFF Services
- Auth BFF: http://localhost:4001
- Tenant BFF: http://localhost:4002
- File BFF: http://localhost:4003
- User BFF: http://localhost:4004
- Workflow BFF: http://localhost:4005

#### Legacy Frontend (Deprecated)
- Monolithic Frontend: http://localhost:1420 (Vite dev server)

## Common Commands

### Development Setup
```bash
# Start entire development environment
./scripts/dev-start.sh

# Start from adx-core directory
cd adx-core && ./scripts/dev-start.sh

# Start infrastructure only
docker compose -f adx-core/infrastructure/docker/docker-compose.dev.yml up -d
```

### Backend Development
```bash
# Build all services
cargo build --workspace

# Run specific service
cargo run --bin api-gateway
cargo run --bin auth-service
cargo run --bin user-service

# Run tests
cargo test --workspace
cargo test --test integration

# Check code
cargo clippy --workspace
cargo fmt --all
```

### Frontend Development

#### Micro-Frontend Development
```bash
# Start all micro-frontends
npm run dev:all

# Start individual micro-frontends
npm run dev:shell        # Shell application
npm run dev:auth         # Auth micro-frontend
npm run dev:tenant       # Tenant micro-frontend
npm run dev:file         # File micro-frontend
npm run dev:user         # User micro-frontend
npm run dev:workflow     # Workflow micro-frontend

# Start BFF services
npm run dev:bff          # All BFF services
npm run dev:auth-bff     # Auth BFF only
npm run dev:file-bff     # File BFF only

# Building
npm run build:all        # All micro-frontends
npm run build:shell      # Shell application
npm run build:auth       # Auth micro-frontend

# Cross-platform builds
npm run build:web        # Web builds
npm run build:desktop    # Desktop builds
npm run build:mobile     # Mobile builds

# Testing
npm run test:unit        # Unit tests
npm run test:integration # Integration tests
npm run test:e2e         # End-to-end tests
```

#### Legacy Frontend (Deprecated)
```bash
cd frontend

# Development servers
npm run dev              # Web development
npm run dev:desktop      # Desktop development
npm run dev:mobile       # Mobile development

# Tauri commands
npm run tauri:dev        # Desktop app development
npm run tauri:build      # Desktop app build
```

## Architecture Patterns
- **Backend Microservices**: Each service is independently deployable with clear boundaries
- **Frontend Microservices**: Domain-aligned micro-frontends with Module Federation
- **Event-driven**: Services communicate via events and Temporal workflows
- **Multi-tenant**: Tenant isolation at database and application levels
- **API Gateway**: Single entry point with request routing and authentication
- **BFF Pattern**: Backend for Frontend services aggregate data for micro-frontends
- **Shared Libraries**: Common functionality in `adx-shared` crate and design system
- **Database Abstraction**: Trait-based repository pattern for database independence
- **Team Autonomy**: Vertical slices owned by teams (backend + frontend + BFF)