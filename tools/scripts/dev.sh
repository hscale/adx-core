#!/bin/bash

# ADX Core AI - Development Environment Manager
# A unified development environment with modern tooling

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Project root
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$PROJECT_ROOT"

# Configuration
BACKEND_DIR="$PROJECT_ROOT/apps/backend"
FRONTEND_DIR="$PROJECT_ROOT/apps/frontend"
BFF_DIR="$PROJECT_ROOT/apps/bff"
INFRASTRUCTURE_DIR="$PROJECT_ROOT/infrastructure"

# Service ports
API_GATEWAY_PORT=8080
AUTH_SERVICE_PORT=8081
USER_SERVICE_PORT=8082
FILE_SERVICE_PORT=8083
WORKFLOW_SERVICE_PORT=8084
TENANT_SERVICE_PORT=8085
FRONTEND_SHELL_PORT=3000
TEMPORAL_UI_PORT=8088

# Print colored output
print_header() {
    echo -e "${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo -e "${BLUE}   🚀 ADX CORE AI - FAANG-Level Development Environment${NC}"
    echo -e "${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
    echo ""
}

print_info() {
    echo -e "${CYAN}ℹ️  $1${NC}"
}

print_success() {
    echo -e "${GREEN}✅ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠️  $1${NC}"
}

print_error() {
    echo -e "${RED}❌ $1${NC}"
}

print_step() {
    echo -e "${PURPLE}🔄 $1${NC}"
}

# Check prerequisites
check_prerequisites() {
    print_step "Checking prerequisites..."

    local missing_deps=()

    if ! command -v pnpm &> /dev/null; then
        missing_deps+=("pnpm")
    fi

    if ! command -v cargo &> /dev/null; then
        missing_deps+=("cargo (Rust)")
    fi

    if ! command -v docker &> /dev/null; then
        missing_deps+=("docker")
    fi

    if ! command -v docker-compose &> /dev/null; then
        missing_deps+=("docker-compose")
    fi

    if [ ${#missing_deps[@]} -gt 0 ]; then
        print_error "Missing dependencies: ${missing_deps[*]}"
        print_info "Please install the missing dependencies and try again"
        print_info "See docs/onboarding/development-setup.md for installation guide"
        exit 1
    fi

    print_success "All prerequisites satisfied"
}

# Install dependencies
install_dependencies() {
    print_step "Installing dependencies..."

    # Install Node.js dependencies
    if [ -f "package.json" ]; then
        print_info "Installing Node.js dependencies..."
        pnpm install --frozen-lockfile
        print_success "Node.js dependencies installed"
    fi

    # Install Rust dependencies
    if [ -f "$BACKEND_DIR/Cargo.toml" ]; then
        print_info "Installing Rust dependencies..."
        cd "$BACKEND_DIR"
        cargo build --workspace
        cd "$PROJECT_ROOT"
        print_success "Rust dependencies installed"
    fi
}

# Start infrastructure services
start_infrastructure() {
    print_step "Starting infrastructure services..."

    if [ -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" ]; then
        print_info "Starting Docker services (PostgreSQL, Redis, Temporal)..."
        docker-compose -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" up -d

        # Wait for services to be ready
        print_info "Waiting for services to be ready..."
        sleep 10

        # Check PostgreSQL
        if docker-compose -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" exec -T postgres pg_isready -U adx_user -d adx_core; then
            print_success "PostgreSQL ready"
        else
            print_warning "PostgreSQL may not be ready yet"
        fi

        # Check Redis
        if docker-compose -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" exec -T redis redis-cli ping | grep -q PONG; then
            print_success "Redis ready"
        else
            print_warning "Redis may not be ready yet"
        fi

        print_success "Infrastructure services started"
    else
        print_warning "Docker compose file not found, skipping infrastructure setup"
    fi
}

# Start backend services
start_backend() {
    print_step "Starting backend services..."

    if [ ! -d "$BACKEND_DIR" ]; then
        print_warning "Backend directory not found, skipping backend services"
        return
    fi

    cd "$BACKEND_DIR"

    # Start services in background
    print_info "Starting API Gateway on port $API_GATEWAY_PORT..."
    cargo run --bin api-gateway &
    API_GATEWAY_PID=$!

    print_info "Starting Auth Service on port $AUTH_SERVICE_PORT..."
    cargo run --bin auth-service &
    AUTH_SERVICE_PID=$!

    print_info "Starting User Service on port $USER_SERVICE_PORT..."
    cargo run --bin user-service &
    USER_SERVICE_PID=$!

    # Optional services
    if [ -f "Cargo.toml" ] && grep -q "file-service" Cargo.toml; then
        print_info "Starting File Service on port $FILE_SERVICE_PORT..."
        cargo run --bin file-service &
        FILE_SERVICE_PID=$!
    fi

    if [ -f "Cargo.toml" ] && grep -q "workflow-service" Cargo.toml; then
        print_info "Starting Workflow Service on port $WORKFLOW_SERVICE_PORT..."
        cargo run --bin workflow-service &
        WORKFLOW_SERVICE_PID=$!
    fi

    cd "$PROJECT_ROOT"
    print_success "Backend services started"
}

# Start BFF services
start_bff() {
    print_step "Starting BFF services..."

    if [ ! -d "$BFF_DIR" ]; then
        print_warning "BFF directory not found, skipping BFF services"
        return
    fi

    # Start each BFF service
    for bff_service in "$BFF_DIR"/*; do
        if [ -d "$bff_service" ] && [ -f "$bff_service/package.json" ]; then
            service_name=$(basename "$bff_service")
            print_info "Starting $service_name..."
            cd "$bff_service"
            pnpm dev &
            cd "$PROJECT_ROOT"
        fi
    done

    print_success "BFF services started"
}

# Start frontend services
start_frontend() {
    print_step "Starting frontend services..."

    if [ ! -d "$FRONTEND_DIR" ]; then
        print_warning "Frontend directory not found, skipping frontend services"
        return
    fi

    # Start shell application
    if [ -d "$FRONTEND_DIR/shell" ]; then
        print_info "Starting shell application on port $FRONTEND_SHELL_PORT..."
        cd "$FRONTEND_DIR/shell"
        pnpm dev &
        SHELL_PID=$!
        cd "$PROJECT_ROOT"
    fi

    # Start micro-frontends
    for micro_app in "$FRONTEND_DIR"/*; do
        if [ -d "$micro_app" ] && [ -f "$micro_app/package.json" ] && [ "$(basename "$micro_app")" != "shell" ] && [ "$(basename "$micro_app")" != "shared" ]; then
            app_name=$(basename "$micro_app")
            print_info "Starting $app_name micro-frontend..."
            cd "$micro_app"
            pnpm dev &
            cd "$PROJECT_ROOT"
        fi
    done

    print_success "Frontend services started"
}

# Health check
health_check() {
    print_step "Running health checks..."

    local services_ready=0
    local total_services=0

    # Check API Gateway
    total_services=$((total_services + 1))
    if curl -s "http://localhost:$API_GATEWAY_PORT/health" > /dev/null 2>&1; then
        print_success "API Gateway (port $API_GATEWAY_PORT) is healthy"
        services_ready=$((services_ready + 1))
    else
        print_warning "API Gateway (port $API_GATEWAY_PORT) is not responding"
    fi

    # Check Auth Service
    total_services=$((total_services + 1))
    if curl -s "http://localhost:$AUTH_SERVICE_PORT/health" > /dev/null 2>&1; then
        print_success "Auth Service (port $AUTH_SERVICE_PORT) is healthy"
        services_ready=$((services_ready + 1))
    else
        print_warning "Auth Service (port $AUTH_SERVICE_PORT) is not responding"
    fi

    # Check User Service
    total_services=$((total_services + 1))
    if curl -s "http://localhost:$USER_SERVICE_PORT/health" > /dev/null 2>&1; then
        print_success "User Service (port $USER_SERVICE_PORT) is healthy"
        services_ready=$((services_ready + 1))
    else
        print_warning "User Service (port $USER_SERVICE_PORT) is not responding"
    fi

    # Check Frontend Shell
    total_services=$((total_services + 1))
    if curl -s "http://localhost:$FRONTEND_SHELL_PORT" > /dev/null 2>&1; then
        print_success "Frontend Shell (port $FRONTEND_SHELL_PORT) is healthy"
        services_ready=$((services_ready + 1))
    else
        print_warning "Frontend Shell (port $FRONTEND_SHELL_PORT) is not responding"
    fi

    echo ""
    print_info "Health Check Summary: $services_ready/$total_services services ready"

    if [ $services_ready -eq $total_services ]; then
        print_success "All services are healthy! 🎉"
    else
        print_warning "Some services may still be starting up. Wait a moment and try again."
    fi
}

# Display service URLs
show_urls() {
    echo ""
    print_header
    echo -e "${GREEN}🎉 ADX Core AI Development Environment Ready!${NC}"
    echo ""
    echo -e "${CYAN}📡 Service URLs:${NC}"
    echo -e "   🌐 Frontend Shell:      ${YELLOW}http://localhost:$FRONTEND_SHELL_PORT${NC}"
    echo -e "   🚪 API Gateway:         ${YELLOW}http://localhost:$API_GATEWAY_PORT${NC}"
    echo -e "   🔐 Auth Service:        ${YELLOW}http://localhost:$AUTH_SERVICE_PORT${NC}"
    echo -e "   👥 User Service:        ${YELLOW}http://localhost:$USER_SERVICE_PORT${NC}"
    echo -e "   📁 File Service:        ${YELLOW}http://localhost:$FILE_SERVICE_PORT${NC}"
    echo -e "   ⚡ Temporal UI:         ${YELLOW}http://localhost:$TEMPORAL_UI_PORT${NC}"
    echo ""
    echo -e "${CYAN}🛠️  Development Commands:${NC}"
    echo -e "   ${PURPLE}pnpm health-check${NC}     - Check service health"
    echo -e "   ${PURPLE}pnpm test${NC}             - Run all tests"
    echo -e "   ${PURPLE}pnpm build${NC}            - Build all applications"
    echo -e "   ${PURPLE}pnpm lint${NC}             - Lint all code"
    echo ""
    echo -e "${CYAN}📚 Documentation:${NC}"
    echo -e "   ${PURPLE}docs/README.md${NC}        - Complete documentation"
    echo -e "   ${PURPLE}docs/api/${NC}             - API documentation"
    echo -e "   ${PURPLE}docs/architecture/${NC}    - System architecture"
    echo ""
    echo -e "${GREEN}Happy coding! 🚀${NC}"
    print_header
}

# Stop all services
stop_services() {
    print_step "Stopping all services..."

    # Kill background processes
    pkill -f "cargo run" || true
    pkill -f "pnpm dev" || true

    # Stop Docker services
    if [ -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" ]; then
        docker-compose -f "$INFRASTRUCTURE_DIR/docker/docker-compose.dev.yml" down
    fi

    print_success "All services stopped"
}

# Cleanup function
cleanup() {
    echo ""
    print_warning "Interrupted! Stopping services..."
    stop_services
    exit 1
}

# Trap interruption signals
trap cleanup SIGINT SIGTERM

# Main execution
main() {
    local command=${1:-"all"}

    case $command in
        "all"|"start")
            print_header
            check_prerequisites
            install_dependencies
            start_infrastructure
            sleep 5  # Give infrastructure time to start
            start_backend
            start_bff
            start_frontend
            sleep 10  # Give services time to start
            health_check
            show_urls

            # Keep script running
            print_info "Press Ctrl+C to stop all services"
            wait
            ;;
        "backend")
            print_header
            check_prerequisites
            start_infrastructure
            sleep 5
            start_backend
            sleep 5
            health_check
            wait
            ;;
        "frontend")
            print_header
            check_prerequisites
            start_frontend
            sleep 5
            health_check
            wait
            ;;
        "infrastructure")
            print_header
            start_infrastructure
            ;;
        "stop")
            stop_services
            ;;
        "health")
            health_check
            ;;
        "help"|"--help"|"-h")
            print_header
            echo -e "${CYAN}Usage: $0 [command]${NC}"
            echo ""
            echo -e "${YELLOW}Commands:${NC}"
            echo -e "  ${PURPLE}all${NC} (default)  - Start complete development environment"
            echo -e "  ${PURPLE}backend${NC}        - Start only backend services"
            echo -e "  ${PURPLE}frontend${NC}       - Start only frontend services"
            echo -e "  ${PURPLE}infrastructure${NC} - Start only infrastructure services"
            echo -e "  ${PURPLE}stop${NC}           - Stop all services"
            echo -e "  ${PURPLE}health${NC}         - Run health checks"
            echo -e "  ${PURPLE}help${NC}           - Show this help message"
            echo ""
            echo -e "${CYAN}Examples:${NC}"
            echo -e "  ${PURPLE}./tools/scripts/dev.sh${NC}           # Start everything"
            echo -e "  ${PURPLE}./tools/scripts/dev.sh backend${NC}   # Backend only"
            echo -e "  ${PURPLE}./tools/scripts/dev.sh stop${NC}      # Stop all services"
            ;;
        *)
            print_error "Unknown command: $command"
            print_info "Use '$0 help' for available commands"
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"
