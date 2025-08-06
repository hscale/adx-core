#!/bin/bash

# ADX CORE - Docker Environment Setup Script
# This script configures Docker and Docker Compose for optimal development experience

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

# Check Docker installation
check_docker() {
    if ! command_exists docker; then
        log_error "Docker is not installed. Please run install-deps.sh first."
        exit 1
    fi

    if ! command_exists docker-compose; then
        log_error "Docker Compose is not installed. Please run install-deps.sh first."
        exit 1
    fi

    log_success "Docker and Docker Compose are installed"
}

# Check Docker daemon status
check_docker_daemon() {
    log_info "Checking Docker daemon status..."

    if ! docker info >/dev/null 2>&1; then
        log_warning "Docker daemon is not running. Attempting to start..."

        # Try to start Docker on different platforms
        if [[ "$OSTYPE" == "darwin"* ]]; then
            # macOS - try to start Docker Desktop
            if [ -d "/Applications/Docker.app" ]; then
                open /Applications/Docker.app
                log_info "Docker Desktop is starting. Please wait..."

                # Wait for Docker to start (up to 60 seconds)
                for i in {1..60}; do
                    if docker info >/dev/null 2>&1; then
                        break
                    fi
                    sleep 1
                done

                if ! docker info >/dev/null 2>&1; then
                    log_error "Docker Desktop failed to start. Please start it manually."
                    exit 1
                fi
            else
                log_error "Docker Desktop not found. Please install and start Docker Desktop."
                exit 1
            fi
        elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
            # Linux - try to start Docker service
            if systemctl is-active --quiet docker; then
                log_success "Docker service is already running"
            else
                log_info "Starting Docker service..."
                sudo systemctl start docker
                sudo systemctl enable docker
            fi
        else
            log_error "Please start Docker manually for your operating system."
            exit 1
        fi
    fi

    log_success "Docker daemon is running"
}

# Configure Docker for development
configure_docker() {
    log_info "Configuring Docker for development..."

    # Check available memory and adjust settings
    local available_memory=$(docker system info --format '{{.MemTotal}}' 2>/dev/null || echo "0")
    if [ "$available_memory" -gt 0 ]; then
        local memory_gb=$((available_memory / 1024 / 1024 / 1024))
        log_info "Available Docker memory: ${memory_gb}GB"

        if [ "$memory_gb" -lt 4 ]; then
            log_warning "Docker has less than 4GB memory allocated. Consider increasing it for better performance."
        fi
    fi

    # Configure Docker buildkit
    export DOCKER_BUILDKIT=1
    export COMPOSE_DOCKER_CLI_BUILD=1

    # Create Docker daemon configuration (if not exists)
    local docker_config_dir
    if [[ "$OSTYPE" == "darwin"* ]]; then
        docker_config_dir="$HOME/.docker"
    else
        docker_config_dir="/etc/docker"
    fi

    if [ ! -f "$docker_config_dir/daemon.json" ]; then
        log_info "Creating Docker daemon configuration..."

        # Create directory if it doesn't exist
        if [[ "$OSTYPE" != "darwin"* ]]; then
            sudo mkdir -p "$docker_config_dir"
        else
            mkdir -p "$docker_config_dir"
        fi

        # Create daemon.json with development optimizations
        local daemon_config='{
  "features": {
    "buildkit": true
  },
  "experimental": false,
  "metrics-addr": "127.0.0.1:9323",
  "log-driver": "json-file",
  "log-opts": {
    "max-size": "100m",
    "max-file": "3"
  },
  "storage-driver": "overlay2",
  "default-address-pools": [
    {
      "base": "172.20.0.0/16",
      "size": 24
    }
  ],
  "dns": ["8.8.8.8", "8.8.4.4"],
  "registry-mirrors": [],
  "insecure-registries": []
}'

        if [[ "$OSTYPE" == "darwin"* ]]; then
            echo "$daemon_config" > "$docker_config_dir/daemon.json"
        else
            echo "$daemon_config" | sudo tee "$docker_config_dir/daemon.json" >/dev/null
        fi

        log_success "Docker daemon configuration created"
        log_warning "Docker daemon restart may be required for changes to take effect"
    else
        log_info "Docker daemon configuration already exists"
    fi
}

# Setup Docker networks
setup_docker_networks() {
    log_info "Setting up Docker networks..."

    # Create ADX network if it doesn't exist
    if ! docker network ls | grep -q "adx-network"; then
        docker network create \
            --driver bridge \
            --subnet=172.20.0.0/16 \
            --ip-range=172.20.240.0/20 \
            --gateway=172.20.0.1 \
            adx-network
        log_success "Created adx-network"
    else
        log_info "adx-network already exists"
    fi
}

# Pull required Docker images
pull_docker_images() {
    log_info "Pulling required Docker images..."

    local images=(
        "postgres:15-alpine"
        "redis:7-alpine"
        "temporalio/auto-setup:1.22"
        "temporalio/ui:2.21"
        "minio/minio:latest"
        "prom/prometheus:latest"
        "grafana/grafana:latest"
        "jaegertracing/all-in-one:latest"
        "nginx:alpine"
    )

    for image in "${images[@]}"; do
        log_info "Pulling $image..."
        if docker pull "$image"; then
            log_success "✓ $image"
        else
            log_warning "Failed to pull $image"
        fi
    done
}

# Setup Docker volumes
setup_docker_volumes() {
    log_info "Setting up Docker volumes..."

    local volumes=(
        "adx-postgres-data"
        "adx-redis-data"
        "adx-minio-data"
        "adx-temporal-data"
        "adx-grafana-data"
        "adx-prometheus-data"
    )

    for volume in "${volumes[@]}"; do
        if ! docker volume ls | grep -q "$volume"; then
            docker volume create "$volume"
            log_success "Created volume: $volume"
        else
            log_info "Volume already exists: $volume"
        fi
    done
}

# Test Docker Compose configuration
test_docker_compose() {
    log_info "Testing Docker Compose configuration..."

    # Navigate to project root
    cd "$(dirname "$0")/../../.."

    # Validate docker-compose.yml
    if docker-compose config >/dev/null 2>&1; then
        log_success "Docker Compose configuration is valid"
    else
        log_error "Docker Compose configuration validation failed"
        docker-compose config
        exit 1
    fi

    # Check for conflicts
    if docker-compose ps | grep -q "Up"; then
        log_warning "Some services are already running. Run 'make stop' to stop them."
    fi
}

# Setup development certificates (for HTTPS)
setup_dev_certificates() {
    log_info "Setting up development certificates..."

    local cert_dir="infrastructure/local/certs"
    mkdir -p "$cert_dir"

    if [ ! -f "$cert_dir/localhost.crt" ]; then
        log_info "Generating self-signed certificate for localhost..."

        # Generate private key
        openssl genrsa -out "$cert_dir/localhost.key" 2048

        # Generate certificate signing request
        openssl req -new -key "$cert_dir/localhost.key" -out "$cert_dir/localhost.csr" -subj "/C=US/ST=CA/L=San Francisco/O=ADX Core/CN=localhost"

        # Generate self-signed certificate
        openssl x509 -req -in "$cert_dir/localhost.csr" -signkey "$cert_dir/localhost.key" -out "$cert_dir/localhost.crt" -days 365 -extensions v3_req -extfile <(
            echo '[v3_req]'
            echo 'basicConstraints = CA:FALSE'
            echo 'keyUsage = nonRepudiation, digitalSignature, keyEncipherment'
            echo 'subjectAltName = @alt_names'
            echo '[alt_names]'
            echo 'DNS.1 = localhost'
            echo 'DNS.2 = *.localhost'
            echo 'IP.1 = 127.0.0.1'
            echo 'IP.2 = ::1'
        )

        # Clean up CSR
        rm "$cert_dir/localhost.csr"

        log_success "Development certificates generated"
        log_info "Certificate location: $cert_dir/localhost.crt"
        log_info "Private key location: $cert_dir/localhost.key"
    else
        log_info "Development certificates already exist"
    fi
}

# Clean up old Docker resources
cleanup_docker() {
    log_info "Cleaning up old Docker resources..."

    # Remove unused images
    docker image prune -f >/dev/null 2>&1 || true

    # Remove unused volumes
    docker volume prune -f >/dev/null 2>&1 || true

    # Remove unused networks
    docker network prune -f >/dev/null 2>&1 || true

    log_success "Docker cleanup completed"
}

# Create useful Docker aliases
create_docker_aliases() {
    log_info "Creating useful Docker aliases..."

    local shell_config
    if [ -n "${ZSH_VERSION:-}" ]; then
        shell_config="$HOME/.zshrc"
    elif [ -n "${BASH_VERSION:-}" ]; then
        shell_config="$HOME/.bashrc"
    else
        shell_config="$HOME/.profile"
    fi

    # Check if aliases already exist
    if ! grep -q "# ADX CORE Docker aliases" "$shell_config" 2>/dev/null; then
        cat >> "$shell_config" << 'EOF'

# ADX CORE Docker aliases
alias dps='docker ps --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"'
alias dlog='docker-compose logs -f'
alias dexec='docker exec -it'
alias dclean='docker system prune -f && docker volume prune -f'
alias dcup='docker-compose up -d'
alias dcdown='docker-compose down'
alias dcrestart='docker-compose restart'
alias dcbuild='docker-compose build --no-cache'
EOF
        log_success "Docker aliases added to $shell_config"
        log_info "Restart your shell or run 'source $shell_config' to use the aliases"
    else
        log_info "Docker aliases already exist"
    fi
}

# Display useful information
display_info() {
    echo
    log_success "🐳 Docker environment setup completed!"
    echo
    log_info "Next steps:"
    echo "  1. Run 'make dev' to start all services"
    echo "  2. Run 'docker-compose ps' to check service status"
    echo "  3. Run 'docker-compose logs -f' to follow logs"
    echo
    log_info "Useful Docker commands:"
    echo "  - docker ps                    # List running containers"
    echo "  - docker-compose up -d         # Start services in background"
    echo "  - docker-compose down          # Stop and remove services"
    echo "  - docker-compose logs SERVICE  # View logs for specific service"
    echo "  - docker system df             # Show Docker disk usage"
    echo "  - docker system prune          # Clean up unused resources"
    echo
    log_info "Service URLs (when running):"
    echo "  - Temporal UI:     http://localhost:8088"
    echo "  - Grafana:         http://localhost:3001 (admin/admin)"
    echo "  - Prometheus:      http://localhost:9090"
    echo "  - Jaeger:          http://localhost:16686"
    echo "  - MinIO Console:   http://localhost:9001 (minioadmin/minioadmin)"
    echo "  - Shell App:       http://localhost:3000"
    echo "  - API Gateway:     http://localhost:8080"
    echo
}

# Main function
main() {
    log_info "Setting up Docker environment for ADX CORE..."

    check_docker
    check_docker_daemon
    configure_docker
    setup_docker_networks
    setup_docker_volumes
    pull_docker_images
    test_docker_compose
    setup_dev_certificates
    cleanup_docker
    create_docker_aliases

    display_info
}

# Run main function
main "$@"
