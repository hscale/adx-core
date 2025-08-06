# ADX CORE MVP Setup Guide

This guide will help you set up the ADX CORE platform for local development. The MVP (Minimum Viable Product) includes all core services, frontend applications, and supporting infrastructure.

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Quick Start](#quick-start)
3. [Detailed Setup](#detailed-setup)
4. [Service Architecture](#service-architecture)
5. [Development Workflow](#development-workflow)
6. [Troubleshooting](#troubleshooting)
7. [Next Steps](#next-steps)

## Prerequisites

### System Requirements

- **Operating System**: macOS, Linux, or Windows with WSL2
- **Memory**: Minimum 8GB RAM (16GB recommended)
- **Storage**: At least 10GB free space
- **Network**: Internet connection for downloading dependencies

### Required Software

The setup script will install these automatically, but you can install them manually:

- **Docker Desktop** (latest version)
- **Docker Compose** (v2.0+)
- **Rust** (1.70+) with Cargo
- **Node.js** (20.x LTS) with npm/pnpm
- **Git** (2.30+)

### Optional Tools

- **VS Code** with recommended extensions
- **Temporal CLI** for workflow debugging
- **PostgreSQL client** for database access

## Quick Start

### Option 1: Automated Setup (Recommended)

```bash
# Clone the repository
git clone https://github.com/your-org/adx-core-ai.git
cd adx-core-ai

# Run the automated setup
make init

# Start the development environment
make dev
```

The automated setup will:
- Install all dependencies
- Configure Docker environment
- Start infrastructure services
- Run database migrations
- Seed test data
- Start all application services

### Option 2: Manual Setup

If you prefer to understand each step:

```bash
# 1. Install dependencies
./scripts/dev/setup/install-deps.sh

# 2. Setup Docker environment
./scripts/dev/setup/setup-docker.sh

# 3. Start infrastructure services
docker-compose up -d postgres redis temporal minio

# 4. Wait for services to be ready
sleep 30

# 5. Run database migrations
./scripts/dev/database/migrate.sh

# 6. Seed development data
./scripts/dev/database/seed.sh

# 7. Start backend services
./scripts/dev/start/start-backend.sh

# 8. Start frontend applications
./scripts/dev/start/start-frontend.sh
```

## Detailed Setup

### Step 1: Repository Setup

```bash
# Clone the repository
git clone https://github.com/your-org/adx-core-ai.git
cd adx-core-ai

# Verify directory structure
ls -la
# Should show: backend/, frontend/, infrastructure/, scripts/, etc.
```

### Step 2: Environment Configuration

Create and configure your environment file:

```bash
# Copy the example environment file
cp .env.example .env

# Edit configuration (optional - defaults work for development)
nano .env
```

Key environment variables:

```bash
# Database
DATABASE_URL=postgresql://adx:password@localhost:5432/adx_core
REDIS_URL=redis://localhost:6379

# Temporal
TEMPORAL_HOST=localhost:7233
TEMPORAL_NAMESPACE=default

# MinIO (S3-compatible storage)
MINIO_ENDPOINT=localhost:9000
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=minioadmin

# JWT Configuration
JWT_SECRET=your-super-secret-jwt-key-change-in-production
JWT_EXPIRES_IN=24h

# Service Ports
API_GATEWAY_PORT=8000
AUTH_SERVICE_PORT=8001
WORKFLOW_SERVICE_PORT=8002
FILE_SERVICE_PORT=8003
TENANT_SERVICE_PORT=8004

# Frontend Ports
SHELL_APP_PORT=3000
AUTH_APP_PORT=3001
WORKFLOW_APP_PORT=3002
```

### Step 3: Infrastructure Services

Start the core infrastructure services:

```bash
# Start infrastructure services
docker-compose up -d postgres redis temporal temporal-ui minio prometheus grafana jaeger nginx

# Verify services are running
docker-compose ps

# Check service health
make health-check
```

Infrastructure services and their ports:

| Service | Port | Purpose | URL |
|---------|------|---------|-----|
| PostgreSQL | 5432 | Primary database | N/A |
| Redis | 6379 | Caching & sessions | N/A |
| Temporal | 7233 | Workflow engine | N/A |
| Temporal UI | 8088 | Workflow monitoring | http://localhost:8088 |
| MinIO | 9000/9001 | Object storage | http://localhost:9001 |
| Prometheus | 9090 | Metrics collection | http://localhost:9090 |
| Grafana | 3001 | Dashboards | http://localhost:3001 |
| Jaeger | 16686 | Distributed tracing | http://localhost:16686 |
| Nginx | 8080 | API Gateway/Proxy | http://localhost:8080 |

### Step 4: Database Setup

Initialize the database schema and seed data:

```bash
# Run database migrations
./scripts/dev/database/migrate.sh

# Seed development data
./scripts/dev/database/seed.sh

# Verify database setup
make db-shell
# In psql: \l to list databases, \dt to list tables
```

### Step 5: Backend Services

Build and start the Rust backend services:

```bash
# Build all backend services
cd backend
cargo build --release

# Start services individually (or use the script)
./scripts/dev/start/start-backend.sh

# Verify services are running
curl http://localhost:8000/health  # API Gateway
curl http://localhost:8001/health  # Auth Service
curl http://localhost:8002/health  # Workflow Service
curl http://localhost:8003/health  # File Service
curl http://localhost:8004/health  # Tenant Service
```

Backend services:

| Service | Port | Purpose | Health Check |
|---------|------|---------|--------------|
| API Gateway | 8000 | Request routing | http://localhost:8000/health |
| Auth Service | 8001 | Authentication | http://localhost:8001/health |
| Workflow Service | 8002 | Workflow management | http://localhost:8002/health |
| File Service | 8003 | File operations | http://localhost:8003/health |
| Tenant Service | 8004 | Multi-tenancy | http://localhost:8004/health |

### Step 6: Frontend Applications

Install dependencies and start the frontend applications:

```bash
# Install frontend dependencies
pnpm install

# Start all frontend applications
./scripts/dev/start/start-frontend.sh

# Or start individually
cd frontend/apps/shell && pnpm dev &
cd frontend/apps/auth && pnpm dev &
cd frontend/apps/workflow && pnpm dev &
```

Frontend applications:

| Application | Port | Purpose | URL |
|-------------|------|---------|-----|
| Shell | 3000 | Main application shell | http://localhost:3000 |
| Auth | 3001 | Authentication UI | http://localhost:3001 |
| Workflow | 3002 | Workflow designer | http://localhost:3002 |
| File | 3003 | File management | http://localhost:3003 |
| Tenant | 3004 | Tenant administration | http://localhost:3004 |

## Service Architecture

### Backend Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Frontend      │    │   API Gateway   │    │   Auth Service  │
│   Applications  │◄──►│                 │◄──►│                 │
│                 │    │                 │    │                 │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                │                        │
                                ▼                        ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│ Workflow Service│◄──►│  File Service   │    │  Tenant Service │
│                 │    │                 │    │                 │
│                 │    │                 │    │                 │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       │                        │
         ▼                       ▼                        ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│    Temporal     │    │     MinIO       │    │   PostgreSQL    │
│   (Workflows)   │    │   (Storage)     │    │   (Database)    │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

### Frontend Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Shell Application                        │
│                  (Main Container)                          │
└─────────────────────────────────────────────────────────────┘
           │              │              │              │
           ▼              ▼              ▼              ▼
┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│   Auth      │  │  Workflow   │  │    File     │  │   Tenant    │
│Microfrontend│  │Microfrontend│  │Microfrontend│  │Microfrontend│
└─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘
```

### Data Flow

1. **User Request**: Frontend application sends request
2. **API Gateway**: Routes request to appropriate service
3. **Authentication**: Auth service validates request
4. **Business Logic**: Target service processes request
5. **Data Persistence**: Database/storage operations
6. **Response**: Result returned through the chain

## Development Workflow

### Daily Development

```bash
# Start your development day
make dev

# Check service status
make status

# View logs
make logs

# Run tests
make test

# Stop services at end of day
make stop
```

### Code Changes

1. **Backend Changes**: 
   - Edit Rust code in `backend/`
   - Services will auto-reload with `cargo-watch`
   - Run `cargo test` for unit tests

2. **Frontend Changes**:
   - Edit TypeScript/JavaScript in `frontend/apps/`
   - Hot reload is enabled by default
   - Run `pnpm test` for unit tests

3. **Database Changes**:
   - Create migration in `backend/migrations/`
   - Run `make db-migrate` to apply changes

### Testing

```bash
# Run all tests
make test

# Run specific test suites
make test-unit          # Unit tests only
make test-integration   # Integration tests only
make test-e2e          # End-to-end tests only

# Run with coverage
make test GENERATE_REPORTS=true
```

### Debugging

```bash
# View service logs
make logs-follow

# Debug specific service
docker logs -f adx-auth-service

# Access database
make db-shell

# Access Redis
make redis-cli

# View Temporal workflows
open http://localhost:8088
```

## Troubleshooting

### Common Issues

#### "Docker daemon not running"
```bash
# macOS
open /Applications/Docker.app

# Linux
sudo systemctl start docker
```

#### "Port already in use"
```bash
# Check what's using the port
lsof -i :8000

# Kill the process
kill -9 <PID>

# Or use different ports in .env file
```

#### "Database connection failed"
```bash
# Check if PostgreSQL is running
docker ps | grep postgres

# Restart PostgreSQL
docker-compose restart postgres

# Check logs
docker logs adx-postgres
```

#### "Frontend build fails"
```bash
# Clear node_modules and reinstall
rm -rf node_modules package-lock.json
pnpm install

# Check Node.js version
node --version  # Should be 20.x
```

#### "Services not responding"
```bash
# Check service health
make health-check

# Restart all services
make stop
make dev

# Check for errors
make troubleshoot
```

### Performance Issues

#### Slow startup
- Increase Docker memory allocation (8GB+)
- Use SSD storage
- Close unnecessary applications

#### High CPU usage
```bash
# Check resource usage
make status
docker stats

# Reduce parallel workers
export PARALLEL_JOBS=2
```

#### Memory issues
```bash
# Clean Docker resources
make clean
docker system prune -a

# Restart Docker
# macOS: Docker Desktop → Restart
# Linux: sudo systemctl restart docker
```

### Network Issues

#### Cannot access services
```bash
# Check if services are bound to correct interfaces
netstat -tulpn | grep :8000

# Verify Docker network
docker network ls
docker network inspect adx-network
```

#### CORS errors
- Check API Gateway configuration
- Verify frontend URLs in `nginx.conf`
- Update CORS settings in backend services

### Development Environment Reset

If you encounter persistent issues:

```bash
# Nuclear option - reset everything
make emergency-reset

# Then restart setup
make init
make dev
```

## Next Steps

### Customize Your Environment

1. **Configure IDE**:
   - Install recommended VS Code extensions
   - Set up debugging configurations
   - Configure code formatting

2. **Set up Git hooks**:
   ```bash
   # Install pre-commit hooks
   ./scripts/dev/setup/install-git-hooks.sh
   ```

3. **Configure monitoring**:
   - Access Grafana dashboards: http://localhost:3001
   - Set up alerts in Prometheus
   - Configure log aggregation

### Learn the Platform

1. **API Documentation**: Visit http://localhost:8080/docs
2. **Architecture Guide**: Read `docs/architecture/`
3. **Development Patterns**: Check `docs/development/patterns.md`
4. **Workflow Examples**: Explore `examples/workflows/`

### Start Development

1. **Create your first workflow**: Use the workflow designer
2. **Add a new service**: Follow the service template
3. **Customize the frontend**: Modify microfrontend applications
4. **Set up CI/CD**: Configure GitHub Actions

### Get Help

- **Documentation**: `docs/` directory
- **Issues**: Create GitHub issues for bugs
- **Discussions**: Join team discussions
- **Code Review**: Submit pull requests

## Useful Commands Reference

```bash
# Environment Management
make init              # Initialize development environment
make dev               # Start development stack
make stop              # Stop all services
make clean             # Clean up environment
make reset             # Reset and reinitialize

# Testing
make test              # Run all tests
make test-unit         # Unit tests only
make test-integration  # Integration tests only
make test-e2e          # End-to-end tests only
make lint              # Code linting
make format            # Code formatting

# Development
make build             # Build all services
make health-check      # Check service health
make logs              # Show service logs
make status            # Show environment status

# Database
make db-migrate        # Run migrations
make db-seed           # Seed development data
make db-reset          # Reset database
make db-shell          # Connect to database

# Monitoring
make metrics           # Open Prometheus
make dashboard         # Open Grafana
make tracing           # Open Jaeger
make temporal-ui       # Open Temporal UI

# Troubleshooting
make troubleshoot      # Run diagnostics
make emergency-reset   # Nuclear reset option
```

---

**Need help?** Check the [troubleshooting section](#troubleshooting) or create an issue in the repository.