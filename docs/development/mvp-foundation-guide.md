# ADX CORE - MVP Foundation Development Guide

## Overview

This guide provides comprehensive instructions for setting up and developing the ADX CORE platform in MVP Foundation state with Temporal-First Architecture, designed to run locally on macOS with Docker Desktop and be cloud-ready for future deployment.

## MVP Foundation Scope

The MVP Foundation includes:
- **Core Authentication & Authorization**: Multi-tenant user management with RBAC
- **Temporal Workflow Engine**: Durable workflow orchestration for all business processes
- **File Management System**: Secure file storage with workflow integration
- **Frontend Shell Application**: React-based shell with micro-frontend support
- **Database Infrastructure**: PostgreSQL with multi-tenant isolation
- **Local Development Environment**: Docker Desktop with hot-reload support
- **Basic Monitoring**: Health checks and basic observability

## Prerequisites

### System Requirements
- macOS 12.0+ (Monterey or later)
- Docker Desktop 4.0+ with Kubernetes enabled
- Node.js 18+ with npm/yarn
- Rust 1.70+ with Cargo
- Git 2.30+

### Required Tools
```bash
# Install Homebrew (if not already installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install required tools
brew install rust node@18 git docker docker-compose kubectl helm
brew install --cask docker

# Install Temporal CLI
brew install temporal

# Install cargo tools
cargo install sqlx-cli --no-default-features --features rustls,postgres
cargo install cargo-watch
```

## Architecture Overview

### Temporal-First Design

Every business operation in ADX CORE is implemented as a Temporal workflow:

```rust
// Example: User onboarding workflow
#[workflow]
pub async fn user_onboarding_workflow(
    ctx: WorkflowContext,
    input: UserOnboardingInput,
) -> Result<UserOnboardingResult, WorkflowError> {
    // Step 1: Validate user data
    let validated = ctx.activity(ValidateUserActivity { 
        user_data: input.user_data 
    }).await?;
    
    // Step 2: Create user account
    let user = ctx.activity(CreateUserActivity { 
        validated_data: validated 
    }).await?;
    
    // Step 3: Setup tenant permissions
    let permissions = ctx.activity(SetupPermissionsActivity {
        user_id: user.id,
        tenant_id: input.tenant_id,
    }).await?;
    
    // Step 4: Send welcome notification
    ctx.activity(SendWelcomeNotificationActivity {
        user_id: user.id,
        email: validated.email,
    }).await?;
    
    Ok(UserOnboardingResult {
        user_id: user.id,
        status: OnboardingStatus::Completed,
    })
}
```

### Service Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Frontend      │    │   API Gateway   │    │   Auth Service  │
│   (React Shell) │◄──►│   (Nginx/Envoy) │◄──►│   (Rust)        │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                │
                    ┌───────────┼───────────┐
                    │           │           │
         ┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
         │  Workflow       │ │  File Service   │ │  Tenant Service │
         │  Service (Rust) │ │  (Rust)         │ │  (Rust)         │
         └─────────────────┘ └─────────────────┘ └─────────────────┘
                    │           │           │
                    └───────────┼───────────┘
                                │
                    ┌─────────────────┐
                    │   Temporal      │
                    │   Cluster       │
                    └─────────────────┘
                                │
                    ┌─────────────────┐
                    │   PostgreSQL    │
                    │   Database      │
                    └─────────────────┘
```

## Project Structure

```
adx-core-ai/
├── backend/
│   ├── services/
│   │   ├── auth-service/           # Authentication & authorization
│   │   ├── workflow-service/       # Temporal workflow orchestration
│   │   ├── file-service/          # File management
│   │   ├── tenant-service/        # Multi-tenant management
│   │   └── api-gateway/           # Request routing & rate limiting
│   ├── shared/
│   │   ├── types/                 # Common type definitions
│   │   ├── temporal/              # Temporal utilities
│   │   ├── database/              # Database utilities
│   │   └── auth/                  # Authentication utilities
│   └── database/
│       ├── migrations/            # Database schema migrations
│       └── seeds/                 # Development seed data
├── frontend/
│   ├── apps/
│   │   ├── shell/                 # Main shell application
│   │   ├── auth/                  # Authentication micro-frontend
│   │   ├── workflow/              # Workflow designer
│   │   └── file/                  # File management
│   └── shared/
│       ├── ui-components/         # Shared UI components
│       ├── api-client/            # API client library
│       └── types/                 # TypeScript type definitions
├── infrastructure/
│   ├── local/                     # Local development setup
│   │   ├── docker-compose.yml     # Local services
│   │   └── temporal/              # Temporal configuration
│   └── cloud/                     # Cloud deployment (future)
├── scripts/
│   ├── dev/                       # Development scripts
│   ├── build/                     # Build scripts
│   └── deploy/                    # Deployment scripts
└── docs/
    ├── development/               # Development documentation
    └── api/                       # API documentation
```

## Local Development Setup

### 1. Clone and Initialize Repository

```bash
git clone <repository-url> adx-core-ai
cd adx-core-ai

# Initialize development environment
make init-dev
```

### 2. Start Infrastructure Services

```bash
# Start Docker Desktop
open -a Docker

# Start local infrastructure (PostgreSQL, Redis, Temporal)
docker-compose -f infrastructure/local/docker-compose.yml up -d

# Wait for services to be ready
./scripts/dev/wait-for-services.sh
```

### 3. Database Setup

```bash
# Run database migrations
cd backend
sqlx database create
sqlx migrate run --source database/migrations

# Seed development data
sqlx migrate run --source database/seeds
```

### 4. Start Backend Services

```bash
# Terminal 1: Auth Service
cd backend/services/auth-service
cargo run

# Terminal 2: Workflow Service
cd backend/services/workflow-service
cargo run

# Terminal 3: File Service
cd backend/services/file-service
cargo run

# Terminal 4: Tenant Service
cd backend/services/tenant-service
cargo run

# Terminal 5: API Gateway
cd backend/services/api-gateway
cargo run
```

### 5. Start Frontend Applications

```bash
# Terminal 6: Shell Application
cd frontend/apps/shell
npm install
npm run dev

# Terminal 7: Auth Micro-frontend
cd frontend/apps/auth
npm install
npm run dev

# Terminal 8: Workflow Micro-frontend
cd frontend/apps/workflow
npm install
npm run dev
```

## Development Workflow

### 1. Creating a New Workflow

```bash
# Generate workflow template
./scripts/dev/generate-workflow.sh user-onboarding

# Edit workflow definition
vim backend/services/workflow-service/src/workflows/user_onboarding.rs

# Add workflow tests
vim backend/services/workflow-service/tests/workflows/user_onboarding_test.rs

# Register workflow in service
vim backend/services/workflow-service/src/main.rs
```

### 2. Adding New API Endpoints

```bash
# Add handler
vim backend/services/auth-service/src/handlers/users.rs

# Add model
vim backend/services/auth-service/src/models/user.rs

# Add repository
vim backend/services/auth-service/src/repositories/user_repository.rs

# Add tests
vim backend/services/auth-service/tests/handlers/users_test.rs
```

### 3. Database Migrations

```bash
# Create new migration
sqlx migrate add create_user_profiles

# Edit migration file
vim backend/database/migrations/XXXXXX_create_user_profiles.sql

# Run migration
sqlx migrate run

# Verify migration
sqlx migrate info
```

### 4. Testing

```bash
# Run all tests
make test

# Run specific service tests
cd backend/services/auth-service
cargo test

# Run integration tests
make test-integration

# Run frontend tests
cd frontend/apps/shell
npm test
```

## Configuration

### Environment Variables

```bash
# Backend Services (.env)
DATABASE_URL=postgresql://adx:password@localhost:5432/adx_core
REDIS_URL=redis://localhost:6379
TEMPORAL_HOST=localhost:7233
JWT_SECRET=your-jwt-secret-key
S3_BUCKET=adx-core-files-local
S3_ACCESS_KEY=minioadmin
S3_SECRET_KEY=minioadmin
S3_ENDPOINT=http://localhost:9000

# Frontend Applications (.env.local)
VITE_API_URL=http://localhost:8080
VITE_TEMPORAL_UI_URL=http://localhost:8080/temporal
VITE_AUTH_REDIRECT_URL=http://localhost:3000/auth/callback
```

### Docker Compose Configuration

```yaml
# infrastructure/local/docker-compose.yml
version: '3.8'

services:
  postgres:
    image: postgres:15
    environment:
      POSTGRES_DB: adx_core
      POSTGRES_USER: adx
      POSTGRES_PASSWORD: password
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"

  temporal:
    image: temporalio/auto-setup:1.22
    environment:
      - DB=postgresql
      - DB_PORT=5432
      - POSTGRES_USER=adx
      - POSTGRES_PWD=password
      - POSTGRES_SEEDS=postgres
    ports:
      - "7233:7233"
    depends_on:
      - postgres

  temporal-ui:
    image: temporalio/ui:2.21
    environment:
      - TEMPORAL_ADDRESS=temporal:7233
    ports:
      - "8088:8080"
    depends_on:
      - temporal

  minio:
    image: minio/minio:latest
    command: server /data --console-address ":9001"
    environment:
      MINIO_ACCESS_KEY: minioadmin
      MINIO_SECRET_KEY: minioadmin
    ports:
      - "9000:9000"
      - "9001:9001"
    volumes:
      - minio_data:/data

volumes:
  postgres_data:
  minio_data:
```

## Monitoring and Observability

### Health Checks

```bash
# Check service health
curl http://localhost:8080/health

# Check Temporal cluster
temporal server health

# Check database connection
psql -h localhost -U adx -d adx_core -c "SELECT 1;"
```

### Temporal UI

Access the Temporal UI at http://localhost:8088 to:
- Monitor workflow executions
- View workflow history
- Debug failed workflows
- Analyze performance metrics

### Logs

```bash
# View service logs
docker-compose -f infrastructure/local/docker-compose.yml logs -f temporal

# View application logs
tail -f backend/services/auth-service/logs/app.log

# View aggregated logs
make logs
```

## Debugging

### Common Issues

1. **Services not starting**
   ```bash
   # Check Docker Desktop is running
   docker ps
   
   # Restart services
   docker-compose -f infrastructure/local/docker-compose.yml restart
   ```

2. **Database connection errors**
   ```bash
   # Check PostgreSQL status
   docker logs adx-core-postgres
   
   # Test connection
   psql -h localhost -U adx -d adx_core
   ```

3. **Temporal workflow failures**
   ```bash
   # Check Temporal cluster status
   temporal server health
   
   # View workflow execution in UI
   open http://localhost:8088
   ```

### Development Tools

```bash
# Auto-reload backend services
cd backend/services/auth-service
cargo watch -x run

# Hot-reload frontend
cd frontend/apps/shell
npm run dev

# Database admin interface
docker run -p 8080:80 -e PGADMIN_DEFAULT_EMAIL=admin@adx.com -e PGADMIN_DEFAULT_PASSWORD=admin dpage/pgadmin4
```

## Testing Strategy

### Unit Tests
```bash
# Backend unit tests
cd backend/services/auth-service
cargo test --lib

# Frontend unit tests
cd frontend/apps/shell
npm run test:unit
```

### Integration Tests
```bash
# API integration tests
cd backend
cargo test --test integration

# Workflow integration tests
cd backend/services/workflow-service
cargo test --test workflows
```

### End-to-End Tests
```bash
# Full E2E test suite
npm run test:e2e

# Specific workflow E2E tests
npm run test:e2e -- --spec="user-onboarding"
```

## Cloud Deployment Preparation

### Container Building
```bash
# Build all service containers
make build-containers

# Build specific service
cd backend/services/auth-service
docker build -t adx-core/auth-service:latest .
```

### Configuration Management
```bash
# Validate cloud configurations
make validate-cloud-config

# Generate deployment manifests
make generate-k8s-manifests
```

### Security Preparation
```bash
# Scan containers for vulnerabilities
make security-scan

# Validate secrets management
make validate-secrets
```

## Next Steps

Once the MVP Foundation is running locally:

1. **Add Business Workflows**: Implement specific business processes as Temporal workflows
2. **Enhance UI Components**: Build out the design system and micro-frontends
3. **Add Monitoring**: Implement comprehensive observability with Prometheus/Grafana
4. **Security Hardening**: Add advanced security features and compliance
5. **Cloud Migration**: Deploy to production cloud environment

## Support and Resources

- **Temporal Documentation**: https://docs.temporal.io/
- **Rust Documentation**: https://doc.rust-lang.org/
- **React Documentation**: https://react.dev/
- **PostgreSQL Documentation**: https://www.postgresql.org/docs/
- **Docker Documentation**: https://docs.docker.com/

## Troubleshooting

For common issues and solutions, see [Troubleshooting Guide](./troubleshooting.md).

For team-specific implementation details, refer to the individual team manuals in `docs/development/team-manuals/`.