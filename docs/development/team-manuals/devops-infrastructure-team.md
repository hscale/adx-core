# DevOps & Infrastructure Team Manual

## Team Objective

**Primary Goal**: Implement MVP Foundation infrastructure that runs seamlessly on macOS with Docker Desktop, supports Temporal-First Architecture, and provides a cloud-ready foundation for future deployment while maintaining enterprise-grade security and operational standards.

## Required Components

### MVP Foundation Infrastructure
- **Local Development Environment**: Docker Desktop with Docker Compose orchestration
- **Temporal Cluster**: Local Temporal server with UI for workflow development
- **Database Stack**: PostgreSQL with Redis for caching and session management
- **File Storage**: MinIO (S3-compatible) for local object storage
- **API Gateway**: Nginx or Envoy for local request routing and load balancing
- **Monitoring Stack**: Prometheus, Grafana, and Jaeger for observability

### Docker Desktop Integration
- **Service Orchestration**: Docker Compose for multi-service local development
- **Hot Reload Support**: Volume mounts and file watching for development workflow
- **Network Configuration**: Service discovery and inter-service communication
- **Resource Management**: Memory and CPU allocation for optimal macOS performance
- **Data Persistence**: Volume management for database and file storage

### Cloud Readiness Foundation
- **Container Standards**: Production-ready Dockerfiles with multi-stage builds
- **Configuration Management**: Environment-based configuration with secrets support
- **Infrastructure as Code**: Terraform modules prepared for cloud deployment
- **Kubernetes Manifests**: Helm charts and Kustomize overlays for cloud deployment
- **CI/CD Preparation**: GitHub Actions workflows for automated deployment

### Development Experience
- **One-Command Setup**: Single command to start entire development environment
- **Health Monitoring**: Automated health checks and service dependency verification
- **Debugging Support**: Log aggregation and debugging tools integration
- **Performance Optimization**: Resource allocation tuned for local development
- **Team Collaboration**: Shared configurations and development standards

## Code Guidelines

### Infrastructure Principles
- **Infrastructure as Code**: All infrastructure defined in version-controlled code
- **Immutable infrastructure**: Treat infrastructure as disposable and reproducible
- **Security by design**: Security controls built into infrastructure from the ground up
- **Observability first**: Comprehensive monitoring and logging for all components
- **Cost optimization**: Resource efficiency and cost-aware infrastructure design

### Technology Stack
- **Local Orchestration**: Docker Desktop with Docker Compose v2
- **Containerization**: Docker with multi-stage builds optimized for development
- **Database**: PostgreSQL 15+ with Redis 7+ for caching
- **Workflow Engine**: Temporal.io cluster with Web UI
- **Storage**: MinIO for S3-compatible object storage
- **Monitoring**: Prometheus + Grafana + Jaeger (lightweight local setup)
- **API Gateway**: Nginx with dynamic upstream configuration
- **Service Discovery**: Docker DNS with health check integration

### Local Development Standards

```yaml
# Docker Compose service definition standard
version: '3.8'

services:
  service-name:
    build:
      context: ./backend/services/service-name
      dockerfile: Dockerfile
      target: development  # Multi-stage build target
    environment:
      - RUST_LOG=debug
      - DATABASE_URL=postgresql://adx:password@postgres:5432/adx_core
      - TEMPORAL_HOST=temporal:7233
      - REDIS_URL=redis://redis:6379
    volumes:
      - ./backend/services/service-name/src:/app/src:ro
      - cargo_cache:/usr/local/cargo/registry
    ports:
      - "8081:8080"
    depends_on:
      postgres:
        condition: service_healthy
      temporal:
        condition: service_started
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 30s
      timeout: 10s
      retries: 3
      start_period: 40s
    restart: unless-stopped
    networks:
      - adx-network

# Multi-stage Dockerfile standard for Rust services
FROM rust:1.75-alpine AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM rust:1.75-alpine AS development
WORKDIR /app
RUN cargo install cargo-watch
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch
COPY src ./src
CMD ["cargo", "watch", "-x", "run"]

FROM alpine:latest AS production
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/service /usr/local/bin/service
CMD ["service"]
```

### Infrastructure Configuration Standards

```bash
# Environment variable naming convention
ADX_SERVICE_NAME_CONFIG_KEY=value
ADX_AUTH_JWT_SECRET=your-secret-here
ADX_DB_HOST=postgres
ADX_TEMPORAL_HOST=temporal:7233

# Health check endpoint standard
GET /health
{
  "status": "healthy",
  "version": "1.0.0",
  "dependencies": {
    "database": "healthy",
    "temporal": "healthy",
    "redis": "healthy"
  }
}

# Service discovery pattern
# Services accessible by name within Docker network
# External access via port mapping
```

### Development Automation Standards

```yaml
# Local development automation with Make
# Makefile standard for common operations
.PHONY: init dev test clean

init:
	@echo "Initializing ADX CORE development environment..."
	./scripts/dev/setup/install-deps.sh
	./scripts/dev/setup/setup-docker.sh
	docker-compose -f infrastructure/local/docker-compose.yml up -d
	./scripts/dev/database/migrate.sh
	./scripts/dev/database/seed.sh

dev:
	@echo "Starting development environment..."
	docker-compose -f infrastructure/local/docker-compose.yml up -d
	./scripts/dev/start/start-backend.sh &
	./scripts/dev/start/start-frontend.sh &
	wait

test:
	@echo "Running all tests..."
	./scripts/dev/testing/test-all.sh

test-unit:
	@echo "Running unit tests..."
	./scripts/dev/testing/test-unit.sh

test-integration:
	@echo "Running integration tests..."
	./scripts/dev/testing/test-integration.sh

clean:
	@echo "Cleaning development environment..."
	docker-compose -f infrastructure/local/docker-compose.yml down -v
	docker system prune -f
	./scripts/dev/utils/clean.sh

# Development scripts structure
scripts/
├── dev/
│   ├── setup/
│   │   ├── install-deps.sh      # Install all dependencies
│   │   ├── setup-docker.sh      # Configure Docker Desktop
│   │   └── init-database.sh     # Initialize database
│   ├── start/
│   │   ├── start-all.sh         # Start complete stack
│   │   ├── start-backend.sh     # Start backend services
│   │   └── start-frontend.sh    # Start frontend apps
│   └── utils/
│       ├── health-check.sh      # Check service health
│       ├── logs.sh              # Aggregate logs
│       └── clean.sh             # Clean build artifacts
```

### GitHub Actions for CI/CD (Cloud Deployment)

```yaml
# Simplified CI workflow for MVP
name: MVP CI/CD

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Setup development environment
        run: |
          make init
          sleep 30  # Wait for services to be ready
      
      - name: Run tests
        run: make test
      
      - name: Health check
        run: ./scripts/dev/utils/health-check.sh

  build:
    needs: test
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Build containers
        run: |
          ./scripts/build/build-docker.sh
      
      - name: Security scan
        run: |
          ./scripts/security/scan-vulnerabilities.sh

  # Cloud deployment jobs (future implementation)
  deploy-staging:
    needs: build
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    environment: staging
    steps:
      - name: Deploy to staging
        run: echo "Cloud deployment not yet implemented"
```

## File Paths

### MVP Infrastructure Structure
```
infrastructure/
├── local/                                # Local development with Docker Desktop
│   ├── docker-compose.yml                # Main development stack
│   ├── docker-compose.override.yml       # Local development overrides
│   ├── .env.example                      # Environment variables template
│   ├── postgres/
│   │   ├── init/
│   │   │   ├── 01-init-database.sql      # Database initialization
│   │   │   └── 02-init-temporal.sql      # Temporal database setup
│   │   └── postgresql.conf               # PostgreSQL configuration
│   ├── temporal/
│   │   ├── temporal-server.yml           # Temporal server configuration
│   │   ├── temporal-ui.yml               # Temporal UI configuration
│   │   └── namespace-config.yml          # Development namespace
│   ├── redis/
│   │   └── redis.conf                    # Redis configuration
│   ├── minio/
│   │   ├── config.json                   # MinIO S3-compatible storage
│   │   └── policies/                     # Bucket policies
│   ├── nginx/
│   │   ├── nginx.conf                    # Main Nginx configuration
│   │   ├── upstreams.conf                # Backend service routing
│   │   └── ssl/                          # Local SSL certificates
│   ├── monitoring/
│   │   ├── prometheus/
│   │   │   ├── prometheus.yml            # Prometheus configuration
│   │   │   └── rules/                    # Alert rules for development
│   │   ├── grafana/
│   │   │   ├── datasources/              # Data source configurations
│   │   │   ├── dashboards/               # MVP dashboards
│   │   │   │   ├── temporal-dashboard.json
│   │   │   │   ├── system-dashboard.json
│   │   │   │   └── api-dashboard.json
│   │   │   └── provisioning/             # Auto-provisioning config
│   │   └── jaeger/
│   │       └── jaeger-config.yml         # Distributed tracing config
│   └── scripts/
│       ├── start.sh                      # Start local environment
│       ├── stop.sh                       # Stop local environment
│       ├── reset.sh                      # Reset and clean environment
│       ├── backup.sh                     # Backup local data
│       ├── restore.sh                    # Restore from backup
│       └── health-check.sh               # Verify all services healthy
│
├── cloud/                                # Cloud deployment (future MVP+)
│   ├── terraform/                        # Cloud infrastructure as code
│   │   ├── modules/
│   │   │   ├── temporal-cloud/           # Temporal Cloud integration
│   │   │   ├── database/                 # Managed PostgreSQL
│   │   │   ├── kubernetes/               # EKS/GKE/AKS cluster
│   │   │   ├── storage/                  # Object storage (S3/GCS/Azure)
│   │   │   └── monitoring/               # Cloud monitoring setup
│   │   ├── environments/
│   │   │   ├── staging/                  # Staging environment
│   │   │   └── production/               # Production environment
│   │   └── shared/                       # Shared cloud resources
│   ├── kubernetes/
│   │   ├── base/                         # Base Kubernetes manifests
│   │   ├── overlays/                     # Environment-specific overlays
│   │   └── helm-charts/
│   │       ├── adx-core/                 # Main application chart
│   │       └── temporal/                 # Temporal deployment chart
│   └── monitoring/
│       ├── prometheus/                   # Production monitoring
│       ├── grafana/                      # Production dashboards
│       └── jaeger/                       # Production tracing
│
└── scripts/                              # Infrastructure automation
    ├── local/
    │   ├── setup-mac.sh                  # macOS-specific setup
    │   ├── setup-docker.sh               # Docker Desktop configuration
    │   ├── install-deps.sh               # Install development dependencies
    │   └── troubleshoot.sh               # Common issue resolution
    ├── build/
    │   ├── build-containers.sh           # Build all container images
    │   ├── tag-images.sh                 # Tag images for deployment
    │   └── push-images.sh                # Push to container registry
    └── cloud/                            # Cloud deployment scripts (future)
        ├── deploy-staging.sh
        ├── deploy-production.sh
        └── rollback.sh
```

### Core Docker Compose Configuration

```yaml
# infrastructure/local/docker-compose.yml
version: '3.8'

networks:
  adx-network:
    driver: bridge

volumes:
  postgres_data:
  redis_data:
  minio_data:
  temporal_data:
  grafana_data:
  prometheus_data:

services:
  # Core Database
  postgres:
    image: postgres:15-alpine
    container_name: adx-postgres
    environment:
      POSTGRES_DB: adx_core
      POSTGRES_USER: adx
      POSTGRES_PASSWORD: password
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./postgres/init:/docker-entrypoint-initdb.d
      - ./postgres/postgresql.conf:/etc/postgresql/postgresql.conf
    networks:
      - adx-network
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U adx -d adx_core"]
      interval: 10s
      timeout: 5s
      retries: 5

  # Redis for caching and sessions
  redis:
    image: redis:7-alpine
    container_name: adx-redis
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
      - ./redis/redis.conf:/etc/redis/redis.conf
    command: redis-server /etc/redis/redis.conf
    networks:
      - adx-network
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  # Temporal Server
  temporal:
    image: temporalio/auto-setup:1.22
    container_name: adx-temporal
    environment:
      - DB=postgresql
      - DB_PORT=5432
      - POSTGRES_USER=adx
      - POSTGRES_PWD=password
      - POSTGRES_SEEDS=postgres
      - DYNAMIC_CONFIG_FILE_PATH=config/dynamicconfig/development.yaml
    ports:
      - "7233:7233"
    volumes:
      - ./temporal:/etc/temporal/config/dynamicconfig
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - adx-network

  # Temporal UI
  temporal-ui:
    image: temporalio/ui:2.21
    container_name: adx-temporal-ui
    environment:
      - TEMPORAL_ADDRESS=temporal:7233
      - TEMPORAL_CORS_ORIGINS=http://localhost:3000
    ports:
      - "8088:8080"
    depends_on:
      - temporal
    networks:
      - adx-network

  # MinIO for local S3-compatible storage
  minio:
    image: minio/minio:latest
    container_name: adx-minio
    command: server /data --console-address ":9001"
    environment:
      MINIO_ACCESS_KEY: minioadmin
      MINIO_SECRET_KEY: minioadmin
    ports:
      - "9000:9000"
      - "9001:9001"
    volumes:
      - minio_data:/data
    networks:
      - adx-network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:9000/minio/health/live"]
      interval: 30s
      timeout: 10s
      retries: 3

  # Prometheus for metrics
  prometheus:
    image: prom/prometheus:latest
    container_name: adx-prometheus
    ports:
      - "9090:9090"
    volumes:
      - ./monitoring/prometheus/prometheus.yml:/etc/prometheus/prometheus.yml
      - ./monitoring/prometheus/rules:/etc/prometheus/rules
      - prometheus_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--web.console.libraries=/usr/share/prometheus/console_libraries'
      - '--web.console.templates=/usr/share/prometheus/consoles'
      - '--web.enable-lifecycle'
    networks:
      - adx-network

  # Grafana for dashboards
  grafana:
    image: grafana/grafana:latest
    container_name: adx-grafana
    ports:
      - "3001:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    volumes:
      - grafana_data:/var/lib/grafana
      - ./monitoring/grafana/datasources:/etc/grafana/provisioning/datasources
      - ./monitoring/grafana/dashboards:/etc/grafana/provisioning/dashboards
    networks:
      - adx-network

  # Jaeger for distributed tracing
  jaeger:
    image: jaegertracing/all-in-one:latest
    container_name: adx-jaeger
    ports:
      - "16686:16686"
      - "14268:14268"
    environment:
      - COLLECTOR_OTLP_ENABLED=true
    networks:
      - adx-network
```

### CI/CD Workflows
```
.github/
├── workflows/
│   ├── ci.yml                           # Continuous integration workflow
│   ├── cd.yml                           # Continuous deployment workflow
│   ├── security-scan.yml                # Security scanning workflow
│   ├── dependency-update.yml            # Dependency update automation
│   ├── performance-test.yml             # Performance testing workflow
│   └── infrastructure.yml               # Infrastructure deployment workflow
├── actions/
│   ├── setup-rust/
│   │   ├── action.yml                   # Custom Rust setup action
│   │   └── README.md                    # Action documentation
│   ├── setup-node/
│   │   ├── action.yml                   # Custom Node.js setup action
│   │   └── README.md                    # Action documentation
│   └── deploy-to-k8s/
│       ├── action.yml                   # Custom Kubernetes deploy action
│       ├── deploy.sh                    # Deployment script
│       └── README.md                    # Action documentation
└── templates/
    ├── bug_report.md                    # Bug report template
    ├── feature_request.md               # Feature request template
    └── pull_request_template.md         # Pull request template
```

## Implementation Priorities

### Phase 1: Local MVP Foundation (Week 1-2)
1. **Docker Desktop Setup**: Complete local development environment with Docker Compose
2. **Temporal Integration**: Local Temporal cluster with UI for workflow development
3. **Database Foundation**: PostgreSQL with Redis, including migration system
4. **Service Discovery**: Nginx-based API gateway for local service routing
5. **Basic Monitoring**: Prometheus, Grafana, and Jaeger for local observability

### Phase 2: Development Experience (Week 3-4)
1. **Development Automation**: Make targets and scripts for common development tasks
2. **Hot Reload System**: File watching and automatic service restart for development
3. **Health Monitoring**: Comprehensive health checks and dependency verification
4. **Debugging Tools**: Log aggregation and debugging utilities integration
5. **Team Onboarding**: Documentation and automated setup for new team members

### Phase 3: Cloud Readiness (Week 5-6)
1. **Container Optimization**: Production-ready Dockerfiles and build optimization
2. **Configuration Management**: Environment-based configuration with secrets support
3. **Infrastructure Code**: Terraform modules prepared for cloud deployment
4. **CI/CD Foundation**: GitHub Actions workflows for automated testing and deployment
5. **Security Hardening**: Security scanning, vulnerability assessment, and compliance prep

## Key Deliverables

### Local Development Platform
- Complete Docker Desktop-based development environment
- One-command setup and teardown for the entire stack
- Temporal cluster with UI for workflow development and debugging
- PostgreSQL with Redis for data persistence and caching
- MinIO for S3-compatible local object storage
- Nginx API gateway for service routing and load balancing
- Comprehensive monitoring with Prometheus, Grafana, and Jaeger

### Development Experience Tools
- Automated setup scripts for macOS with Docker Desktop
- Hot reload and file watching for rapid development cycles
- Health check automation and service dependency verification
- Log aggregation and centralized debugging utilities
- Make targets for common development operations
- Troubleshooting guides and automated issue resolution

### Cloud Migration Foundation
- Production-ready container images with multi-stage builds
- Environment-based configuration management with secrets support
- Terraform modules prepared for cloud infrastructure deployment
- Kubernetes manifests and Helm charts for orchestration
- GitHub Actions workflows for CI/CD automation
- Security scanning and vulnerability assessment integration

## Testing Requirements

### Infrastructure Testing
```hcl
# Terraform testing with Terratest
package test

import (
    "testing"
    "github.com/gruntwork-io/terratest/modules/terraform"
    "github.com/stretchr/testify/assert"
)

func TestInfrastructureDeployment(t *testing.T) {
    terraformOptions := &terraform.Options{
        TerraformDir: "../terraform/environments/test",
        Vars: map[string]interface{}{
            "environment": "test",
            "region":      "us-west-2",
        },
    }

    defer terraform.Destroy(t, terraformOptions)
    terraform.InitAndApply(t, terraformOptions)

    // Test database endpoint
    dbEndpoint := terraform.Output(t, terraformOptions, "database_endpoint")
    assert.NotEmpty(t, dbEndpoint)

    // Test Kubernetes cluster
    clusterName := terraform.Output(t, terraformOptions, "cluster_name")
    assert.NotEmpty(t, clusterName)
}
```

### Pipeline Testing
- Unit tests for Terraform modules and configurations
- Integration tests for deployed infrastructure
- End-to-end tests for CI/CD pipeline functionality
- Security compliance tests for infrastructure and deployments
- Performance tests for infrastructure under load

### Monitoring Testing
- Alert functionality testing with synthetic events
- Dashboard accuracy testing with known data sets
- Log aggregation and search functionality testing
- Tracing system validation across service boundaries
- Backup and recovery procedure testing

## Security Guidelines

### Infrastructure Security
- Network segmentation with proper security groups and NACLs
- Encryption at rest and in transit for all data
- Regular security scanning and vulnerability assessments
- Least privilege access principles for all resources
- Audit logging for all infrastructure changes

### CI/CD Security
```yaml
# Security scanning in CI/CD pipeline
security-scan:
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4
    
    - name: Container image security scan
      uses: aquasecurity/trivy-action@master
      with:
        image-ref: ${{ env.REGISTRY }}/${{ env.IMAGE_NAME }}:${{ github.sha }}
        format: 'sarif'
        output: 'trivy-results.sarif'
    
    - name: Infrastructure security scan
      uses: aquasecurity/tfsec-action@v1.0.0
      with:
        working_directory: infrastructure/terraform
    
    - name: Secret scanning
      uses: trufflesecurity/trufflehog@main
      with:
        path: ./
        base: main
        head: HEAD
```

### Access Control
- Multi-factor authentication for all administrative access
- Role-based access control with regular access reviews
- Service account management with rotation policies
- API key and token management with expiration
- Audit trails for all administrative actions

## Performance Optimization

### Resource Optimization
- Horizontal pod autoscaling based on CPU and memory metrics
- Vertical pod autoscaling for resource right-sizing
- Cluster autoscaling for dynamic node management
- Resource quotas and limits for cost control
- Performance monitoring and optimization recommendations

### Cost Management
```hcl
# Cost optimization with resource tagging
resource "aws_instance" "app_server" {
  instance_type = var.instance_type
  
  tags = merge(local.common_tags, {
    CostCenter    = var.cost_center
    Environment   = var.environment
    Owner         = var.team_owner
    AutoShutdown  = var.auto_shutdown_enabled
  })
}

# Cost monitoring with CloudWatch
resource "aws_cloudwatch_metric_alarm" "high_cost" {
  alarm_name          = "high-monthly-cost"
  comparison_operator = "GreaterThanThreshold"
  evaluation_periods  = "1"
  metric_name         = "EstimatedCharges"
  namespace           = "AWS/Billing"
  period              = "86400"
  statistic           = "Maximum"
  threshold           = var.cost_threshold
  alarm_description   = "This metric monitors monthly cost"
  alarm_actions       = [aws_sns_topic.alerts.arn]
}
```

### Monitoring and Alerting
- Real-time performance metrics and alerting
- Capacity planning and trend analysis
- Service level objective (SLO) monitoring
- Error budget tracking and alerting
- Performance regression detection and alerts

This manual provides comprehensive guidance for implementing and maintaining a world-class DevOps and infrastructure platform that supports the ADX CORE ecosystem with reliability, security, and operational excellence.