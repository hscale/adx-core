#!/bin/bash

# ADX CORE - Development Dependencies Installation Script
# This script installs all required dependencies for local development

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check operating system
check_os() {
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        OS="linux"
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        OS="macos"
    elif [[ "$OSTYPE" == "msys" || "$OSTYPE" == "cygwin" ]]; then
        OS="windows"
    else
        log_error "Unsupported operating system: $OSTYPE"
        exit 1
    fi
    log_info "Detected OS: $OS"
}

# Install Rust and Cargo
install_rust() {
    if command_exists rustc && command_exists cargo; then
        local rust_version=$(rustc --version | cut -d' ' -f2)
        log_success "Rust already installed: $rust_version"
        return 0
    fi

    log_info "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

    # Source the cargo environment
    source "$HOME/.cargo/env"

    # Install additional components
    rustup component add clippy rustfmt
    rustup target add wasm32-unknown-unknown

    log_success "Rust installed successfully"
}

# Install Node.js and pnpm
install_nodejs() {
    if command_exists node && command_exists pnpm; then
        local node_version=$(node --version)
        local pnpm_version=$(pnpm --version)
        log_success "Node.js already installed: $node_version"
        log_success "pnpm already installed: $pnpm_version"
        return 0
    fi

    log_info "Installing Node.js..."

    if [[ "$OS" == "macos" ]]; then
        if command_exists brew; then
            brew install node
        else
            log_error "Homebrew not found. Please install Homebrew first or install Node.js manually."
            exit 1
        fi
    elif [[ "$OS" == "linux" ]]; then
        # Install Node.js via NodeSource repository
        curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
        sudo apt-get install -y nodejs
    else
        log_error "Please install Node.js 20+ manually for your OS"
        exit 1
    fi

    # Install pnpm
    if ! command_exists pnpm; then
        log_info "Installing pnpm..."
        npm install -g pnpm
    fi

    log_success "Node.js and pnpm installed successfully"
}

# Install Docker and Docker Compose
install_docker() {
    if command_exists docker && command_exists docker-compose; then
        local docker_version=$(docker --version | cut -d' ' -f3 | cut -d',' -f1)
        local compose_version=$(docker-compose --version | cut -d' ' -f4 | cut -d',' -f1)
        log_success "Docker already installed: $docker_version"
        log_success "Docker Compose already installed: $compose_version"
        return 0
    fi

    log_info "Installing Docker..."

    if [[ "$OS" == "macos" ]]; then
        if command_exists brew; then
            brew install --cask docker
            log_info "Please start Docker Desktop manually"
        else
            log_error "Homebrew not found. Please install Docker Desktop manually."
            exit 1
        fi
    elif [[ "$OS" == "linux" ]]; then
        # Install Docker via official repository
        curl -fsSL https://get.docker.com -o get-docker.sh
        sh get-docker.sh
        sudo usermod -aG docker $USER

        # Install Docker Compose
        sudo curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
        sudo chmod +x /usr/local/bin/docker-compose

        rm get-docker.sh
        log_warning "Please log out and back in for Docker group membership to take effect"
    else
        log_error "Please install Docker Desktop manually for your OS"
        exit 1
    fi

    log_success "Docker installation completed"
}

# Install system dependencies
install_system_deps() {
    log_info "Installing system dependencies..."

    if [[ "$OS" == "macos" ]]; then
        if command_exists brew; then
            brew install postgresql@15 redis git curl wget jq
        else
            log_error "Homebrew not found. Installing Homebrew..."
            /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
            brew install postgresql@15 redis git curl wget jq
        fi
    elif [[ "$OS" == "linux" ]]; then
        # Update package lists
        sudo apt-get update

        # Install essential packages
        sudo apt-get install -y \
            curl \
            wget \
            git \
            build-essential \
            pkg-config \
            libssl-dev \
            libpq-dev \
            postgresql-client \
            redis-tools \
            jq \
            unzip
    fi

    log_success "System dependencies installed"
}

# Install development tools
install_dev_tools() {
    log_info "Installing development tools..."

    # Install cargo tools
    if command_exists cargo; then
        cargo install cargo-watch cargo-edit cargo-audit sqlx-cli --features postgres

        # Install diesel CLI if not using SQLx
        cargo install diesel_cli --no-default-features --features postgres
    fi

    # Install global npm packages
    if command_exists pnpm; then
        pnpm add -g \
            typescript \
            ts-node \
            @angular/cli \
            @nestjs/cli \
            nodemon \
            concurrently \
            cross-env
    fi

    log_success "Development tools installed"
}

# Install Temporal CLI
install_temporal_cli() {
    if command_exists tctl; then
        log_success "Temporal CLI already installed"
        return 0
    fi

    log_info "Installing Temporal CLI..."

    if [[ "$OS" == "macos" ]]; then
        if command_exists brew; then
            brew install temporal
        else
            # Download binary directly
            TEMPORAL_VERSION="1.22.0"
            curl -L "https://github.com/temporalio/temporal/releases/download/v${TEMPORAL_VERSION}/temporal_${TEMPORAL_VERSION}_darwin_amd64.tar.gz" -o temporal.tar.gz
            tar -xzf temporal.tar.gz
            sudo mv temporal /usr/local/bin/
            sudo mv tctl /usr/local/bin/
            rm temporal.tar.gz
        fi
    elif [[ "$OS" == "linux" ]]; then
        TEMPORAL_VERSION="1.22.0"
        curl -L "https://github.com/temporalio/temporal/releases/download/v${TEMPORAL_VERSION}/temporal_${TEMPORAL_VERSION}_linux_amd64.tar.gz" -o temporal.tar.gz
        tar -xzf temporal.tar.gz
        sudo mv temporal /usr/local/bin/
        sudo mv tctl /usr/local/bin/
        rm temporal.tar.gz
    fi

    log_success "Temporal CLI installed"
}

# Verify installations
verify_installations() {
    log_info "Verifying installations..."

    local errors=0

    # Check Rust
    if command_exists rustc && command_exists cargo; then
        log_success "✓ Rust: $(rustc --version)"
    else
        log_error "✗ Rust installation failed"
        ((errors++))
    fi

    # Check Node.js
    if command_exists node && command_exists pnpm; then
        log_success "✓ Node.js: $(node --version)"
        log_success "✓ pnpm: $(pnpm --version)"
    else
        log_error "✗ Node.js/pnpm installation failed"
        ((errors++))
    fi

    # Check Docker
    if command_exists docker; then
        log_success "✓ Docker: $(docker --version)"
    else
        log_error "✗ Docker installation failed"
        ((errors++))
    fi

    # Check Docker Compose
    if command_exists docker-compose; then
        log_success "✓ Docker Compose: $(docker-compose --version)"
    else
        log_error "✗ Docker Compose installation failed"
        ((errors++))
    fi

    # Check Git
    if command_exists git; then
        log_success "✓ Git: $(git --version)"
    else
        log_error "✗ Git not found"
        ((errors++))
    fi

    if [ $errors -eq 0 ]; then
        log_success "All dependencies installed successfully!"
        return 0
    else
        log_error "$errors installation(s) failed"
        return 1
    fi
}

# Install project dependencies
install_project_deps() {
    log_info "Installing project dependencies..."

    # Navigate to project root
    cd "$(dirname "$0")/../../.."

    # Install Rust dependencies
    log_info "Installing Rust dependencies..."
    if [ -f "Cargo.toml" ]; then
        cargo fetch
        log_success "Cargo dependencies fetched"
    fi

    # Install frontend dependencies
    log_info "Installing frontend dependencies..."
    if [ -f "package.json" ]; then
        pnpm install
        log_success "Frontend dependencies installed"
    fi

    # Install backend service dependencies
    log_info "Building backend services..."
    if [ -d "backend" ]; then
        cd backend
        cargo build
        cd ..
        log_success "Backend services built"
    fi
}

# Setup development environment
setup_dev_env() {
    log_info "Setting up development environment..."

    # Create .env file if it doesn't exist
    if [ ! -f ".env" ]; then
        log_info "Creating .env file..."
        cat > .env << EOF
# ADX CORE Development Environment Configuration

# Database Configuration
DATABASE_URL=postgresql://adx:password@localhost:5432/adx_core
DATABASE_MAX_CONNECTIONS=10

# Redis Configuration
REDIS_URL=redis://localhost:6379

# Temporal Configuration
TEMPORAL_HOST=localhost:7233
TEMPORAL_NAMESPACE=default

# MinIO Configuration
MINIO_ENDPOINT=localhost:9000
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=minioadmin
MINIO_BUCKET=adx-core-dev

# JWT Configuration
JWT_SECRET=your-super-secret-jwt-key-change-in-production
JWT_EXPIRES_IN=24h

# Application Configuration
API_HOST=localhost
API_PORT=8000
APP_ENV=development
LOG_LEVEL=info

# Service Ports
AUTH_SERVICE_PORT=8001
WORKFLOW_SERVICE_PORT=8002
FILE_SERVICE_PORT=8003
TENANT_SERVICE_PORT=8004

# Frontend Ports
SHELL_APP_PORT=3000
AUTH_APP_PORT=3001
WORKFLOW_APP_PORT=3002
FILE_APP_PORT=3003
TENANT_APP_PORT=3004
EOF
        log_success ".env file created"
    else
        log_info ".env file already exists"
    fi

    # Create data directories
    mkdir -p data/postgres data/redis data/minio logs
    log_success "Data directories created"
}

# Main installation function
main() {
    log_info "Starting ADX CORE development environment setup..."

    check_os
    install_system_deps
    install_rust
    install_nodejs
    install_docker
    install_temporal_cli
    install_dev_tools

    if verify_installations; then
        install_project_deps
        setup_dev_env

        echo
        log_success "🎉 ADX CORE development environment setup completed!"
        echo
        log_info "Next steps:"
        echo "  1. Run 'make dev' to start the development environment"
        echo "  2. Run 'make test' to run the test suite"
        echo "  3. Open http://localhost:3000 to access the shell application"
        echo "  4. Open http://localhost:8080 to access the API gateway"
        echo
        log_info "Useful commands:"
        echo "  - make help          # Show all available commands"
        echo "  - make status        # Check service status"
        echo "  - make logs          # View service logs"
        echo "  - make clean         # Clean up environment"
        echo
    else
        log_error "Setup completed with errors. Please fix the issues above."
        exit 1
    fi
}

# Run main function
main "$@"
