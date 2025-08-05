# ADX CORE Technology Stack

## Backend Architecture
- **Language**: Rust 1.88+ with async/await for high-performance concurrent processing
- **Framework**: Axum for HTTP services with middleware support
- **Workflow Engine**: Temporal.io for all multi-step processes, state management, and distributed workflows
- **Database**: PostgreSQL (primary) + Redis (caching/sessions) with database abstraction via Rust traits
- **Authentication**: JWT tokens with bcrypt password hashing
- **Observability**: Structured logging (serde_json), OpenTelemetry tracing, Prometheus metrics

## Frontend Architecture
- **Framework**: React 18+ with TypeScript
- **Styling**: TailwindCSS with PostCSS
- **Build Tool**: Vite for fast development and building
- **Cross-Platform**: Tauri 2.0 for native desktop (Windows, macOS, Linux) and mobile (iOS, Android)
- **State Management**: Zustand, React Query (@tanstack/react-query)
- **UI Components**: Headless UI, Framer Motion, Lucide React icons
- **Internationalization**: react-i18next with browser language detection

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

### Frontend
```json
"react": "^18.2.0"
"typescript": "^5.2.2"
"vite": "^5.0.0"
"@tauri-apps/api": "^2.0.0-beta.0"
"tailwindcss": "^3.3.6"
"@tanstack/react-query": "^5.8.4"
"react-router-dom": "^6.20.1"
"react-i18next": "^13.5.0"
"zustand": "^4.4.7"
```

## Development Environment

### Infrastructure
- **Containerization**: Docker + Docker Compose for development
- **Database**: PostgreSQL 14+ with automated migrations
- **Cache**: Redis 6+ for sessions and caching
- **Workflow Engine**: Temporal Server with UI at http://localhost:8088

### Service Ports
- API Gateway: http://localhost:8080
- Auth Service: http://localhost:8081
- User Service: http://localhost:8082
- File Service: http://localhost:8083
- Workflow Service: http://localhost:8084
- Tenant Service: http://localhost:8085
- Frontend: http://localhost:1420 (Vite dev server)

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
```bash
cd frontend

# Development servers
npm run dev              # Web development
npm run dev:desktop      # Desktop development
npm run dev:mobile       # Mobile development

# Building
npm run build            # Web build
npm run build:desktop    # Desktop build
npm run build:mobile     # Mobile build

# Tauri commands
npm run tauri:dev        # Desktop app development
npm run tauri:build      # Desktop app build

# Testing
npm run test
npm run lint
```

## Architecture Patterns
- **Microservices**: Each service is independently deployable with clear boundaries
- **Event-driven**: Services communicate via events and Temporal workflows
- **Multi-tenant**: Tenant isolation at database and application levels
- **API Gateway**: Single entry point with request routing and authentication
- **Shared Libraries**: Common functionality in `adx-shared` crate
- **Database Abstraction**: Trait-based repository pattern for database independence