# ADX CORE - Enterprise Workflow Orchestration Platform

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/typescript-5.0+-blue.svg)](https://www.typescriptlang.org)
[![Docker](https://img.shields.io/badge/docker-ready-brightgreen.svg)](https://www.docker.com)
[![Temporal](https://img.shields.io/badge/temporal-workflow-purple.svg)](https://temporal.io)

ADX CORE is an enterprise-grade workflow orchestration platform built with Temporal-First Architecture, designed for reliable, scalable, and maintainable business process automation.

## 🚀 Quick Start

Get ADX CORE running locally in under 5 minutes:

```bash
# Clone the repository
git clone <repository-url>
cd adx-core-ai

# Initialize development environment
make init

# Start the development stack
make dev
```

Access the services:
- **Temporal UI**: http://localhost:8088
- **Shell Application**: http://localhost:3000
- **API Gateway**: http://localhost:8080
- **Grafana Dashboard**: http://localhost:3001 (admin/admin)

## 📋 Prerequisites

### System Requirements
- **macOS**: 12.0+ (Monterey or later)
- **Docker Desktop**: 4.0+ with Kubernetes enabled
- **Memory**: 8GB RAM minimum (16GB recommended)
- **CPU**: 4 cores minimum

### Required Tools
```bash
# Install via Homebrew
brew install rust node@18 git docker docker-compose kubectl helm temporal

# Verify installations
rust --version    # Should be 1.75+
node --version    # Should be 18+
docker --version  # Should be 4.0+
```

## 🏗️ Architecture Overview

### Temporal-First Design
Every business operation in ADX CORE is implemented as a Temporal workflow, ensuring:
- **Durable Execution**: Workflows survive system failures automatically
- **Complete State Management**: Full workflow state persistence and recovery
- **Audit Trail**: Every workflow step is recorded and traceable
- **Horizontal Scalability**: Workers scale independently based on demand

### Service Architecture
```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Frontend      │    │   API Gateway   │    │   Auth Service  │
│   (React Shell) │◄──►│   (Nginx)       │◄──►│   (Rust)        │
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

## 🛠️ Technology Stack

### Backend (Rust)
- **Framework**: Axum with Tower middleware
- **Database**: PostgreSQL 15+ with SQLx
- **Workflow Engine**: Temporal.io with Rust SDK
- **Caching**: Redis 7+
- **Authentication**: JWT with Argon2 password hashing
- **Monitoring**: OpenTelemetry with Prometheus/Grafana

### Frontend (TypeScript/React)
- **Architecture**: Module Federation micro-frontends
- **Framework**: React 18 with TypeScript
- **Styling**: Tailwind CSS with design system
- **State Management**: Zustand + React Query
- **Build Tool**: Vite with Module Federation

### Infrastructure
- **Local Development**: Docker Desktop with Docker Compose
- **Database**: PostgreSQL with multi-tenant isolation
- **Storage**: MinIO (S3-compatible) for local development
- **Monitoring**: Prometheus, Grafana, Jaeger
- **Container Registry**: GitHub Container Registry

## 📁 Project Structure

```
adx-core-ai/
├── backend/                    # Backend services and infrastructure
│   ├── services/              # Microservices (Auth, Workflow, File, Tenant, API Gateway)
│   ├── shared/                # Shared libraries (Types, Temporal, Database, Auth)
│   └── database/              # Migrations, seeds, and scripts
├── frontend/                  # Frontend applications and components
│   ├── apps/                  # Micro-frontends (Shell, Auth, Workflow, File, Tenant)
│   └── shared/                # Shared libraries (UI Components, API Client, State)
├── infrastructure/            # Infrastructure as code and deployment
│   ├── local/                 # Local development with Docker Desktop
│   └── cloud/                 # Cloud deployment (future)
├── tests/                     # Integration and E2E tests
├── scripts/                   # Development and deployment automation
└── docs/                      # Documentation and manuals
```

## 🚦 Development Workflow

### Common Commands
```bash
# Development lifecycle
make init                      # Initialize environment
make dev                       # Start development stack
make test                      # Run all tests
make clean                     # Clean environment

# Service management
make health-check             # Check service health
make logs                     # View service logs
make stop                     # Stop all services

# Database operations
make db-migrate               # Run migrations
make db-seed                  # Seed development data
make db-reset                 # Reset database

# Testing
make test-unit                # Unit tests only
make test-integration         # Integration tests
make test-e2e                 # End-to-end tests

# Building
make build                    # Build all services
make docker-build             # Build Docker images

# Code quality
make lint                     # Run linting
make format                   # Format code
make security-scan            # Security scanning
```

### Creating New Components
```bash
# Generate workflow template
./scripts/dev/generators/generate-workflow.sh user-notification

# Generate service scaffold
./scripts/dev/generators/generate-service.sh notification-service

# Generate frontend component
./scripts/dev/generators/generate-frontend.sh notification-app
```

## 🔧 Configuration

### Environment Variables
Copy `.env.example` to `.env` and customize:

```bash
# Database Configuration
DATABASE_URL=postgresql://adx:password@localhost:5432/adx_core
REDIS_URL=redis://localhost:6379

# Temporal Configuration
TEMPORAL_HOST=localhost:7233

# Authentication
JWT_SECRET=your-jwt-secret-key-here
JWT_EXPIRES_IN=15m

# File Storage
S3_BUCKET=adx-core-files-local
S3_ACCESS_KEY=minioadmin
S3_SECRET_KEY=minioadmin
S3_ENDPOINT=http://localhost:9000

# Monitoring
RUST_LOG=info,adx_core=debug
PROMETHEUS_URL=http://localhost:9090
JAEGER_URL=http://localhost:16686
```

### Service Ports
- **PostgreSQL**: 5432
- **Redis**: 6379
- **Temporal**: 7233
- **Temporal UI**: 8088
- **MinIO**: 9000, 9001
- **Prometheus**: 9090
- **Grafana**: 3001
- **Jaeger**: 16686
- **API Gateway**: 8080
- **Shell App**: 3000

## 🧪 Testing

### Testing Strategy
```bash
# Backend testing
cd backend/services/auth-service
cargo test                    # Unit tests
cargo test --test integration # Integration tests

# Frontend testing
cd frontend/apps/shell
npm test                      # Unit tests
npm run test:e2e             # E2E tests

# Workflow testing
cd backend/services/workflow-service
cargo test test_user_onboarding_workflow
```

### Test Categories
- **Unit Tests**: Individual component testing
- **Integration Tests**: Cross-service workflow testing
- **E2E Tests**: Complete user journey validation
- **Performance Tests**: Load and stress testing
- **Security Tests**: Authentication and authorization validation

## 🔒 Security

### Security Features
- **Multi-tenant isolation**: Complete data separation between tenants
- **JWT authentication**: Secure token-based authentication
- **RBAC**: Role-based access control with fine-grained permissions
- **Rate limiting**: Request throttling to prevent abuse
- **Audit logging**: Comprehensive security event tracking
- **Input validation**: All inputs validated at API boundaries

### Security Best Practices
- Use HTTPS in production
- Rotate JWT secrets regularly
- Monitor authentication attempts
- Enable audit logging
- Regular security scanning

## 📊 Monitoring

### Observability Stack
- **Metrics**: Prometheus for metrics collection
- **Dashboards**: Grafana for visualization
- **Tracing**: Jaeger for distributed tracing
- **Logging**: Structured logging with correlation IDs
- **Health Checks**: Automated health monitoring

### Key Metrics
- Workflow execution success/failure rates
- API response times and error rates
- Database query performance
- Authentication success/failure rates
- Resource utilization (CPU, memory, disk)

## 🚀 Deployment

### Local Development
```bash
# Complete local setup
make init
make dev

# Verify deployment
make health-check
```

### Cloud Deployment (Future)
The platform is designed for cloud deployment with:
- Terraform infrastructure as code
- Kubernetes orchestration
- Helm charts for deployment
- CI/CD pipelines with GitHub Actions

## 🤝 Contributing

### Development Setup
1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Set up development environment: `make init`
4. Make changes and test: `make test`
5. Commit changes: `git commit -m 'Add amazing feature'`
6. Push to branch: `git push origin feature/amazing-feature`
7. Open a Pull Request

### Code Standards
- **Rust**: Use `cargo fmt` and `cargo clippy`
- **TypeScript**: Follow ESLint configuration
- **Commits**: Use conventional commit messages
- **Testing**: Maintain test coverage above 80%
- **Documentation**: Update docs for API changes

## 📚 Documentation

### Available Documentation
- **[MVP Foundation Guide](docs/development/mvp-foundation-guide.md)**: Complete setup and development guide
- **[Architecture Overview](docs/architecture/mvp-overview.md)**: System architecture documentation
- **[API Documentation](docs/api/)**: Service API specifications
- **[Team Manuals](docs/development/team-manuals/)**: Team-specific implementation guides
- **[Troubleshooting](docs/development/troubleshooting.md)**: Common issues and solutions

### API Documentation
- Auth Service: http://localhost:8080/api/auth/docs
- Workflow Service: http://localhost:8080/api/workflows/docs
- File Service: http://localhost:8080/api/files/docs

## 🐛 Troubleshooting

### Common Issues

**Docker Desktop not starting**
```bash
# Restart Docker Desktop
pkill -f Docker && open -a Docker
```

**Database connection issues**
```bash
# Check PostgreSQL status
docker logs adx-postgres
make db-reset
```

**Services not responding**
```bash
# Check service health
make health-check
make logs
```

**Port conflicts**
```bash
# Check what's using ports
lsof -i :5432  # PostgreSQL
lsof -i :8080  # API Gateway
```

For detailed troubleshooting, see [docs/development/troubleshooting.md](docs/development/troubleshooting.md).

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙋‍♂️ Support

### Getting Help
- **Documentation**: Check the [docs](docs/) directory
- **Issues**: Create a GitHub issue for bugs
- **Discussions**: Use GitHub Discussions for questions
- **Discord**: Join our developer community (coming soon)

### Emergency Support
For critical issues in development:
```bash
# Emergency reset (nuclear option)
make emergency-reset

# Full diagnostic report
make troubleshoot
```

---

**Built with ❤️ by the ADX CORE Team**

*Empowering enterprises with reliable workflow orchestration*