# ADX CORE - Development Makefile
# Provides common development tasks for the MVP Foundation
# Run 'make help' to see all available targets

.PHONY: help init dev clean test build docker-build health-check logs

# Default target
.DEFAULT_GOAL := help

# Colors for output
CYAN := \033[36m
GREEN := \033[32m
YELLOW := \033[33m
RED := \033[31m
RESET := \033[0m

# Project configuration
PROJECT_NAME := adx-core
COMPOSE_FILE := docker-compose.yml
BACKEND_SERVICES := auth-service workflow-service file-service tenant-service api-gateway
FRONTEND_APPS := shell auth workflow file tenant

help: ## Show this help message
	@echo "$(CYAN)ADX CORE - MVP Foundation Development$(RESET)"
	@echo ""
	@echo "$(GREEN)Available targets:$(RESET)"
	@awk 'BEGIN {FS = ":.*##"} /^[a-zA-Z_-]+:.*##/ { printf "  $(CYAN)%-20s$(RESET) %s\n", $$1, $$2 }' $(MAKEFILE_LIST)
	@echo ""
	@echo "$(YELLOW)Quick Start:$(RESET)"
	@echo "  1. make init     # Initialize development environment"
	@echo "  2. make dev      # Start development stack"
	@echo "  3. make test     # Run tests"
	@echo "  4. make clean    # Clean up when done"

init: ## Initialize development environment
	@echo "$(GREEN)🚀 Initializing ADX CORE development environment...$(RESET)"
	@./scripts/dev/setup/install-deps.sh
	@./scripts/dev/setup/setup-docker.sh
	@docker-compose pull
	@docker-compose up -d postgres redis temporal minio
	@echo "$(YELLOW)⏳ Waiting for services to be ready...$(RESET)"
	@sleep 30
	@./scripts/dev/database/migrate.sh
	@./scripts/dev/database/seed.sh
	@echo "$(GREEN)✅ Development environment initialized!$(RESET)"

dev: ## Start development environment
	@echo "$(GREEN)🏗️ Starting ADX CORE development stack...$(RESET)"
	@docker-compose up -d
	@echo "$(YELLOW)⏳ Waiting for infrastructure services...$(RESET)"
	@sleep 20
	@./scripts/dev/utils/health-check.sh
	@echo "$(GREEN)✅ Infrastructure ready! Starting application services...$(RESET)"
	@./scripts/dev/start/start-backend.sh &
	@./scripts/dev/start/start-frontend.sh &
	@echo "$(GREEN)🎉 Development environment is running!$(RESET)"
	@echo ""
	@echo "$(CYAN)Available services:$(RESET)"
	@echo "  • Temporal UI:     http://localhost:8088"
	@echo "  • Grafana:         http://localhost:3001 (admin/admin)"
	@echo "  • Prometheus:      http://localhost:9090"
	@echo "  • Jaeger:          http://localhost:16686"
	@echo "  • MinIO Console:   http://localhost:9001 (minioadmin/minioadmin)"
	@echo "  • Shell App:       http://localhost:3000"
	@echo "  • API Gateway:     http://localhost:8080"

stop: ## Stop all services
	@echo "$(YELLOW)🛑 Stopping ADX CORE services...$(RESET)"
	@docker-compose down
	@pkill -f "cargo run" || true
	@pkill -f "npm run dev" || true
	@echo "$(GREEN)✅ All services stopped$(RESET)"

clean: ## Clean up development environment
	@echo "$(RED)🧹 Cleaning up development environment...$(RESET)"
	@docker-compose down -v --remove-orphans
	@docker system prune -f
	@./scripts/dev/utils/clean.sh
	@echo "$(GREEN)✅ Environment cleaned$(RESET)"

reset: clean init ## Reset and reinitialize environment
	@echo "$(GREEN)🔄 Environment reset complete$(RESET)"

test: ## Run all tests
	@echo "$(GREEN)🧪 Running ADX CORE test suite...$(RESET)"
	@./scripts/dev/testing/test-all.sh

test-unit: ## Run unit tests only
	@echo "$(GREEN)🧪 Running unit tests...$(RESET)"
	@./scripts/dev/testing/test-unit.sh

test-integration: ## Run integration tests only
	@echo "$(GREEN)🧪 Running integration tests...$(RESET)"
	@./scripts/dev/testing/test-integration.sh

test-e2e: ## Run end-to-end tests
	@echo "$(GREEN)🧪 Running E2E tests...$(RESET)"
	@./scripts/dev/testing/test-e2e.sh

build: ## Build all services
	@echo "$(GREEN)🔨 Building ADX CORE services...$(RESET)"
	@./scripts/build/build-all.sh

build-backend: ## Build backend services only
	@echo "$(GREEN)🔨 Building backend services...$(RESET)"
	@./scripts/build/build-backend.sh

build-frontend: ## Build frontend applications only
	@echo "$(GREEN)🔨 Building frontend applications...$(RESET)"
	@./scripts/build/build-frontend.sh

docker-build: ## Build Docker images
	@echo "$(GREEN)🐳 Building Docker images...$(RESET)"
	@./scripts/build/build-docker.sh

lint: ## Run code linting
	@echo "$(GREEN)🔍 Running code linting...$(RESET)"
	@cd backend && cargo clippy --all-targets --all-features -- -D warnings
	@cd frontend/apps/shell && npm run lint
	@cd frontend/apps/auth && npm run lint || true
	@cd frontend/apps/workflow && npm run lint || true

format: ## Format code
	@echo "$(GREEN)✨ Formatting code...$(RESET)"
	@cd backend && cargo fmt
	@cd frontend/apps/shell && npm run format || true
	@cd frontend/apps/auth && npm run format || true
	@cd frontend/apps/workflow && npm run format || true

health-check: ## Check health of all services
	@echo "$(GREEN)🏥 Checking service health...$(RESET)"
	@./scripts/dev/utils/health-check.sh

logs: ## Show logs from all services
	@echo "$(GREEN)📋 Showing service logs...$(RESET)"
	@./scripts/dev/utils/logs.sh

logs-follow: ## Follow logs from all services
	@echo "$(GREEN)📋 Following service logs...$(RESET)"
	@docker-compose logs -f

db-migrate: ## Run database migrations
	@echo "$(GREEN)🗄️ Running database migrations...$(RESET)"
	@./scripts/dev/database/migrate.sh

db-seed: ## Seed database with development data
	@echo "$(GREEN)🌱 Seeding database...$(RESET)"
	@./scripts/dev/database/seed.sh

db-reset: ## Reset database
	@echo "$(YELLOW)🗄️ Resetting database...$(RESET)"
	@./scripts/dev/database/reset.sh

backup: ## Backup development data
	@echo "$(GREEN)💾 Backing up development data...$(RESET)"
	@./scripts/dev/utils/backup.sh

restore: ## Restore development data
	@echo "$(GREEN)🔄 Restoring development data...$(RESET)"
	@./scripts/dev/utils/restore.sh

generate-workflow: ## Generate new workflow template
	@echo "$(GREEN)⚡ Generating workflow template...$(RESET)"
	@./scripts/dev/generators/generate-workflow.sh

generate-service: ## Generate new service template
	@echo "$(GREEN)🔧 Generating service template...$(RESET)"
	@./scripts/dev/generators/generate-service.sh

docs: ## Generate documentation
	@echo "$(GREEN)📖 Generating documentation...$(RESET)"
	@cd backend && cargo doc --no-deps --open

security-scan: ## Run security scanning
	@echo "$(GREEN)🔒 Running security scan...$(RESET)"
	@cd backend && cargo audit
	@cd frontend/apps/shell && npm audit || true

update-deps: ## Update dependencies
	@echo "$(GREEN)📦 Updating dependencies...$(RESET)"
	@cd backend && cargo update
	@cd frontend/apps/shell && npm update || true
	@cd frontend/apps/auth && npm update || true
	@cd frontend/apps/workflow && npm update || true

# Database specific targets
db-shell: ## Connect to database shell
	@echo "$(GREEN)🗄️ Connecting to database...$(RESET)"
	@docker exec -it adx-postgres psql -U adx -d adx_core

redis-cli: ## Connect to Redis CLI
	@echo "$(GREEN)🔴 Connecting to Redis...$(RESET)"
	@docker exec -it adx-redis redis-cli

temporal-cli: ## Open Temporal CLI
	@echo "$(GREEN)⏰ Opening Temporal CLI...$(RESET)"
	@docker exec -it adx-temporal tctl

# Monitoring targets
metrics: ## Show Prometheus metrics
	@echo "$(GREEN)📊 Opening Prometheus...$(RESET)"
	@open http://localhost:9090 || echo "Open http://localhost:9090 in your browser"

dashboard: ## Show Grafana dashboard
	@echo "$(GREEN)📈 Opening Grafana...$(RESET)"
	@open http://localhost:3001 || echo "Open http://localhost:3001 in your browser"

tracing: ## Show Jaeger tracing
	@echo "$(GREEN)🔍 Opening Jaeger...$(RESET)"
	@open http://localhost:16686 || echo "Open http://localhost:16686 in your browser"

temporal-ui: ## Show Temporal UI
	@echo "$(GREEN)⏰ Opening Temporal UI...$(RESET)"
	@open http://localhost:8088 || echo "Open http://localhost:8088 in your browser"

# Development workflow targets
workflow-test: ## Test a specific workflow
	@echo "$(GREEN)⚡ Testing workflow...$(RESET)"
	@cd backend/services/workflow-service && cargo test $(WORKFLOW)

service-test: ## Test a specific service
	@echo "$(GREEN)🔧 Testing service...$(RESET)"
	@cd backend/services/$(SERVICE) && cargo test

app-test: ## Test a specific frontend app
	@echo "$(GREEN)🎨 Testing frontend app...$(RESET)"
	@cd frontend/apps/$(APP) && npm test

# Emergency targets
emergency-reset: ## Emergency reset (nuclear option)
	@echo "$(RED)☢️ EMERGENCY RESET - This will destroy ALL local data!$(RESET)"
	@echo "$(RED)Press Ctrl+C to cancel, or wait 10 seconds to proceed...$(RESET)"
	@sleep 10
	@docker-compose down -v --remove-orphans
	@docker system prune -af
	@docker volume prune -f
	@./scripts/dev/utils/clean.sh
	@echo "$(GREEN)✅ Emergency reset complete$(RESET)"

troubleshoot: ## Run troubleshooting diagnostics
	@echo "$(GREEN)🔧 Running troubleshooting diagnostics...$(RESET)"
	@./scripts/dev/utils/troubleshoot.sh

# Version information
version: ## Show version information
	@echo "$(CYAN)ADX CORE MVP Foundation$(RESET)"
	@echo "Version: 0.1.0"
	@echo "Rust version: $(shell rustc --version 2>/dev/null || echo 'Not installed')"
	@echo "Node version: $(shell node --version 2>/dev/null || echo 'Not installed')"
	@echo "Docker version: $(shell docker --version 2>/dev/null || echo 'Not installed')"
	@echo "Docker Compose version: $(shell docker-compose --version 2>/dev/null || echo 'Not installed')"

# CI/CD simulation
ci-test: ## Simulate CI pipeline
	@echo "$(GREEN)🔄 Simulating CI pipeline...$(RESET)"
	@make lint
	@make test-unit
	@make build
	@make security-scan
	@echo "$(GREEN)✅ CI pipeline simulation complete$(RESET)"

# Environment status
status: ## Show environment status
	@echo "$(CYAN)ADX CORE Environment Status$(RESET)"
	@echo ""
	@echo "$(GREEN)Docker Services:$(RESET)"
	@docker-compose ps
	@echo ""
	@echo "$(GREEN)Service Health:$(RESET)"
	@./scripts/dev/utils/health-check.sh
	@echo ""
	@echo "$(GREEN)Resource Usage:$(RESET)"
	@docker stats --no-stream
